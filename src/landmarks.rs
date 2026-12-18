//! Distant silhouettes. Keep these in the low inks so enemies and pickups
//! can replace them even when both fall inside the same Braille cell.
use crate::{canvas::*, scenery::hash, sprites::star};
use std::f32::consts::TAU;

pub fn draw(c: &mut Canvas, stage: usize, x: i32, y: i32, t: f32) {
    match stage {
        0 => lighthouse(c, x, y, t),
        1 => kites(c, x, y, t),
        2 => volcano(c, x, y, t),
        3 => airship(c, x, y, t),
        4 => willow(c, x, y, t),
        5 => crane(c, x, y, t),
        6 => observatory(c, x, y, t),
        _ => {}
    }
}

fn lighthouse(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let reach = (55. * (t * 0.83).sin()) as i32;
    for i in 1..reach.abs() {
        let u = x + i * reach.signum();
        let v = y - i / 10;
        let radius = i / 8;
        c.line(
            u,
            v - radius,
            u,
            v + radius,
            if i < 20 { NEAR } else { FAR },
        );
        c.dot(u, v - radius, STONE);
        c.dot(u, v + radius, NEAR);
    }
    for i in 0..55 {
        let r = 4 + i / 12;
        c.rect(x - r, y + 4 + i, 2 * r + 1, 1, SKY);
        c.rect(
            x - r,
            y + 4 + i,
            2 * r + 1,
            1,
            if (i / 8) % 2 == 0 { STONE } else { FAR },
        );
        c.dot(x + r, y + 4 + i, SHADE);
    }
    for dy in [9, 25, 41] {
        c.rect(x - 1, y + dy, 2, 4, SKY);
    }
    c.rect(x - 6, y + 3, 13, 2, SHADE);
    c.rect(x - 3, y - 3, 7, 6, SKY);
    for s in [-1, 1] {
        c.line(x + s * 4, y - 4, x + s * 4, y + 3, STONE);
        c.line(x + s * 6, y - 3, x, y - 8, SHADE);
    }
    c.line(x, y - 8, x, y - 12, STONE);
    star(c, x, y, if reach.abs() < 10 { 3 } else { 2 }, FOAM);
}

fn kites(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for i in 0..3 {
        let phase = t * 1.6 + i as f32 * 2.;
        let u = x + i * 18 + (phase.sin() * 4.) as i32;
        let v = y + 6 - i * 5 + (phase.cos() * 3.) as i32;
        let size = if i == 0 { 6 } else { 4 };
        for s in [-1, 1] {
            c.line(u, v - size, u + s * size, v, SHADE);
            c.line(u, v + size + 2, u + s * size, v, SHADE);
        }
        c.line(u, v - size, u, v + size + 2, STONE);
        c.line(u - size, v, u + size, v, FOAM);
        for j in 0..22 {
            let px = u - j / 2 + ((phase - j as f32 * 0.45).sin() * 2.) as i32;
            c.dot(px, v + size + j + 2, STONE);
            if j % 7 == 3 {
                c.line(px - 1, v + size + j + 1, px + 1, v + size + j + 3, SHADE);
            }
        }
    }
}

fn volcano(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for j in 0..44 {
        let r = 7 + j * 3 / 4 + j * j / 92;
        c.rect(x - r, y + j, 2 * r, 1, SKY);
        c.rect(x - r, y + j, 2 * r, 1, FAR);
        for s in [-1, 1] {
            c.dot(x + r * s, y + j, STONE);
            let u = x + s * (r / 2 + ((j as f32 * 0.45).cos() * 2.) as i32);
            if j < 28 {
                c.dot(
                    u,
                    y + j,
                    if (j - (t * 8.) as i32).rem_euclid(10) < 4 {
                        FOAM
                    } else {
                        SHADE
                    },
                );
            }
        }
    }
    c.line(x - 7, y, x + 7, y, FOAM);
    for i in 0..24 {
        let age = (t * 0.68 + hash(i) as f32 * 0.01).fract();
        let px = x + ((hash(i + 1) % 47 - 23) as f32 * age) as i32;
        let py = y - ((53. + (hash(i) % 26) as f32) * age * (1. - age)) as i32;
        c.dot(px, py, if i % 3 == 0 { FOAM } else { STONE });
    }
}

