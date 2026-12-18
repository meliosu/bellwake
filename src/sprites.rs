use crate::{
    canvas::*,
    game::{Enemy, Pip},
    level::Kind,
};

pub fn star(c: &mut Canvas, x: i32, y: i32, r: i32, ink: Ink) {
    c.line(x - r, y, x + r, y, ink);
    c.line(x, y - r, x, y + r, ink);
}

pub fn note(c: &mut Canvas, x: i32, y: i32, ink: Ink) {
    c.disk(x - 1, y + 2, 2, ink);
    c.rect(x, y - 5, 1, 8, ink);
    c.line(x, y - 5, x + 3, y - 3, ink);
    c.line(x, y - 4, x + 3, y - 2, ink);
}

pub fn stamp(c: &mut Canvas, x: i32, y: i32) {
    c.rect(x - 5, y - 4, 11, 9, SKY);
    c.rect(x - 4, y - 3, 9, 7, PINK);
    for a in -2..=2 {
        c.dot(x + 2 * a, y - 4, PINK);
        c.dot(x + 2 * a, y + 4, PINK);
    }
    c.line(x - 4, y - 2, x, y + 1, SKY);
    c.line(x + 4, y - 2, x, y + 1, SKY);
}

pub fn pip(c: &mut Canvas, p: &Pip, x: i32, y: i32, t: f32) {
    let dir = p.facing as i32;
    if p.shielded() {
        c.ring(x, y - 8, 14, GOLD);
        let (u, v) = (t * 5.).sin_cos();
        for s in [-1, 1] {
            star(
                c,
                x + s * (u * 14.).round() as i32,
                y - 8 + s * (v * 14.).round() as i32,
                1,
                WHITE,
            );
        }
    }
    if p.dash > 0. {
        for j in 0..5 {
            let len = 12 + ((t * 42. + j as f32).sin() * 7.) as i32;
            c.line(
                x - dir * 6,
                y - 4 - j * 2,
                x - dir * (6 + len),
                y - 4 - j * 2,
                if j % 2 == 0 { MINT } else { BLUE },
            );
        }
    }
    if p.gliding && p.dash == 0. {
        for i in -13..=13 {
            let wave = (t * 7. + i as f32 * 0.25).sin().round() as i32;
            let top = y - 21 + i * i / 28 + wave;
            c.rect(x + i, top, 1, 3, ORANGE);
            if i % 6 == 0 {
                c.line(x + i, top + 3, x + i / 3, y - 6, FOAM);
            }
        }
    }
    let air = p.floor.is_none() && p.vy != 0.;
    let running = !air && p.vx.abs() > 4.;
    let step = p.stride.sin();
    let bob = if p.landing > 0. {
        2
    } else if running {
        -(step.abs() * 2.) as i32
    } else {
        (t * 3.).sin().round() as i32
    };
    let head = y - 10 + bob;
    let lean = if running { dir } else { 0 };
    let hx = x + lean;
    c.disk(hx, head, 6, SKY);
    // Ears trail in the wind and spread out on the second jump.
    for side in [-1, 1] {
        let (dx, dy) = if p.flapping > 0. {
            (side * 6, ((p.flapping * 28.).sin() * 4.) as i32 - 1)
        } else if air && p.vy > 0. {
            (side * 3, -5)
        } else if running || air {
            (-dir * 4, -3 + side)
        } else {
            (side + ((t * 3.4).sin() * 1.5) as i32, -5)
        };
        let base = hx + side * 2;
        for w in 0..2 {
            c.line(base + w, head - 2, base + dx + w, head - 3 + dy, WHITE);
        }
    }
    // Feet move in opposition, then tuck on ascent and extend for landing.
    for side in [-1, 1] {
        let (dx, lift) = if air {
            (side * 3, if p.vy < 0. && side == dir { 3 } else { 0 })
        } else if running {
            (
                side * (step * 3.).round() as i32,
                (p.stride.cos() * side as f32 * 2.).max(0.) as i32,
            )
        } else {
            (side * 2, 0)
        };
        c.line(x + side, y - 4, x + dx, y - 1 - lift, ICE);
        c.rect(x + dx - 1, y - 2 - lift, 3, 2, WHITE);
    }
    c.disk(x - 3 * dir, y - 4, 1, WHITE);
    c.rect(x - 2, y - 6, 5, 4, BLUE);
    c.rect(x - 3 * dir - 1, y - 6, 3, 3, ORANGE);
    c.rect(hx - 3, head - 3, 7, 7, WHITE);
    c.rect(hx - 4, head - 2, 9, 5, WHITE);
    let blink = t % 3.7 < 0.12;
    for offset in [-1, 2] {
        c.rect(
            hx + offset * dir,
            head - 1,
            1,
            if blink { 1 } else { 3 },
            SKY,
        );
    }
    c.rect(hx - 3, head + 3, 7, 2, ORANGE);
    let mut last = head + 4;
    for i in 1..=10 {
        let sy = head + 4 + ((i as f32 * 0.68 - t * 11.).sin() * 1.3) as i32
            - (if air {
                (p.vy * i as f32 / 260.) as i32
            } else if running {
                i / 4
            } else {
                -i / 3
            });
        c.line(hx - dir * (i + 2), last, hx - dir * (i + 3), sy, ORANGE);
        c.dot(hx - dir * (i + 3), sy + 1, ORANGE);
        last = sy;
    }
}

