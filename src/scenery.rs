use crate::canvas::*;
use crate::sprites::star;

pub fn hash(i: i32) -> i32 {
    let v = (i as u32).wrapping_mul(0x9e3779b9);
    ((v ^ (v >> 16)) % 10007) as i32
}

pub fn sky(c: &mut Canvas, cam: i32, base: i32, t: f32, stage: usize) {
    let sea = base + 82;
    for i in 1..c.w / 2 {
        let x = (hash(i) - cam / 15).rem_euclid(c.w);
        let y = hash(i + 121) % (sea - 10);
        let light = (t * 2. + i as f32).sin();
        if light > 0.92 && i % 5 == 1 {
            star(c, x, y, 1, FOAM);
        } else {
            c.dot(x, y, if light > 0.5 { SHADE } else { NEAR });
        }
    }
    // A slowly drifting constellation, with a much faster meteor overhead.
    let origin = c.w / 2 - cam / 14;
    let high = base / 2 + 21;
    let points = [
        (-22, 4),
        (-16, 0),
        (-8, 1),
        (-1, -5),
        (8, 1),
        (3, 7),
        (-8, 1),
    ];
    for pair in points.windows(2) {
        let [(u, v), (x, y)] = [pair[0], pair[1]];
        c.line(origin + u, high + v, origin + x, high + y, FAR);
        star(c, origin + u, high + v, if u == -1 { 1 } else { 0 }, SHADE);
    }
    let clock = t + stage as f32 * 1.3;
    let age = clock % 7.;
    if age < 1.6 {
        let x = (age * 105.) as i32 - 10;
        let y = base / 3 + 9 + (age * 18.) as i32;
        c.line(x - 23, y - 5, x, y, NEAR);
        c.line(x - 10, y - 2, x, y, SHADE);
        star(c, x, y, 1, FOAM);
    }
    // Keep the moon clear of the elevated starting notes on these islands.
    let moon = if matches!(stage, 2 | 4) {
        c.w * 7 / 8
    } else {
        c.w * 3 / 4
    } - cam / 26;
    let my = base + 28;
    c.ring(moon, my, 17, NEAR);
    c.ring(moon, my, 14, STONE);
    c.disk(
        moon,
        my,
        12,
        if matches!(stage, 2 | 6) { ORANGE } else { FOAM },
    );
    if stage < 3 || stage == 4 {
        c.disk(moon + 5, my - 4, 10, SKY);
    }
    for i in 0..10 {
        let x = (hash(i) - cam / 9 + (t * 2.) as i32).rem_euclid(c.w + 50) - 35;
        let y = my + hash(i + 9) % 33 - 12;
        c.line(x, y, x + hash(i) % 24 + 10, y, NEAR);
        c.line(x + 6, y - 2, x + 19, y - 2, NEAR);
    }
    // Far peaks sit behind chimneys and drift more slowly than the roofs.
    for x in 0..c.w {
        let u = (x + cam / 11) as f32;
        let hill = sea - 26
            + (9. * (u * 0.046).cos() + 4. * (u * 0.13).sin() + 2. * (u * 0.22).sin()) as i32;
        c.line(x, hill, x, sea, FAR);
        c.dot(x, hill, NEAR);
    }
    // Two distant shorelines scroll at different speeds.
    for (spacing, speed, color) in [(19, 7, FAR), (34, 3, NEAR)] {
        let scroll = cam / speed;
        for i in scroll / spacing - 2..=(c.w + scroll) / spacing + 1 {
            let seed = hash(i + 57 + spacing);
            let x = i * spacing - scroll;
            let y = sea - 10 - seed % 21;
            let w = spacing / 2 - 2;
            if speed == 3 && matches!(stage, 0 | 1 | 5) {
                // Lines of bunting sag between neighboring chimneys.
                let next = sea - 10 - hash(i + 58 + spacing) % 21;
                for j in 0..spacing {
                    let p = j as f32 / spacing as f32;
                    let v = y - w - 3 + ((next - y) as f32 * p + 31. * p * (1. - p)) as i32;
                    c.dot(x + j, v, STONE);
                    if j % 7 == 3 {
                        let sway = (t * 4. + j as f32).sin().round() as i32;
                        c.line(x + j, v, x + j + sway, v + 3, SHADE);
                    }
                }
            }
            c.rect(x - w, y, w * 2, sea - y, color);
            if speed == 3 {
                c.line(x - w, y, x + w, y, STONE);
            }
            for j in 0..w + 2 {
                c.line(x - w - 2 + j, y - j, x + w + 2 - j, y - j, color);
            }
            c.line(x, y - w, x, y - w - 6, color);
            if speed == 3 {
                for j in 0..3 {
                    for k in -1..=1 {
                        c.rect(x + k * 7 - 1, y + 2 + j * 7, 2, 4, SKY);
                        c.rect(
                            x + k * 7 - 1,
                            y + 2 + j * 7,
                            2,
                            4,
                            if hash(i * 9 + j * 3 + k) % 7 == 1 {
                                SHADE
                            } else {
                                FAR
                            },
                        );
                    }
                }
                if stage == 1 || (stage == 3 && (i + 1) % 3 == 0) {
                    let hub = y - w - 4;
                    for k in 0..4 {
                        let a = t * 0.55 + k as f32 * std::f32::consts::FRAC_PI_2;
                        let (u, v) = a.sin_cos();
                        for d in 3..16 {
                            let px = x + (u * d as f32) as i32;
                            let py = hub + (v * d as f32) as i32;
                            c.line(px, py, px + (v * 3.) as i32, py - (u * 3.) as i32, STONE);
                        }
                        c.line(x, hub, x + (u * 16.) as i32, hub + (v * 16.) as i32, STONE);
                    }
                    c.disk(x, hub, 2, SHADE);
                } else if stage == 2 {
                    // Sparks rise from the reef's chimneys.
                    for k in 0..7 {
                        let age = (t * 0.48 + k as f32 * 0.14).fract();
                        let rise = (age * 27.) as i32;
                        let drift = ((age * 8. + i as f32).sin() * 3.) as i32;
                        c.dot(
                            x + drift,
                            y - w - 6 - rise,
                            if k % 2 == 0 { FOAM } else { SHADE },
                        );
                    }
                } else if stage == 6 {
                    for side in [-1, 1] {
                        c.line(x + side * 7, y - 7, x + side * 7, y - 23, STONE);
                        star(c, x + side * 7, y - 24, 2, SHADE);
                    }
                }
            }
        }
    }
    match stage {
        3 => {
            for i in 0..18 {
                let x = (hash(i) + (t * 46.) as i32).rem_euclid(c.w + 28) - 28;
                let y = hash(i + 8) % sea;
                let tip = y + ((t * 3. + i as f32).sin() * 2.) as i32;
                c.line(x, y, x + 14, y, STONE);
                c.line(x + 14, y, x + 18, tip, STONE);
            }
        }
        4 => {
            for i in 0..(c.w / 30 + 2) {
                let x = i * 33 - (cam / 3) % 33;
                let top = sea - 22 - hash(i + cam / 99) % 23;
                c.rect(x - 2, top, 4, sea - top, NEAR);
                for dx in [-8, 0, 8] {
                    c.disk(x + dx, top + dx.abs() - 5, 10, NEAR);
                    for k in -2..=2 {
                        let drop = hash(dx + k + i + cam / 99) % 16;
                        c.line(x + dx + k * 3, top, x + dx + k * 3, top + drop, STONE);
                    }
                }
            }
        }
        5 if t % 4. < 0.3 => {
            let mut x = hash((t / 4.) as i32 + 1) % c.w;
            for y in (0..sea - 25).step_by(7) {
                let end = x + hash(y) % 16 - 8;
                c.line(x, y, end, y + 7, FOAM);
                x = end;
            }
        }
        _ => {}
    }
    let scroll = cam / 4;
    for i in scroll / 134 - 1..=(c.w + scroll) / 134 + 1 {
        let x = 38 + 134 * i - scroll;
        let y = base + 30 + hash(i + 37) % 5;
        if x >= -60 && x <= c.w + 60 {
            crate::landmarks::draw(c, stage, x, y, t + i as f32 * 1.7);
        }
    }
    if matches!(stage, 0 | 1 | 3 | 6) {
        for i in 0..4 {
            let x = (hash(52) + i * 13 + (t * 9.) as i32 - cam / 8).rem_euclid(c.w + 16) - 8;
            let y = base + 19 + i % 3 * 4 + ((i as f32 + t * 1.3).sin() * 3.) as i32;
            let tip = y + ((t * 6. + i as f32).sin() * 2.).round() as i32;
            for side in [-1, 1] {
                c.line(x, y, x + side * 3, tip, SHADE);
            }
        }
    }
    if matches!(stage, 4 | 5) {
        let speed = if stage == 4 { 44. } else { 85. };
        for i in 0..c.w / 2 {
            let y = (hash(i) + (t * speed) as i32).rem_euclid(sea);
            let x = (hash(i + 5) - y / 3).rem_euclid(c.w);
            c.line(x, y, x - 1, y + 3, STONE);
        }
    }
    c.rect(0, sea, c.w, c.h - sea, SKY);
    for i in 0..c.w / 3 {
        let x = (hash(i) + (t * (i % 4 + 2) as f32) as i32).rem_euclid(c.w);
        let y = sea + hash(i + 5) % 10;
        c.line(
            x,
            y,
            x + hash(i + 16) % 8,
            y,
            if (moon - x).abs() < 10 { FOAM } else { STONE },
        );
    }
}

