use crate::{
    canvas::*,
    flight,
    game::{ARRIVAL, Game, Mode, Pip, SONG_DELAY, Spark},
    level::COUNT,
    scenery,
    sprites::*,
};

fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    c.rect(x, y, w, h, SKY);
    for a in [y + 1, y + h - 2] {
        c.line(x + 3, a, x + w - 4, a, SHADE);
        for b in [x + 3, x + w - 4] {
            star(c, b, a, 1, GOLD);
        }
    }
    for b in [x + 1, x + w - 2] {
        c.line(b, y + 3, b, y + h - 4, SHADE);
    }
}

fn title(c: &mut Canvas, g: &Game, t: f32) {
    let cx = c.w / 2;
    let cy = c.h / 2;
    let y = cy + 19;
    scenery::sky(c, 0, cy - 48, t, 0);
    scenery::ledge(c, 0, y, cx - 18, y + 15, false, t);
    scenery::ledge(c, cx + 26, y, cx, y + 15, false, t);
    pip(c, &g.pip, cx - 36, y, t);
    bell(c, cx + 46, y, t, true, (t * 1.7).sin() * 0.32);
    for i in 0..3 {
        let phase = t * 2. + i as f32 * 1.8;
        note(
            c,
            cx - 12 + 16 * i,
            cy + 4 + (phase.sin() * 4.) as i32,
            GOLD,
        );
    }
    let top = cy - 36;
    c.rect(cx - 55, top - 5, 110, 24, SKY);
    for s in [-1, 1] {
        star(c, cx + s * 55, top + 6, 3, MINT);
        star(c, cx + s * 62, top + 1, 1, FOAM);
    }
    c.text(cx - 48, top + 1, "BELLWAKE", ORANGE, 2);
    c.text(cx - 48, top, "BELLWAKE", GOLD, 2);
    panel(c, cx - 66, cy + 22, 132, 25);
    if c.braille {
        c.center(cy + 28, "ENTER START  1-7 TRY", WHITE);
        c.center(cy + 36, "T TEXT   Q QUIT", MINT);
    } else {
        c.center(cy + 28, "Enter  Start campaign", GOLD);
        c.center(cy + 34, "1-7  Practice an island", WHITE);
        c.center(cy + 40, "T  Text style       Q  Quit", MINT);
    }
}

