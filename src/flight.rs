//! Each bell has its own journey. The bell, title, and handoff share one
//! clock, independent of frame rate and terminal dimensions.
mod journeys;
mod wipes;
use crate::{
    canvas::*,
    game::{ARRIVAL, Game, Pip, TRANSITION},
    level::{COUNT, TITLES},
    scenery,
    sprites::{moss, note, pip, star},
};
use std::f32::consts::TAU;

pub const LIFTOFF: f32 = 1.72;
const JOURNEY: f32 = TRANSITION - LIFTOFF - ARRIVAL;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Route {
    Plane,
    Sail,
    Balloon,
    Seed,
    Train,
    CableCar,
    Dawn,
}

const ROUTES: [Route; COUNT] = [
    Route::Plane,
    Route::Sail,
    Route::Balloon,
    Route::Seed,
    Route::Train,
    Route::CableCar,
    Route::Dawn,
];

pub fn cover(c: &mut Canvas, from: usize, progress: f32) {
    match ROUTES[from] {
        Route::Plane => cloud_cover(c, progress),
        route => wipes::draw(c, route, progress),
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn stars(c: &mut Canvas, t: f32, center: (i32, i32), radius: i32) {
    for i in 1..c.w {
        let x = (scenery::hash(i) - (t * (2 + i % 8) as f32) as i32).rem_euclid(c.w);
        let y = scenery::hash(i + 308) % c.h;
        let (u, v) = (x - center.0, y - center.1);
        if u * u + v * v >= radius * radius {
            continue;
        }
        let glow = (t * 4. + i as f32).sin();
        if glow > 0.8 && i % 5 == 0 {
            star(c, x, y, 1, FOAM);
        } else {
            c.dot(x, y, if glow > 0. { STONE } else { NEAR });
        }
    }
}

// The bell's last sound wave opens a circular window into the flight scene.
pub fn depart(c: &mut Canvas, g: &Game, x: i32, y: i32) {
    let t = g.elapsed / LIFTOFF;
    let extent = (c.w as f32).hypot(c.h as f32).ceil() as i32;
    let r = (extent as f32 * ease((t - 0.34) / 0.66)) as i32;
    if r > 0 {
        c.disk(x, y, r, SKY);
        stars(c, t, (x, y), r);
        c.ring(x, y, r, ICE);
        c.ring(x, y, r + 2, MINT);
    }
    for i in 0..3 {
        let age = t - i as f32 * 0.16;
        if age <= 0. {
            continue;
        }
        let wave = (age * 116.) as i32;
        if wave > r {
            c.ring(x, y, wave, [GOLD, FOAM, GOLD][i]);
        }
    }
    for i in 0..48 {
        let a = i as f32 * TAU / 48. + 0.45 * t;
        let d = t * (36. + (i * 13 % 65) as f32);
        let px = x + (a.cos() * d) as i32;
        let py = y + (a.sin() * d + 24. * t * t) as i32;
        if d < r as f32 {
            continue;
        }
        if i % 12 == 1 {
            note(c, px, py, GOLD);
        } else if i % 4 == 0 {
            star(c, px, py, 1, WHITE);
        } else {
            c.dot(px, py, ORANGE);
        }
    }
}

fn bank(x: i32, t: f32) -> i32 {
    let u = x as f32 + t;
    (4. * (u * 0.084).sin() - 5. * (u * 0.14).cos().abs() + 2. * (u * 0.038).cos()).round() as i32
}

// The same bank passes over the last flight frame and the first frame of
// the destination. At progress 1 it obscures the whole screen.
fn cloud_cover(c: &mut Canvas, progress: f32) {
    let height = c.h + 28;
    let top = c.h + 14 - (height as f32 * progress).round() as i32;
    let edges = |x| {
        (
            top + bank(x, progress * 22.),
            top + height + bank(x, progress * 22. + 68.),
        )
    };
    // Erase both columns of each Braille cell before applying the cloud
    // colors, or a single bright dot can tint the whole cell.
    for x in 0..c.w {
        let (y, bottom) = edges(x);
        c.rect(x, y, 1, bottom - y, SKY);
    }
    for x in 0..c.w {
        let (y, bottom) = edges(x);
        for v in y..bottom {
            if (v + x) % 3 != 0 {
                c.dot(x, v, FAR);
            }
        }
        for (edge, dir) in [(y, 1), (bottom - 1, -1)] {
            c.rect(x, edge.min(edge + dir * 6), 1, 7, NEAR);
            c.dot(x, edge, FOAM);
            c.dot(x, edge + dir * 2, SHADE);
        }
        for band in (17..height - 13).step_by(19) {
            let py = top + band + bank(x, progress * 35. + band as f32);
            c.rect(x, py, 1, 3, NEAR);
            if (x + band) % 4 == 0 {
                c.dot(x, py - 2, STONE);
            }
        }
    }
}

fn plane(c: &mut Canvas, t: f32, x: i32, y: i32, tilt: f32) {
    // Folded wings share a nose. The underside is visible as the plane banks.
    let height = |dx: i32| y + (tilt * dx as f32).round() as i32;
    for dx in -24..=29 {
        let span = 29 - dx;
        let edge = height(dx);
        let top = edge - span / 8;
        let bottom = edge + span / 6;
        c.rect(x + dx, top, 1, bottom - top + 1, SKY);
        if dx >= -15 {
            c.rect(x + dx, edge, 1, span / 4 + 1, BLUE);
            c.line(x + dx, edge + span / 6, x + dx, edge + span / 4, SHADE);
        }
        if dx <= -15 {
            c.line(x + dx, top, x + dx, top + (dx + 24) * 2 / 3, ICE);
        } else {
            c.rect(x + dx, top, 1, edge - top + 1, ICE);
        }
        if dx >= -19 {
            c.rect(x + dx, edge + 1, 1, span / 7 + 1, FOAM);
            c.dot(x + dx, edge, SKY);
        }
        c.dot(x + dx, top, WHITE);
    }
    let mut rider = Pip::new((0., 0.));
    rider.vy = -1.; // Ears swept back in the wind.
    pip(c, &rider, x - 3, height(-3) - 3, t);
    let mx = x + 16;
    let my = y - 15 + (3. * (t * 9.).sin()) as i32;
    moss(c, mx, my, t, false);
}

pub fn crossing(c: &mut Canvas, g: &Game) {
    let time = g.elapsed - LIFTOFF;
    // Keep moving for the first part of the wipe rather than waiting
    // offscreen for the handoff.
    let travel = (time / (JOURNEY + ARRIVAL / 3.)).clamp(0., 1.);
    let dest = g.destination();
    c.blend_to(dest, ease(time / JOURNEY));
    stars(c, 1. + time * 0.65, (0, 0), c.w + c.h);
    let rise = ease(time / 0.75);
    let route = ROUTES[g.index];
    if route == Route::Plane {
        paper_plane(c, dest, time, travel, rise);
    } else {
        journeys::draw(c, route, time, travel, rise);
    }
    if rise > 0.3 {
        caption(c, g, time);
    }
    if time > JOURNEY {
        cover(c, g.index, 1. - (TRANSITION - g.elapsed) / ARRIVAL);
    }
}

fn paper_plane(c: &mut Canvas, dest: usize, time: f32, u: f32, rise: f32) {
    // Stretch the whole arc, including the spark trail and the moving clouds.
    let t = 1.12 + time * 0.60;
    let cy = c.h / 2;
    let moon_x = c.w * 7 / 8 - (time * 3.) as i32;
    let moon_y = cy - 3 + ((1. - rise) * c.h as f32) as i32;
    c.ring(moon_x, moon_y, 19, NEAR);
    c.ring(moon_x, moon_y, 16, STONE);
    c.disk(moon_x, moon_y, 13, if dest == COUNT { GOLD } else { FOAM });
    if dest < COUNT {
        c.disk(moon_x + 6, moon_y - 4, 11, SKY);
    }
    for i in 0..14 {
        let x =
            (scenery::hash(i + 70) - (t * (13 + i * 3) as f32) as i32).rem_euclid(c.w + 36) - 36;
        let y = moon_y + scenery::hash(i) % 37 - 11;
        c.line(x, y, x + 12 + i, y, NEAR);
        c.line(x + 7, y - 2, x + 18, y - 2, STONE);
    }
    if dest < COUNT {
        let x = c.w / 4 - (time * 6.) as i32;
        crate::landmarks::draw(c, dest, x, moon_y + 1, t);
    }
    for layer in 0..3 {
        let horizon = c.h - ((cy - 21) as f32 * rise) as i32 + 10 * layer;
        let speed = 18. + layer as f32 * 23.;
        for x in 0..c.w {
            let top = horizon + bank(x, t * speed);
            c.rect(x, top, 1, c.h - top, SKY);
            let ink = [FAR, NEAR, STONE][layer as usize];
            c.dot(x, top, if layer == 0 { SHADE } else { FOAM });
            for j in top + 3..c.h {
                if j - top < 7 || (x + j + layer) % 3 == 0 {
                    c.dot(x, j, ink);
                }
            }
        }
    }
    let half = c.w as f32 / 2.;
    let position = |p: f32| {
        // Quick entrance, a slower glide at center, then a climb away.
        let z = 2. * p - 1.;
        let x = half + (half + 38.) * (0.32 * z + 0.68 * z * z * z);
        let y = cy as f32 + 7. + 6. * (TAU * p + 0.6).cos() - 13. * ease((p - 0.7) / 0.3);
        (x.round() as i32, y.round() as i32)
    };
    for i in 0..3 {
        let p = u - 0.14 - i as f32 * 0.105;
        let (mx, my) = position(p);
        if p > 0. {
            note(
                c,
                mx - 16,
                my + ((t * 7. + i as f32 * 1.8).sin() * 5.) as i32,
                GOLD,
            );
        }
    }
    for i in 0..46 {
        let age = (t * 1.65 + i as f32 / 46.).fract();
        let (x, y) = position(u - age * 0.29);
        let y = y + ((i as f32 * 2.7).sin() * 7. * age) as i32;
        if i % 7 == 0 {
            star(c, x - 17, y, 1, GOLD);
        } else {
            c.dot(x - 17, y, if age < 0.6 { MINT } else { SHADE });
        }
    }
    let (x, y) = position(u);
    plane(c, t, x, y, -0.09 - 0.11 * (u * TAU).sin());
}

fn caption(c: &mut Canvas, g: &Game, t: f32) {
    let cy = c.h / 2;
    let dest = g.destination();
    let top = (cy / 3 - 14).max(0);
    let title = if g.practice {
        g.level.title
    } else if dest == COUNT {
        "DAWN"
    } else {
        TITLES[dest]
    };
    let caption = if g.practice {
        "Practice complete".to_string()
    } else {
        format!("Bell {} of {COUNT}", g.index + 1)
    };
    let cx = c.w / 2;
    c.rect(cx - 60, top, 120, 25, SKY);
    c.center(top + 3, &caption, ICE);
    c.center(top + 11, title, GOLD);
    let half_title = title.len() as i32 * if c.braille { 3 } else { 1 };
    let spread = (ease((t - 0.24) / 0.72) * 15.) as i32;
    let baseline = if c.braille {
        top + 14
    } else {
        ((top + 11) & !3) + 1
    };
    for s in [-1, 1] {
        let inner = cx + s * (half_title + 6);
        c.line(inner, baseline, inner + s * spread, baseline, SHADE);
        star(c, inner + s * spread, baseline, 2, MINT);
    }
    for i in 0..COUNT {
        let x = cx + (i as i32 - COUNT as i32 / 2) * 14;
        let y = top + 22;
        let awake = if g.practice {
            i == g.index
        } else {
            i <= g.index
        };
        if i > 0 {
            c.line(x - 11, y, x - 3, y, STONE);
        }
        if awake {
            let glow = if i == g.index {
                3 + (t * 5.).sin().round() as i32
            } else {
                1
            };
            star(c, x, y, glow, GOLD);
        } else {
            c.ring(x, y, 2, SHADE);
        }
    }
}