pub fn enemy(c: &mut Canvas, e: &Enemy, kind: Kind, x: i32, y: i32, t: f32) {
    let f = e.face as i32;
    match kind {
        Kind::Crab => {
            let walk = t * 19. + x as f32 * 0.1;
            let y = y + (walk.sin() * 0.8).round() as i32;
            c.disk(x, y, 5, SKY);
            for s in [-1, 1] {
                for leg in 0..=1 {
                    let k = s * (leg * 3 + 2);
                    let lift = ((walk + leg as f32 * 3.).sin() * s as f32 * 2.).max(0.) as i32;
                    c.line(x + k, y + 1, x + k + s, y + 4 - lift, PINK);
                }
                let claw = y - 2 + (t * 6. + s as f32).sin().round() as i32;
                c.line(x + 3 * s, y, x + 7 * s, claw, ORANGE);
                c.disk(x + 7 * s, claw, 2, PINK);
                c.rect(x + 7 * s, claw - 2, 1, 2, SKY);
            }
            c.rect(x - 4, y - 1, 9, 4, PINK);
            c.rect(x - 3, y - 3, 7, 4, PINK);
            for s in [-1, 1] {
                c.rect(x + 2 * s, y - 4, 2, 3, GOLD);
                c.dot(x + 2 * s + (f + 1) / 2, y - 3, SKY);
            }
            c.rect(x - 1, y + 1, 3, 1, SKY);
        }
        Kind::Moth => {
            let flap = (t * 15.).sin();
            for s in [-1, 1] {
                let tip = y + (flap * 6.) as i32;
                for i in 2..=7 {
                    c.line(
                        x + i * s,
                        y + 1 + (tip - y) * i / 7,
                        x + i * s,
                        y - 3 + (tip - y) * i / 7,
                        PINK,
                    );
                }
                c.line(x + s * 2, y + 2, x + 5 * s, tip + 3, ORANGE);
                c.dot(x + 6 * s, tip - 1, SKY);
                c.line(x, y - 2, x + 3 * s, y - 5, PINK);
            }
            c.disk(x, y, 3, SKY);
            c.rect(x - 1, y - 2, 3, 6, ORANGE);
            c.rect(x - 1 + f, y - 2, 3, 2, GOLD);
        }
        Kind::Frog => {
            let stretch = (e.lift * 3.).round() as i32;
            c.disk(x, y, 5, SKY);
            c.rect(x - 5, y - 2 - stretch, 11, 5 + stretch, PINK);
            for s in [-1, 1] {
                c.disk(x + s * 3, y - 3 - stretch, 2, MINT);
                c.dot(x + s * 3 + f, y - 3 - stretch, SKY);
                let knee = x + 6 * s;
                c.line(x + 3 * s, y + 1, knee, y - 1 + stretch, ORANGE);
                c.line(
                    knee,
                    y - 1 + stretch,
                    knee - f * stretch,
                    y + 4 + stretch,
                    PINK,
                );
                c.rect(knee - f * stretch - 1, y + 4 + stretch, 3, 1, MINT);
            }
            c.line(x - 2, y, x + 2, y, SKY);
        }
        Kind::Owl => {
            let warning = e.fire > 2.1;
            let color = if warning && (t * 16.) as i32 % 2 == 0 {
                GOLD
            } else {
                PINK
            };
            for s in [-1, 1] {
                let wing = if e.lift > 0. {
                    -7
                } else {
                    (t * 9.).sin().mul_add(6., -1.) as i32
                };
                for i in 0..3 {
                    c.line(
                        x + s * 3,
                        y + i,
                        x + s * (12 - i * 2),
                        y + wing + i * 2,
                        color,
                    );
                }
                c.line(x + s * 2, y - 2, x + s * 5, y - 7, color);
            }
            c.disk(x, y, 5, color);
            for s in [-1, 1] {
                c.disk(x + s * 2, y - 1, 2, SKY);
                c.dot(x + s * 2 + f, y - 1, GOLD);
                c.line(x + s * 2, y + 4, x + s * 3, y + 6, ORANGE);
            }
            c.dot(x, y + 2, GOLD);
            if warning {
                star(c, x, y - 9, 2, GOLD);
            }
        }
        Kind::Puffer => {
            let charge = (1. - e.fire / 0.75).clamp(0., 1.);
            let r = 4 + (charge * 4.).round() as i32;
            let color = if charge > 0.7 { GOLD } else { PINK };
            c.disk(x, y, r, color);
            for i in 0..10 {
                let (u, v) = (i as f32 * std::f32::consts::TAU / 10.).sin_cos();
                let end = (r + 3) as f32;
                c.line(x, y, x + (u * end) as i32, y + (v * end) as i32, color);
            }
            let tail = (t * 12.).sin().round() as i32;
            for dy in [-2, 0, 2] {
                c.line(x - f * r, y, x - f * (r + 4), y + dy + tail, ORANGE);
            }
            c.disk(x + f * 2, y - 1, 2, SKY);
            c.dot(x + f * 3, y - 1, WHITE);
            c.rect(x + f * r - 1, y + 1, 3, 2, ORANGE);
        }
        Kind::Cannon => {
            let charge = e.fire < 0.52;
            let recoil = if e.fire > 2.16 { 2 } else { 0 };
            c.rect(x - 6, y + 4, 13, 2, PINK);
            c.rect(x - 4, y, 9, 5, ORANGE);
            c.disk(x, y - 1, 6, SKY);
            c.disk(x, y - 1, 5, if charge { GOLD } else { PINK });
            c.disk(x + f * (2 - recoil), y - 1, 3, SKY);
            c.disk(
                x + f * (3 - recoil),
                y - 1,
                if charge { 2 } else { 1 },
                ORANGE,
            );
            if charge {
                star(
                    c,
                    x + f * 7,
                    y - 1,
                    1 + (t * 18.).sin().abs().round() as i32,
                    GOLD,
                );
            }
        }
    }
}

