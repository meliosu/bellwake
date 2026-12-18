mod canvas;
mod flight;
mod game;
mod landmarks;
mod level;
mod render;
mod scenery;
mod sprites;

use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        self, DisableFocusChange, EnableFocusChange, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers, KeyboardEnhancementFlags as Flags, PopKeyboardEnhancementFlags,
        PushKeyboardEnhancementFlags,
    },
    execute,
    style::ResetColor,
    terminal::{
        self, Clear, ClearType, DisableLineWrap, EnableLineWrap, EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use canvas::Canvas;
use game::{Action, DT, Game, Mode};

struct Terminal;
impl Terminal {
    fn enter() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = Self;
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            DisableLineWrap,
            Hide,
            EnableFocusChange,
            PushKeyboardEnhancementFlags(
                Flags::DISAMBIGUATE_ESCAPE_CODES
                    | Flags::REPORT_EVENT_TYPES
                    | Flags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
            )
        )?;
        Ok(guard)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            PopKeyboardEnhancementFlags,
            DisableFocusChange,
            Show,
            EnableLineWrap,
            ResetColor,
            LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Default)]
struct Input {
    dir: f32,
    until: f32,
    releases: bool,
}
impl Input {
    fn key(&mut self, key: KeyEvent, g: &mut Game) -> bool {
        let code = match key.code {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            c => c,
        };
        let direction = match code {
            KeyCode::Left | KeyCode::Char('a') => -1.,
            KeyCode::Right | KeyCode::Char('d') => 1.,
            _ => 0.,
        };
        if key.kind == KeyEventKind::Release {
            self.releases = true;
            if self.dir == direction {
                self.dir = 0.;
            }
            return true;
        }
        if code == KeyCode::Char('q')
            || (code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            return false;
        }
        if direction != 0. && g.mode == Mode::Play {
            self.dir = direction;
            self.until = 0.18;
            return true;
        }
        if key.kind == KeyEventKind::Repeat {
            return true;
        }
        let action = match code {
            KeyCode::Enter => Action::Confirm,
            KeyCode::Esc if matches!(g.mode, Mode::Talk | Mode::Ending | Mode::Ring) => {
                Action::Skip
            }
            KeyCode::Esc | KeyCode::Char('p' | 'h') => Action::Pause,
            KeyCode::Char('r') => Action::Restart,
            KeyCode::Up | KeyCode::Char('w' | ' ') => Action::Jump,
            KeyCode::Char('x') => Action::Sing,
            KeyCode::Char('t') => Action::ToggleText,
            KeyCode::Char('m') => Action::Menu,
            KeyCode::Char(c @ '1'..='9') => Action::Practice(c as usize - '1' as usize),
            KeyCode::Char('c') => Action::Dash,
            KeyCode::Char('z') => Action::Glide,
            KeyCode::Char('v') => Action::Shield,
            KeyCode::Down | KeyCode::Char('s') => {
                self.dir = 0.;
                return true;
            }
            _ => return true,
        };
        g.action(action);
        true
    }
    fn tick(&mut self, g: &mut Game, width: f32) {
        // Traditional terminals only send presses and auto-repeat. Retain the
        // takeoff direction during a jump so tapping Space doesn't brake Pip.
        self.until -= DT;
        if g.mode != Mode::Play || (!self.releases && self.until <= 0. && g.pip.floor.is_some()) {
            self.dir = 0.;
        }
        g.tick(self.dir, width);
    }
}

fn screen((cols, rows): (u16, u16)) -> io::Result<Canvas> {
    execute!(
        io::stdout(),
        ResetColor,
        Clear(ClearType::All),
        MoveTo(0, 0)
    )?;
    if cols < 80 || rows < 24 {
        print!("Bellwake needs 80 x 24. Enlarge the terminal or press Q.");
        io::stdout().flush()?;
    }
    Ok(Canvas::new(cols.min(160), rows.min(44)))
}

fn run() -> io::Result<()> {
    let _guard = Terminal::enter()?;
    let mut size = terminal::size()?;
    let mut c = screen(size)?;
    let mut g = Game::new();
    let mut input = Input::default();
    let start = Instant::now();
    let mut last = start;
    let mut next = start;
    let mut size_check = start;
    let mut lag = 0.;
    let mut frame = String::new();
    loop {
        if event::poll(next.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key) => {
                    if !input.key(key, &mut g) {
                        break;
                    }
                }
                Event::Resize(_, _) => size_check = Instant::now(),
                Event::FocusLost => {
                    input.dir = 0.;
                    if g.mode == Mode::Play {
                        g.action(Action::Pause);
                    }
                }
                _ => {}
            }
        }
        let now = Instant::now();
        if now < next {
            continue;
        }
        next = now + Duration::from_secs_f64(1. / 60.);
        // Some PTYs don't deliver resize notifications. Check occasionally
        // as well, including while the game is waiting for a larger window.
        if now >= size_check {
            let current = terminal::size()?;
            if current != size {
                size = current;
                c = screen(size)?;
                input.dir = 0.;
            }
            size_check = now + Duration::from_millis(120);
        }
        lag += now.duration_since(last).as_secs_f32().min(0.1);
        last = now;
        if c.w < 160 || c.h < 96 {
            lag = 0.;
            continue;
        }
        while lag >= DT {
            input.tick(&mut g, c.w as f32);
            lag -= DT;
        }
        render::draw(&mut c, &g, start.elapsed().as_secs_f32());
        c.encode(g.palette(), &mut frame);
        let mut out = io::stdout().lock();
        out.write_all(frame.as_bytes())?;
        out.flush()?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        eprintln!("Run Bellwake in an interactive UTF-8 terminal (80 x 24 or larger).");
        return Ok(());
    }
    run()
}

#[cfg(test)]
mod tests;