pub fn ledge(c: &mut Canvas, x: i32, y: i32, w: i32, sea: i32, moving: bool, t: f32) {
    if x + w < 0 || x > c.w {
        return;
    }
    let edge = if moving { BLUE } else { MINT };
    let depth = if moving {
        6
    } else if sea - y > 29 {
        11
    } else {
        sea - y + 3
    };
    c.rect(x, y, w, depth, SKY);
    for i in 0..w {
        let h = (depth - 2 - hash(i) % 4).min(10);
        c.line(x + i, y + 2, x + i, y + h, STONE);
        if i % 7 == 0 {
            c.line(x + i, y + 3, x + i, y + h, SKY);
        }
        if hash(i + 29) % 6 == 0 && !moving {
            let len = hash(i) % 9 + 3;
            c.line(x + i, y + 2, x + i, y + len, LEAF);
            c.dot(x + i + 1, y + len - 2, LEAF);
        }
    }
    c.rect(x, y, w, 2, edge);
    c.line(x, y + 2, x + w - 1, y + 2, LEAF);
    if moving {
        for j in [5, w - 6] {
            c.line(x + j - 3, y + 4, x + j, y + 7, BLUE);
            c.line(x + j + 3, y + 4, x + j, y + 7, BLUE);
        }
    } else {
        for i in (3..w - 3).step_by(7) {
            if hash(i) % 4 == 1 {
                let wind = (t * 2. + i as f32).sin().round() as i32;
                c.line(x + i, y, x + i + wind - 2, y - 3, LEAF);
                c.line(x + i, y, x + i + wind + 1, y - 5, LEAF);
                c.dot(x + i + wind + 2, y - 4, LEAF);
            }
        }
    }
}

