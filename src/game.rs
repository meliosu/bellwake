use crate::level::{self, Kind, Level, Spawn};

pub const DT: f32 = 1. / 120.;
pub const SONG_DELAY: f32 = 0.85;
pub const SONG_TIME: f32 = 0.36;
pub const SHIELD_TIME: f32 = 1.4;
pub const SHIELD_DELAY: f32 = 4.;
const DASH_TIME: f32 = 0.18;
pub const TRANSITION: f32 = 5.9;
pub const ARRIVAL: f32 = 1.1;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Title,
    Talk,
    Play,
    Pause,
    Ring,
    Ending,
    Won,
}

#[derive(Clone, Copy)]
pub enum Action {
    Confirm,
    Pause,
    Restart,
    Skip,
    Jump,
    Sing,
    Glide,
    Dash,
    Shield,
    ToggleText,
    Practice(usize),
    Menu,
}

#[derive(Clone)]
pub struct Pip {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub floor: Option<usize>,
    pub stride: f32,
    pub invulnerable: f32,
    pub hearts: u8,
    pub song: f32,
    pub gliding: bool,
    pub dash: f32,
    pub dash_wait: f32,
    pub shield_wait: f32,
    air_dash: bool,
    pub landing: f32,
    pub flapping: f32,
    air_jump: bool,
    coyote: f32,
    buffer: f32,
}

impl Pip {
    pub fn shielded(&self) -> bool {
        self.shield_wait > SHIELD_DELAY - SHIELD_TIME
    }
    pub fn can_dash(&self) -> bool {
        self.air_dash && self.dash_wait <= 0.
    }

    pub fn new((x, y): (f32, f32)) -> Self {
        Self {
            x,
            y,
            vx: 0.,
            vy: 0.,
            facing: 1.,
            floor: None,
            stride: 0.,
            invulnerable: 0.,
            hearts: 3,
            song: 0.,
            gliding: false,
            dash: 0.,
            dash_wait: 0.,
            shield_wait: 0.,
            air_dash: true,
            landing: 0.,
            flapping: 0.,
            air_jump: true,
            coyote: 0.1,
            buffer: 0.,
        }
    }
}

pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub face: f32,
    pub alive: bool,
    pub fire: f32,
    target: (f32, f32),
    pub lift: f32,
}
impl Enemy {
    fn new(spawn: &Spawn) -> Self {
        Self {
            x: spawn.x,
            y: spawn.y,
            face: -1.,
            alive: true,
            fire: if matches!(spawn.kind, Kind::Owl) {
                0.
            } else {
                1.55
            },
            target: (spawn.x, spawn.y),
            lift: 0.,
        }
    }
    fn update(&mut self, spawn: &Spawn, time: f32, player: &Pip, shots: &mut Vec<Shot>) {
        let phase = time * 1.8 + spawn.x;
        self.x = spawn.x + spawn.patrol * phase.sin();
        self.face = phase.cos().signum();
        match spawn.kind {
            Kind::Crab => (),
            Kind::Moth => self.y = spawn.y + (phase * 1.6).sin() * 8.,
            Kind::Frog => {
                // A short crouch separates the two arcs of a round trip.
                let cycle = (time * 0.72 + spawn.x * 0.1).rem_euclid(2.);
                self.face = if cycle < 1. { 1. } else { -1. };
                let jump = (cycle.fract() / 0.68).min(1.);
                self.lift = 4. * jump * (1. - jump);
                self.x = spawn.x + spawn.patrol * self.face * (2. * jump - 1.);
                self.y = spawn.y - 22. * self.lift;
            }
            Kind::Owl => {
                // Lock on, flash for half a second, swoop and pull up.
                self.fire = (self.fire - DT).max(0.);
                if self.fire == 0. && (player.x - spawn.x).abs() < 44. {
                    self.target = (player.x, player.y - 6.);
                    self.fire = 2.6;
                }
                let age = 2.6 - self.fire;
                self.lift = if age < 0.5 {
                    0.
                } else if age < 0.95 {
                    (age - 0.5) / 0.45
                } else {
                    (1. - (age - 0.95) / 0.83).max(0.)
                };
                self.y = spawn.y + (time * 4.).sin() * 2.;
                self.x += (self.target.0 - self.x) * self.lift;
                self.y += (self.target.1 - self.y) * self.lift;
                self.face = (player.x - self.x).signum();
            }
            Kind::Cannon | Kind::Puffer => {
                let puffer = matches!(spawn.kind, Kind::Puffer);
                if puffer {
                    self.y = spawn.y + 4. * (time * 2.).sin();
                }
                let dx = player.x - self.x;
                let dy = player.y - 6. - self.y;
                self.face = dx.signum();
                let dist = dx.hypot(dy);
                if dist < 85. {
                    self.fire -= DT;
                    if self.fire <= 0. && dist > 1. {
                        self.fire = if puffer { 2.85 } else { 2.35 };
                        let spread = if puffer { 1 } else { 0 };
                        for i in -spread..=spread {
                            let (sin, cos) = (i as f32 * 0.43).sin_cos();
                            shots.push(Shot {
                                x: self.x,
                                y: self.y,
                                vx: (cos * dx - sin * dy) / dist * 39.,
                                vy: (sin * dx + cos * dy) / dist * 39.,
                            });
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Spark {
    Gold,
    Aqua,
    Rose,
}
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub life: f32,
    pub color: Spark,
    vx: f32,
    vy: f32,
}

pub struct Game {
    pub braille: bool,
    pub practice: bool,
    pub index: usize,
    pub level: Level,
    pub mode: Mode,
    pub elapsed: f32,
    pub arrival: f32,
    pub arrival_from: usize,
    pub time: f32,
    pub play_time: f32,
    pub page: usize,
    pub pip: Pip,
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub particles: Vec<Particle>,
    pub notes: [bool; 3],
    pub stamps: [bool; level::COUNT],
    pub falls: u32,
    pub kills: u32,
    pub hint: &'static str,
    pub hint_left: f32,
    pub camera: f32,
    checkpoint: (f32, f32),
}

impl Game {
    pub fn new() -> Self {
        let level = level::level(0);
        let start = (24., level.ledges[0].y);
        Self {
            braille: false,
            practice: false,
            index: 0,
            mode: Mode::Title,
            elapsed: 0.,
            arrival: 0.,
            arrival_from: 0,
            time: 0.,
            play_time: 0.,
            page: 0,
            pip: Pip::new(start),
            enemies: level.enemies.iter().map(Enemy::new).collect(),
            shots: vec![],
            particles: vec![],
            notes: [false; 3],
            stamps: [false; level::COUNT],
            falls: 0,
            kills: 0,
            hint: "",
            hint_left: 0.,
            camera: 0.,
            checkpoint: start,
            level,
        }
    }
    fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.elapsed = 0.;
        self.arrival = 0.;
        self.page = 0;
    }
    fn load(&mut self, index: usize) {
        self.index = index;
        self.level = level::level(index);
        self.checkpoint = (24., self.level.ledges[0].y);
        self.pip = Pip::new(self.checkpoint);
        self.enemies = self.level.enemies.iter().map(Enemy::new).collect();
        self.notes = [false; 3];
        self.shots.clear();
        self.particles.clear();
        self.time = 0.;
        self.hint_left = 0.;
        self.camera = 0.;
        self.set_mode(Mode::Talk);
    }
    pub fn palette(&self) -> usize {
        if matches!(self.mode, Mode::Ending | Mode::Won) {
            level::COUNT
        } else {
            self.index
        }
    }

    pub fn dialogue(&self) -> &'static [(&'static str, &'static str)] {
        if self.mode != Mode::Ending {
            return self.level.dialogue;
        }
        if self.stamps.iter().all(|s| *s) {
            &[
                ("DAWN", "Every wave, all the way up here. Thank you, Pip."),
                ("PIP", "Seven stamps left. Enough for a reply?"),
                ("DAWN", "Enough for a visit. Let's take the long way down."),
                ("MOSS", "And that was the first sunrise at sea."),
            ]
        } else {
            &[
                (
                    "DAWN",
                    "I hear him! I forgot how it feels to have sand in my shoes.",
                ),
                ("PIP", "What shall I tell him?"),
                ("DAWN", "Tell him to look up."),
            ]
        }
    }
    pub fn destination(&self) -> usize {
        if self.practice {
            level::COUNT
        } else {
            self.index + 1
        }
    }
    fn finish_flight(&mut self, animate: bool) {
        self.arrival_from = self.index;
        if self.practice {
            self.set_mode(Mode::Won);
        } else if self.destination() == level::COUNT {
            self.set_mode(Mode::Ending);
        } else {
            self.load(self.destination());
        }
        self.arrival = if animate { ARRIVAL } else { 0. };
    }
    pub fn action(&mut self, action: Action) {
        use Action::*;
        if self.arrival > 0. && matches!(action, Confirm | Skip | Jump) {
            self.arrival = 0.;
            return;
        }
        match (self.mode, action) {
            (Mode::Ring, Confirm | Skip) => self.finish_flight(false),
            (Mode::Title, Practice(index)) if index < level::COUNT => {
                self.practice = true;
                self.load(index);
            }
            (Mode::Title, Confirm | Jump) => self.load(0),
            (Mode::Talk | Mode::Ending, Confirm | Jump | Skip) => {
                self.page += 1;
                self.elapsed = 0.;
                if self.page >= self.dialogue().len() || matches!(action, Skip) {
                    self.set_mode(if self.mode == Mode::Talk {
                        Mode::Play
                    } else {
                        Mode::Won
                    });
                }
            }
            (Mode::Play, Pause) => self.set_mode(Mode::Pause),
            (Mode::Pause, Pause | Confirm | Jump) => self.set_mode(Mode::Play),
            (Mode::Pause, Restart) => self.load(self.index),
            (Mode::Play, Jump) => self.pip.buffer = 0.12,
            (Mode::Play, Sing) if self.pip.song <= 0. => {
                self.pip.song = SONG_DELAY;
                self.burst(self.pip.x, self.pip.y - 6., Spark::Aqua, 12);
            }
            (Mode::Play, Dash) if self.pip.can_dash() => {
                self.pip.dash = DASH_TIME;
                self.pip.dash_wait = 0.7;
                self.pip.air_dash = false;
                self.burst(self.pip.x, self.pip.y - 6., Spark::Aqua, 14);
            }
            (Mode::Play, Glide) if self.pip.floor.is_none() => {
                self.pip.gliding = !self.pip.gliding;
            }
            (Mode::Play, Shield) if self.pip.shield_wait <= 0. => {
                self.pip.shield_wait = SHIELD_DELAY;
                self.burst(self.pip.x, self.pip.y - 6., Spark::Gold, 12);
            }
            (_, ToggleText) => self.braille = !self.braille,
            (Mode::Won, Confirm) | (Mode::Pause, Menu) => {
                *self = Self {
                    braille: self.braille,
                    ..Self::new()
                }
            }
            _ => {}
        }
    }
    fn say(&mut self, hint: &'static str) {
        self.hint = hint;
        self.hint_left = 1.6;
    }
    fn burst(&mut self, x: f32, y: f32, color: Spark, n: usize) {
        for i in 0..n {
            let a = i as f32 * 2.4 + self.time;
            let v = 12. + (i * 13 % 27) as f32;
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v - 12.,
                life: 0.28 + (i * 7 % 11) as f32 * 0.04,
                color,
            });
        }
    }
    pub fn radius(&self) -> Option<f32> {
        let age = SONG_DELAY - self.pip.song;
        (age < SONG_TIME).then_some(5. + age / SONG_TIME * 27.)
    }
    pub fn bell_y(&self) -> f32 {
        self.level.ledges.last().unwrap().y
    }
    pub fn tick(&mut self, dir: f32, width: f32) {
        if self.arrival > 0. {
            self.arrival = (self.arrival - DT).max(0.);
            return;
        }
        self.elapsed += DT;
        if self.mode == Mode::Ring {
            if self.elapsed >= TRANSITION {
                self.finish_flight(true);
            }
            return;
        }
        if self.mode != Mode::Play {
            return;
        }
        self.time += DT;
        self.play_time += DT;
        self.hint_left -= DT;
        self.particles.retain_mut(|p| {
            p.life -= DT;
            p.x += p.vx * DT;
            p.y += p.vy * DT;
            p.vy += 70. * DT;
            p.life > 0.
        });
        self.motion(dir);
        self.combat();
        self.collect();
        let target = (self.pip.x - width * 0.39).clamp(0., (self.level.bell + 36. - width).max(0.));
        self.camera += (target - self.camera) * (DT * 8.);
    }
    fn motion(&mut self, dir: f32) {
        let p = &mut self.pip;
        p.dash = (p.dash - DT).max(0.);
        p.dash_wait = (p.dash_wait - DT).max(0.);
        p.shield_wait = (p.shield_wait - DT).max(0.);
        p.invulnerable -= DT;
        p.song = (p.song - DT).max(0.);
        p.landing -= DT;
        p.flapping -= DT;
        p.coyote -= DT;
        p.buffer -= DT;
        if let Some(i) = p.floor {
            let ledge = self.level.ledges[i];
            p.x += ledge.left(self.time) - ledge.left(self.time - DT);
            p.coyote = 0.09;
        }
        if p.dash > 0. {
            // Suspend vertical motion, preserving the rest of the jump arc.
            p.x = (p.x + p.facing * 170. * DT).clamp(4., self.level.bell + 19.);
            p.floor = p
                .floor
                .filter(|&i| self.level.ledges[i].contains(p.x, self.time));
            p.vx = p.facing * 45.;
            return;
        }
        if dir != 0. {
            p.facing = dir;
        }
        let accel = if p.floor.is_some() { 520. } else { 360. };
        p.vx += (dir * 50. - p.vx).clamp(-accel * DT, accel * DT);
        p.x = (p.x + p.vx * DT).clamp(4., self.level.bell + 19.);
        p.stride += p.vx.abs() * DT * 0.45;
        if p.buffer > 0. && (p.coyote > 0. || p.air_jump) {
            if p.coyote <= 0. {
                p.air_jump = false;
                p.flapping = 0.25;
            }
            p.vy = -89.;
            p.buffer = 0.;
            p.coyote = 0.;
        }
        let old_y = p.y;
        p.vy = (p.vy + 206. * DT).min(if p.gliding { 18. } else { 127. });
        p.y += p.vy * DT;
        let old_floor = p.floor.take();
        // One-way ledges allow jumps through the underside and overlapping routes.
        for (i, &ledge) in self.level.ledges.iter().enumerate() {
            if old_y <= ledge.y && p.y >= ledge.y && ledge.contains(p.x, self.time) {
                if old_floor.is_none() && p.vy > 32. {
                    p.landing = 0.11;
                }
                p.floor = Some(i);
                p.y = ledge.y;
                p.vy = 0.;
                p.air_jump = true;
                p.air_dash = true;
                p.gliding = false;
            }
        }
        if p.floor.is_some()
            && self
                .level
                .springs
                .iter()
                .any(|&(x, y)| (p.x - x).abs() < 6. && p.y == y)
        {
            p.vy = -136.;
            p.floor = None;
            p.coyote = 0.;
            p.flapping = 0.25;
        }
        if p.flapping == 0.25 {
            self.burst(self.pip.x, self.pip.y, Spark::Aqua, 8);
        }
    }
    fn hurt(&mut self, fall: bool) {
        if !fall && (self.pip.invulnerable > 0. || self.pip.shielded() || self.pip.dash > 0.) {
            return;
        }
        self.pip.hearts -= 1;
        self.burst(self.pip.x, self.pip.y - 6., Spark::Rose, 15);
        if fall || self.pip.hearts == 0 {
            self.falls += 1;
            let hearts = self.pip.hearts;
            self.pip = Pip::new(self.checkpoint);
            if hearts > 0 {
                self.pip.hearts = hearts;
            }
            self.shots.clear();
            self.camera = (self.checkpoint.0 - 60.).max(0.);
        } else {
            self.pip.vy = -55.;
            self.pip.floor = None;
            self.pip.air_jump = true;
        }
        self.pip.invulnerable = 1.5;
    }
    fn combat(&mut self) {
        let (x, y) = (self.pip.x, self.pip.y - 6.);
        if y > 85. {
            self.hurt(true);
            return;
        }
        let radius = self.radius().unwrap_or(-10.);
        let mut hit = self
            .level
            .spikes
            .iter()
            .any(|&(sx, sy, w)| x > sx - 1. && x < sx + w + 1. && y + 6. > sy - 5. && y < sy);
        for i in 0..self.enemies.len() {
            let enemy = &mut self.enemies[i];
            if !enemy.alive {
                continue;
            }
            enemy.update(
                &self.level.enemies[i],
                self.time,
                &self.pip,
                &mut self.shots,
            );
            let d = (enemy.x - x).hypot(enemy.y - y);
            let contact = d < 8.5;
            let stomp = contact && self.pip.vy > 0. && y < enemy.y - 3.;
            if d < radius + 4. || stomp || (contact && self.pip.dash > 0.) {
                enemy.alive = false;
                self.kills += 1;
                if stomp {
                    self.pip.vy = -69.;
                    self.pip.air_jump = true;
                    self.pip.flapping = 0.18;
                }
                let pos = (enemy.x, enemy.y);
                self.burst(pos.0, pos.1, Spark::Rose, 18);
            } else if contact {
                hit = true;
            }
        }
        self.shots.retain_mut(|s| {
            s.x += s.vx * DT;
            s.y += s.vy * DT;
            let d = (s.x - x).hypot(s.y - y);
            if d < radius + 2. || (self.pip.shielded() && d < 15.) {
                return false;
            }
            if d < 6. {
                hit = true;
                return false;
            }
            d < 150. && s.y > 0. && s.y < 90.
        });
        if hit {
            self.hurt(false);
        }
    }
    fn collect(&mut self) {
        let (x, y) = (self.pip.x, self.pip.y - 6.);
        for i in 0..3 {
            let (nx, ny) = self.level.notes[i];
            if !self.notes[i] && (x - nx).hypot(y - ny + 9.) < 10. {
                self.notes[i] = true;
                self.checkpoint = (nx, ny);
                self.pip.hearts = 3;
                self.burst(nx, ny - 9., Spark::Gold, 22);
                self.say(if self.notes.iter().all(|&n| n) {
                    "Bell awake!"
                } else {
                    "Note saved"
                });
            }
        }
        let (sx, sy) = self.level.stamp;
        if !self.stamps[self.index] && (x - sx).hypot(y - sy) < 9. {
            self.stamps[self.index] = true;
            self.burst(sx, sy, Spark::Rose, 24);
            self.say("Stamp found!");
        }
        if (x - self.level.bell).abs() < 11. && (y - self.bell_y()).abs() < 23. {
            if self.notes.iter().all(|&n| n) {
                self.set_mode(Mode::Ring);
            } else {
                self.say("< Find all 3 notes");
            }
        }
    }
}