pub fn bell(c: &mut Canvas, x: i32, ground: i32, t: f32, awake: bool, swing: f32) {
    let top = ground - 34;
    c.rect(x - 15, top, 31, 33, SKY);
    for s in [-1, 1] {
        c.rect(x + s * 13 - 1, top, 3, 34, STONE);
        c.line(x + s * 13, top + 9, x + s * 6, top + 2, SHADE);
        c.rect(x + s * 13 - 2, ground - 4, 5, 4, SHADE);
        c.line(x + s * 18, top + 1, x, top - 5, FOAM);
        c.line(x + s * 17, top + 2, x, top - 4, SHADE);
    }
    c.rect(x - 16, top + 2, 33, 2, SHADE);
    c.line(x, top, x, top + 8, FOAM);
    let color = if awake { GOLD } else { SHADE };
    let dx = (swing * 6.) as i32;
    let y = top + 8;
    c.disk(x + dx, y + 12, 2, color);
    for i in 0..=11 {
        let w = match i {
            0 => 2,
            1 => 4,
            2..=7 => 5,
            8 | 9 => 6,
            _ => 8,
        };
        let cx = x + dx * i / 11;
        c.rect(
            cx - w,
            y + i,
            2 * w + 1,
            1,
            if i == 9 { SKY } else { color },
        );
        if i > 2 && i < 8 {
            c.dot(cx - 3, y + i, SKY);
        }
    }
    if awake {
        for s in [-1, 1] {
            star(
                c,
                x + s * 9,
                y + ((t * 4. + s as f32).sin() * 3.) as i32,
                1,
                GOLD,
            );
        }
    }
}

pub fn moss(c: &mut Canvas, x: i32, y: i32, t: f32, speaking: bool) {
    let flap = (t * if speaking { 20. } else { 10. }).sin();
    for side in [-1, 1] {
        c.line(x, y, x + side * 6, y - 2 + (flap * 4.) as i32, ICE);
    }
    c.disk(x, y, 3, MINT);
    c.dot(x - 1, y - 1, SKY);
    c.dot(x + 1, y - 1, SKY);
    if speaking {
        c.line(x - 1, y + 1, x + 1, y + 1, SKY);
    }
}