// The last delivery replaces the city with open water.
pub fn sunrise(c: &mut Canvas, t: f32, dawn: f32) {
    let cx = c.w / 2;
    let horizon = c.h / 2 + 23;
    let sun_y = horizon + 9 - (dawn * 21.) as i32;
    for i in 0..24 {
        let a = std::f32::consts::TAU * i as f32 / 24. + t * 0.06;
        let (u, v) = a.sin_cos();
        let len = if i % 2 == 0 { 34. } else { 26. };
        c.line(
            cx + (u * 20.) as i32,
            sun_y + (v * 20.) as i32,
            cx + (u * len) as i32,
            sun_y + (v * len) as i32,
            SHADE,
        );
    }
    c.ring(cx, sun_y, 17, ORANGE);
    c.disk(cx, sun_y, 14, GOLD);
    for i in 1..16 {
        let x = (hash(i) + (t * 3.) as i32).rem_euclid(c.w + 28) - 28;
        let y = hash(i + 55) % (horizon - 4);
        c.line(x, y, x + 15, y, STONE);
        c.line(x + 3, y + 1, x + 26, y + 1, STONE);
    }
    for i in 0..3 {
        let x = ((t * 9.) as i32 + 12 * i).rem_euclid(c.w + 22) - 11;
        let y = horizon - 10 - (i * 7) % 11;
        let wing = ((t * 6. + i as f32).sin() * 3.) as i32;
        for side in [-1, 1] {
            c.line(x, y, x + 4 * side, y + wing, ICE);
        }
    }
    c.rect(0, horizon, c.w, c.h - horizon, SKY);
    c.rect(0, horizon, c.w, 1, FOAM);
    for i in 1..c.w {
        let x = (hash(i) + (t * (i % 9 + 2) as f32) as i32).rem_euclid(c.w);
        let y = horizon + 1 + hash(i + 5) % (c.h - horizon - 1);
        let ink = if (x - cx).abs() < hash(i) % 24 {
            GOLD
        } else if i % 2 == 0 {
            NEAR
        } else {
            SHADE
        };
        c.line(x, y, x + hash(i + 15) % 12, y, ink);
    }
}