fn dialogue(c: &mut Canvas, g: &Game, t: f32) {
    let (name, line) = g.dialogue()[g.page];
    let x = (c.w / 2 - 80) & !1;
    let y = (c.h - 96) / 2;
    let color = match name {
        "PIP" => ORANGE,
        "MOSS" => MINT,
        _ => GOLD,
    };
    let width = if c.braille { 24 } else { 62 };
    let mut lines = vec![String::new()];
    for word in line.split_ascii_whitespace() {
        let last = lines.last_mut().unwrap();
        if last.len() + word.len() >= width {
            lines.push(word.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(word);
        }
    }
    if !c.braille {
        let y = y & !3;
        let h = 28 + lines.len() as i32 * 4;
        panel(c, x + 8, y, 144, h);
        let speaker = match name {
            "PIP" => "Pip",
            "MOSS" => "Moss",
            _ => "Dawn",
        };
        c.label(x + 16, y + 5, speaker, color);
        c.label(
            x + 114,
            y + 5,
            &format!("{} / {}", g.page + 1, g.dialogue().len()),
            ICE,
        );
        for (i, s) in lines.iter().enumerate() {
            c.label(x + 16, y + 12 + i as i32 * 4, s, WHITE);
        }
        c.label(x + 16, y + h - 9, "Enter  Continue", MINT);
        c.label(x + 100, y + h - 9, "Esc  Skip dialogue", ICE);
        return;
    }
    let h = 24 + lines.len() as i32 * 8;
    panel(c, x, y, 160, h);
    c.text(x + 8, y + 4, name, color, 1);
    let dot_x = x + 14 + name.len() as i32 * 6;
    for i in 0..g.dialogue().len() {
        c.disk(
            dot_x + i as i32 * 6,
            y + 7,
            1,
            if i == g.page { GOLD } else { STONE },
        );
    }
    c.text(x + 94, y + 4, "ESC SKIP", FOAM, 1);
    for (i, s) in lines.iter().enumerate() {
        c.text(x + 8, y + 12 + i as i32 * 8, s, WHITE, 1);
    }
    c.text(
        x + 108,
        y + h - 11,
        "ENTER >",
        if (t * 5.).sin() > 0. { color } else { GOLD },
        1,
    );
}

fn pause(c: &mut Canvas) {
    let y = (c.h / 2 - 44) & !3;
    let x = c.w / 2 - 70;
    panel(c, x, y, 140, 88);
    if c.braille {
        for (i, line) in [
            "PAUSED",
            "A/D MOVE   S BRAKE",
            "SPACE DOUBLE JUMP",
            "X SING   C DASH",
            "Z GLIDE   V SHIELD",
            "3 NOTES PER BELL",
            "R RESTART  M MENU",
            "T CHANGE TEXT",
            "ENTER RESUME",
        ]
        .iter()
        .enumerate()
        {
            c.center(
                y + 8 + i as i32 * 8,
                line,
                if i == 0 { GOLD } else { WHITE },
            );
        }
        return;
    }
    c.center(y + 5, "PAUSED", GOLD);
    for (i, (key, description)) in [
        ("A / D  or  arrows", "Run left or right"),
        ("Space / W / Up", "Jump twice, even while gliding"),
        ("S / Down", "Brake"),
        ("X", "Sing to clear foes and shots"),
        ("C", "Dash through foes once per jump"),
        ("Z  in the air", "Open or close your scarf to glide"),
        ("V", "Shield against hits for 1.4 seconds"),
        ("T", "Switch between plain and Braille text"),
    ]
    .iter()
    .enumerate()
    {
        let row = y + 13 + i as i32 * 4;
        c.label(x + 10, row, key, MINT);
        c.label(x + 50, row, description, WHITE);
    }
    c.center(y + 53, "Collect three gold notes to wake each bell.", GOLD);
    c.center(
        y + 57,
        "Each note restores your hearts and saves your place.",
        ICE,
    );
    c.center(
        y + 61,
        &format!("Find all {COUNT} red stamps for a different ending."),
        ICE,
    );
    c.center(
        y + 73,
        "Enter  Resume     R  Restart     M  Title screen     Q  Quit",
        MINT,
    );
}

fn won(c: &mut Canvas, g: &Game, t: f32) {
    let y = c.h / 2 - 36;
    let stamps = g.stamps.iter().filter(|&&s| s).count();
    let seconds = g.play_time as u32;
    panel(c, c.w / 2 - 78, y, 156, 72);
    if g.practice {
        c.center(y + 8, "Practice complete", GOLD);
        c.center(y + 20, g.level.title, WHITE);
        c.center(
            y + 32,
            if stamps == 1 {
                "3 notes   Stamp found"
            } else {
                "3 notes   No stamp"
            },
            MINT,
        );
        c.center(
            y + 44,
            &format!(
                "Time {}:{:02}   {} falls",
                seconds / 60,
                seconds % 60,
                g.falls
            ),
            ICE,
        );
        c.center(y + 56, "Enter  Title screen", WHITE);
        return;
    }
    c.center(
        y + 4,
        if stamps == COUNT {
            "SUNRISE AT SEA"
        } else {
            "DAWN DELIVERED"
        },
        GOLD,
    );
    c.center(
        y + 16,
        &format!("{} notes   {stamps}/{COUNT} stamps", COUNT * 3),
        WHITE,
    );
    c.center(
        y + 24,
        &format!("{} FOES   {} FALLS", g.kills, g.falls),
        ICE,
    );
    c.center(
        y + 32,
        &format!("TIME  {}:{:02}", seconds / 60, seconds % 60),
        ICE,
    );
    if stamps == COUNT {
        for i in 0..COUNT as i32 {
            stamp(
                c,
                c.w / 2 + (2 * i + 1 - COUNT as i32) * 9,
                y + 48 + (t * 3. + i as f32).sin().round() as i32,
            );
        }
    } else {
        c.center(y + 44, &format!("Find all {COUNT} for a new end"), PINK);
    }
    c.center(y + 60, "Enter menu   Q quit", MINT);
}

fn hud(c: &mut Canvas, g: &Game) {
    c.rect(0, 0, c.w, 12, SKY);
    for i in 0..3 {
        let ink = if i < g.pip.hearts { PINK } else { STONE };
        let x = 6 + 10 * i as i32;
        c.rect(x - 3, 3, 3, 3, ink);
        c.rect(x + 1, 3, 3, 3, ink);
        for j in 0..4 {
            c.line(x - 3 + j, 5 + j, x + 3 - j, 5 + j, ink);
        }
        note(
            c,
            c.w - 30 + i as i32 * 10,
            6,
            if g.notes[i as usize] { GOLD } else { STONE },
        );
    }
    if c.braille {
        c.center(2, &format!("{} {}", g.index + 1, g.level.title), ICE);
    } else {
        let mode = if g.practice { "Practice   " } else { "" };
        c.center(
            0,
            &format!("{mode}{} / {COUNT}    {}", g.index + 1, g.level.title),
            WHITE,
        );
        let guide = if g.hint_left > 0. {
            g.hint
        } else if let Some(i) = g.notes.iter().position(|&n| !n) {
            if g.level.notes[i].0 < g.pip.x {
                "< Next note"
            } else {
                "Next note >"
            }
        } else if g.pip.x > g.level.bell {
            "< Bell"
        } else {
            "Bell >"
        };
        c.center(6, guide, GOLD);
    }
    c.rect(3, 10, 26, 1, STONE);
    c.rect(
        3,
        10,
        (26. * (1. - g.pip.song / SONG_DELAY)) as i32,
        1,
        BLUE,
    );
    if g.stamps[g.index] {
        stamp(c, c.w - 43, 6);
    }
    let y = c.h - 8;
    c.rect(0, y - 1, c.w, 9, SKY);
    if !c.braille {
        let p = &g.pip;
        let abilities = [
            (2, "X Sing", p.song, BLUE),
            if !p.can_dash() && p.dash_wait <= 0. {
                (24, "C Land", 0., FOAM)
            } else {
                (24, "C Dash", p.dash_wait, MINT)
            },
            (46, if p.gliding { "Z Fold" } else { "Z Glide" }, 0., ICE),
            (
                70,
                if p.shielded() {
                    "V Guarding"
                } else {
                    "V Shield"
                },
                if p.shielded() { 0. } else { p.shield_wait },
                GOLD,
            ),
        ];
        let left = c.w / 2 - 80;
        for (dx, label, wait, color) in abilities {
            if wait > 0. {
                c.label(left + dx, y, &format!("{label} {:.0}s", wait.ceil()), FOAM);
            } else {
                c.label(left + dx, y, label, color);
            }
        }
        c.label(left + 100, y, "H Help", WHITE);
        c.label(left + 124, y, "T Text", ICE);
        c.label(left + 144, y, "Q Quit", ICE);
        let hint = match g.index {
            3 if p.x < 150. => "Double jump, then press C to dash across the gap.",
            4 if p.x < 280. => "Jump from the high ledge and tap Z to glide.",
            5 if p.x < 110. => "Press V just before crossing the spikes.",
            _ => "A / D  Move       Space  Double jump       S  Brake",
        };
        c.center(y + 4, hint, WHITE);
        return;
    }
    if g.hint_left > 0. {
        c.center(y, g.hint, GOLD);
    } else if g.index == 0 && g.pip.x < 80. {
        c.center(y, "A/D MOVE  SPACE JUMP  H ?", MINT);
    } else if g.index == 0 && g.pip.x < 145. {
        c.center(y, "X SING   JUMP TWICE   H ?", MINT);
    } else {
        c.text(
            4,
            y,
            "X SING",
            if g.pip.song > 0. { SHADE } else { BLUE },
            1,
        );
        c.text(c.w - 40, y, "H HELP", FOAM, 1);
        if g.notes.iter().all(|n| *n) {
            c.center(y, "BELL >", GOLD);
        } else if let Some(i) = g.notes.iter().position(|n| !n) {
            c.center(
                y,
                if g.level.notes[i].0 < g.pip.x {
                    "< NOTE"
                } else {
                    "NOTE >"
                },
                GOLD,
            );
        }
    }
}

pub fn draw(c: &mut Canvas, g: &Game, t: f32) {
    c.braille = g.braille;
    c.clear();
    if g.mode == Mode::Ring && g.elapsed >= flight::LIFTOFF {
        flight::crossing(c, g);
        return;
    }
    scene(c, g, t);
    if g.arrival > 0. {
        flight::cover(c, g.arrival_from, 2. - g.arrival / ARRIVAL);
    }
}

fn scene(c: &mut Canvas, g: &Game, t: f32) {
    if g.mode == Mode::Title {
        title(c, g, t);
        return;
    }
    if matches!(g.mode, Mode::Ending | Mode::Won) {
        let rise = if g.mode == Mode::Ending && g.page == 0 {
            (g.elapsed / 1.8).min(1.)
        } else {
            1.
        };
        scenery::sunrise(c, t, rise);
        if g.mode == Mode::Won {
            won(c, g, t);
        } else {
            let x = c.w / 2 - 42 + (4. * (t * 0.9).sin()) as i32;
            let y = c.h / 2 + 28 + (t * 2.7).sin().round() as i32;
            for dy in 0..6 {
                c.rect(
                    x - 20 + dy,
                    y + dy,
                    41 - dy * 2,
                    1,
                    if dy == 0 { ORANGE } else { LEAF },
                );
            }
            pip(c, &Pip::new((0., 0.)), x, y, t);
            dialogue(c, g, t);
        }
        return;
    }
    let cam = (g.camera.round() as i32).max(g.pip.x as i32 - c.w + 20);
    // Pan up on high jumps so Pip's ears stay below the status bar.
    let base = (c.h - 96).max(32 - g.pip.y.round() as i32);
    let pos = |x: f32, y: f32| (x.round() as i32 - cam, y.round() as i32 + base);
    scenery::sky(c, cam, c.h - 96, t, g.index);
    for &l in &g.level.ledges {
        let (x, y) = pos(l.left(g.time), l.y);
        scenery::ledge(c, x, y, l.width as i32, base + 82, l.travel > 0., t);
    }
    for &(x, y, w) in &g.level.spikes {
        let (x, y) = pos(x, y);
        for i in (0..w as i32).step_by(4) {
            for j in 0..5 {
                c.line(
                    x + i + 1 - j / 3,
                    y - 5 + j,
                    x + i + 1 + j / 2,
                    y - 5 + j,
                    PINK,
                );
            }
        }
    }
    for &(x, y) in &g.level.springs {
        let (x, y) = pos(x, y);
        let rise = (t * 8.).sin().round() as i32;
        c.line(x, y, x, y - 5 + rise, MINT);
        c.rect(x - 5, y - 5 + rise, 11, 2, MINT);
        for s in [-1, 1] {
            c.line(x, y - 11 + rise, x + s * 3, y - 8 + rise, MINT);
        }
    }
    for (i, &(x, y)) in g.level.notes.iter().enumerate() {
        let (x, y) = pos(x, y);
        if !g.notes[i] {
            let dy = ((t * 4. + i as f32).sin() * 2.) as i32;
            c.disk(x, y - 10 + dy, 6, SKY);
            note(c, x, y - 10 + dy, GOLD);
            star(c, x + 6, y - 12 - dy, 1, GOLD);
        } else {
            c.line(x, y - 10, x, y - 1, SHADE);
            c.line(x, y - 10, x + 5, y - 9, GOLD);
            c.line(x, y - 8, x + 5, y - 9, GOLD);
        }
    }
    if !g.stamps[g.index] {
        let (x, y) = pos(g.level.stamp.0, g.level.stamp.1);
        stamp(c, x, y + ((t * 3.).sin() * 2.) as i32);
    }
    let (bx, by) = pos(g.level.bell, g.bell_y());
    let swing = if g.mode == Mode::Ring {
        (g.elapsed * 8.).sin()
    } else {
        0.
    };
    bell(c, bx, by, t, g.notes.iter().all(|n| *n), swing);
    for (e, spawn) in g.enemies.iter().zip(&g.level.enemies) {
        if e.alive {
            let (x, y) = pos(e.x, e.y);
            enemy(c, e, spawn.kind, x, y, t + spawn.x);
        }
    }
    for shot in &g.shots {
        let (x, y) = pos(shot.x, shot.y);
        c.disk(x, y, 2, ORANGE);
        c.dot(x, y, WHITE);
    }
    for p in &g.particles {
        let (x, y) = pos(p.x, p.y);
        c.dot(
            x,
            y,
            match p.color {
                Spark::Rose => PINK,
                Spark::Gold => GOLD,
                Spark::Aqua => MINT,
            },
        );
    }
    let (x, y) = pos(g.pip.x, g.pip.y);
    if let Some(r) = g.radius() {
        c.ring(x, y - 6, r as i32, BLUE);
        c.ring(x, y - 6, (r * 0.68) as i32, MINT);
    }
    if g.pip.invulnerable <= 0. || (t * 18.) as i32 % 3 != 0 {
        pip(c, &g.pip, x, y, t);
    }
    match g.mode {
        Mode::Play => hud(c, g),
        Mode::Pause => pause(c),
        Mode::Ring => flight::depart(c, g, bx, by - 19),
        Mode::Talk => {
            // Moss hovers beside Pip, beating her wings faster while talking.
            let speaking = g.dialogue()[g.page].0 == "MOSS";
            let mx = x + 22;
            let my = y - 13 + ((t * 3.).sin() * 2.) as i32;
            moss(c, mx, my, t, speaking);
            dialogue(c, g, t);
        }
        Mode::Title | Mode::Ending | Mode::Won => unreachable!(),
    }
}