fn airship(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let y = y + ((t * 1.7).sin() * 3.) as i32;
    for dx in -18..=18 {
        let h = (8. * (1. - (dx as f32 / 18.).powi(2)).sqrt()) as i32;
        c.rect(x + dx, y - h, 1, 2 * h + 1, SKY);
        c.rect(
            x + dx,
            y - h,
            1,
            2 * h + 1,
            if dx % 7 == 0 { STONE } else { NEAR },
        );
        c.dot(x + dx, y - h, SHADE);
        c.dot(x + dx, y + 1, STONE);
    }
    for s in [-1, 1] {
        c.line(x + 10 * s, y + 6, x + 5 * s, y + 13, STONE);
        c.line(x - 16, y, x - 22, y + s * 6, SHADE);
        c.line(x - 22, y + s * 6, x - 22, y, STONE);
    }
    c.rect(x - 6, y + 12, 13, 4, STONE);
    for dx in [-4, 0, 4] {
        c.dot(x + dx, y + 13, FOAM);
    }
    let blade = ((t * 16.).cos() * 4.) as i32;
    c.line(x - 9, y + 14 - blade, x - 9, y + 14 + blade, SHADE);
}

fn willow(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for k in -3..=3 {
        let u = x + k * 8;
        let top = y + k * k / 2;
        c.disk(u, top, 7, NEAR);
        let len = 12 + hash(k + 61) % 16;
        for i in 0..len {
            let dx = ((t * 1.45 + k as f32 + i as f32 * 0.12).sin() * i as f32 / 8.) as i32;
            let v = top + i;
            c.dot(u + dx, v, STONE);
            if i % 4 == 0 {
                c.line(u + dx - 2, v - 1, u + dx + 2, v + 1, SHADE);
            }
            if i == len - 1 && k % 2 != 0 {
                c.disk(u + dx, v + 2, 3, SKY);
                c.disk(u + dx, v + 2, 2, SHADE);
                c.line(u + dx, v + 1, u + dx, v + 3, FOAM);
            }
        }
    }
    for k in 0..16 {
        let phase = t * 1.9 + k as f32;
        let u = x + hash(k + 16) % 63 - 31 + (phase.sin() * 3.) as i32;
        let v = y + hash(k + 7) % 34 + (phase.cos() * 4.) as i32;
        if phase.cos() > 0. {
            star(c, u, v, 1, FOAM);
        }
    }
}

fn crane(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for i in 0..6 {
        let v = y + i * 9;
        for s in [-1, 1] {
            c.line(x + s * 4, v, x + s * 4, v + 9, STONE);
            c.line(x + s * 4, v, x - s * 4, v + 9, NEAR);
        }
    }
    c.rect(x - 12, y, 43, 3, STONE);
    c.rect(x - 13, y + 2, 8, 7, NEAR);
    c.line(x - 12, y, x, y - 11, SHADE);
    c.line(x, y - 11, x + 30, y, SHADE);
    c.line(x, y - 11, x, y, SHADE);
    let u = x + 21 + (t.sin() * 7.) as i32;
    let v = y + 18 + ((t * 1.5).cos() * 7.) as i32;
    c.line(u, y, u, v, STONE);
    c.rect(u - 5, v, 11, 8, SKY);
    c.rect(u - 5, v, 11, 8, NEAR);
    for s in [-1, 1] {
        c.line(u - s * 5, v, u + s * 5, v + 7, SHADE);
    }
    star(c, x, y - 12, 1, FOAM);
}

fn observatory(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for s in [-1, 1] {
        c.line(x + s * 6, y + 14, x + s * 12, y + 49, STONE);
        c.line(x + s * 6, y + 14, x - s * 8, y + 30, STONE);
    }
    c.disk(x, y, 15, SKY);
    c.ring(x, y, 14, SHADE);
    c.ring(x, y, 10, NEAR);
    for i in 0..16 {
        let a = i as f32 * TAU / 16. + t * 0.24;
        let (u, v) = a.sin_cos();
        c.line(
            x + (u * 12.) as i32,
            y + (v * 12.) as i32,
            x + (u * 16.) as i32,
            y + (v * 16.) as i32,
            STONE,
        );
    }
    for i in 0..96 {
        let a = i as f32 * TAU / 96.;
        let u = (a.cos() * 20.) as i32;
        let v = (a.sin() * 6.) as i32 - u / 3;
        c.dot(x + u, y + v, STONE);
        if i == (t * 14.) as i32 % 96 {
            star(c, x + u, y + v, 2, FOAM);
        }
    }
    star(c, x, y, 4, FOAM);
}
