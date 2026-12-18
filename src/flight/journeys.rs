//! Routes after Salt Quay. Motion along the route uses normalized progress,
//! while small repeating details (waves, steam, swaying ropes) use seconds.
use super::{Route, ease};
use crate::{
    canvas::*,
    game::Pip,
    landmarks,
    scenery::hash,
    sprites::{moss, pip, star},
};
use std::f32::consts::{PI, TAU};

pub(super) fn draw(c: &mut Canvas, route: Route, t: f32, u: f32, rise: f32) {
    // Let the horizon come up through the stars as the bell fades.
    let y = c.h / 2 + ((1. - rise) * c.h as f32).round() as i32;
    let z = 2. * u - 1.;
    let x = c.w / 2 + ((c.w / 2 + 36) as f32 * (0.48 * z + 0.52 * z.powi(3))).round() as i32;
    match route {
        Route::Sail => sail(c, x, y, t),
        Route::Balloon => balloon(c, y, t, u),
        Route::Seed => seed(c, c.w - x, y, t, u),
        Route::Train => train(c, x, y, t),
        Route::CableCar => cable_car(c, x, y, t),
        Route::Dawn => dawn(c, y, t, u),
        Route::Plane => unreachable!(),
    }
}

fn passengers(c: &mut Canvas, x: i32, y: i32, t: f32, side: i32) {
    let mut rider = Pip::new((0., 0.));
    rider.facing = side as f32;
    pip(c, &rider, x, y, t);
    let bob = (3. * (t * 4.).sin()).round() as i32;
    moss(c, x + side * 15, y - 11 + bob, t, false);
}

fn sail(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let sea = y + 22;
    let moon = c.w / 4 - (t * 4.) as i32;
    c.ring(moon, y - 5, 13, STONE);
    c.disk(moon, y - 5, 10, ORANGE);
    landmarks::draw(c, 2, c.w * 4 / 5 - (t * 7.) as i32, y - 1, t);
    c.rect(0, sea, c.w, c.h - sea, SKY);
    for j in (0..c.h - sea).step_by(3) {
        for i in 0..c.w / 10 {
            let px = (hash(i + j * 13) - (t * (8 + j) as f32) as i32).rem_euclid(c.w + 10) - 10;
            let py = sea + j + ((px as f32 * 0.16 + t * 3.).sin() * 1.5) as i32;
            let ink = if (px - moon).abs() < 9 + j / 3 {
                GOLD
            } else if j % 2 == 0 {
                FOAM
            } else {
                STONE
            };
            c.line(px, py, px + hash(j + i) % 9, py, ink);
        }
    }
    let deck = sea - 5 + (2. * (t * 3.6).sin()) as i32;
    for i in 0..8 {
        c.rect(
            x - 27 + i,
            deck + i,
            55 - 2 * i,
            1,
            if i == 0 { GOLD } else { LEAF },
        );
    }
    for i in 0..5 {
        c.disk(x - 15 + i * 8, deck + 3, 1, SKY);
    }
    // A billowing sail and a pennant streaming aft.
    let mast = x - 9;
    c.line(mast, deck, mast, deck - 33, GOLD);
    for i in 0..26 {
        let chord = (i as f32 / 26. * PI).sin();
        let width = (i as f32 * 0.74 + chord * (5. + 2. * (t * 3.).sin())) as i32;
        c.line(
            mast - 2,
            deck - 29 + i,
            mast - 2 - width,
            deck - 29 + i,
            if i % 9 == 8 { BLUE } else { ICE },
        );
    }
    for i in 0..14 {
        c.rect(
            mast - i,
            deck - 33 + ((i as f32 * 0.6 - t * 5.).sin() * 1.6) as i32,
            1,
            4 - i / 4,
            PINK,
        );
    }
    passengers(c, x + 3, deck, t, 1);
    for i in 0..32 {
        let a = (t * 1.1 + i as f32 / 32.).fract();
        let px = x - 20 - (a * 54.) as i32;
        let py = deck + 7 - (a * (1. - a) * (hash(i) % 44) as f32) as i32;
        c.dot(px, py, if a < 0.45 { WHITE } else { BLUE });
    }
}

fn balloon(c: &mut Canvas, y: i32, t: f32, u: f32) {
    let x = c.w / 2 + ((u - 0.5) * c.w as f32 * 0.48 + 4. * (t * 2.).sin()) as i32;
    landmarks::draw(c, 3, c.w - (t * 22.) as i32, y - 3, t);
    for i in 0..3 {
        let px = c.w / 6 + i * c.w / 3;
        landmarks::draw(
            c,
            2,
            px,
            y + 13 + (u * 32.) as i32 + hash(i) % 11,
            t + i as f32,
        );
    }
    for i in 0..48 {
        let a = (t * 0.5 + hash(i) as f32 * 0.01).fract();
        let px = hash(i + 16) % c.w + (4. * (a * 7. + i as f32).sin()) as i32;
        c.dot(
            px,
            y + 47 - (a * 72.) as i32,
            if a < 0.35 { ORANGE } else { SHADE },
        );
    }
    let cy = y - 1 + ((1. - ease(u * 2.35)) * 48. + (t * 3.).sin() * 1.5).round() as i32;
    let basket = cy + 35;
    for s in [-1, 1] {
        c.line(x + s * 15, cy + 4, x + s * 8, basket, FOAM);
    }
    passengers(c, x, basket, t, 1);
    c.rect(x - 10, basket, 21, 7, ORANGE);
    c.rect(x - 11, basket, 23, 2, GOLD);
    for dx in (-8..10).step_by(4) {
        c.line(x + dx, basket + 2, x + dx + 2, basket + 6, SKY);
    }
    // Curved gores taper toward the burner.
    for dy in -16..=17 {
        let r = (21. * (1. - (dy as f32 / 18.).powi(2)).sqrt()) as i32;
        for dx in -r..=r {
            let stripe = (dx.abs() * 4) / (r + 1);
            let ink = [GOLD, ORANGE, PINK, ORANGE][stripe as usize];
            c.dot(x + dx, cy + dy, if dy == 4 || dy == 5 { ICE } else { ink });
        }
    }
    c.rect(x - 6, cy + 17, 13, 2, GOLD);
    star(c, x, cy - 4, 4, WHITE);
}

fn seed(c: &mut Canvas, x: i32, y: i32, t: f32, u: f32) {
    for i in 0..=c.w / 47 + 2 {
        let tree = (i * 47 + (t * 14.) as i32) % (c.w + 94) - 47;
        let top = y + 19 + hash(i + 19) % 13;
        c.rect(tree - 2, top, 5, 45, NEAR);
        landmarks::draw(c, 4, tree, top, t + i as f32);
    }
    for i in 0..34 {
        let a = (t * 0.29 + hash(i) as f32 * 0.01).fract();
        let px = c.w - (a * c.w as f32) as i32;
        let py = y - 17 + hash(i + 39) % 48 + ((a * 10. + i as f32).cos() * 6.) as i32;
        c.line(
            px,
            py,
            px + 3,
            py - 2,
            if i % 4 == 0 { MINT } else { SHADE },
        );
        c.dot(px + 1, py - 2, LEAF);
    }
    let feet = y + 20 + (u * 10. + (t * 3.2).sin() * 2.5) as i32;
    let stem = x + ((t * 3.).sin() * 6.) as i32;
    c.line(x, feet - 7, stem, feet - 24, GOLD);
    for i in -10..=10 {
        let angle = i as f32 * 0.134 + (t * 3.).sin() * 0.16;
        let dx = (22. * angle.sin()) as i32;
        let dy = (13. * angle.cos()) as i32;
        c.line(
            stem,
            feet - 24,
            stem + dx,
            feet - 24 - dy,
            if i % 2 == 0 { MINT } else { LEAF },
        );
        star(c, stem + dx, feet - 24 - dy, 1, ICE);
    }
    passengers(c, x, feet, t, -1);
}

fn train(c: &mut Canvas, x: i32, y: i32, t: f32) {
    let rail = y + 26;
    landmarks::draw(c, 5, c.w * 3 / 4 - (t * 14.) as i32, y - 3, t);
    for i in 0..c.w / 2 {
        let px = (hash(i) - (t * 30.) as i32).rem_euclid(c.w);
        let py = y - 25 + (hash(i + 52) + (t * 68.) as i32) % 55;
        c.line(px, py, px - 2, py + 4, STONE);
    }
    for i in 0..=c.w / 27 + 2 {
        let u = i * 27 - (t * 28.) as i32 % 27;
        c.rect(u, rail, 3, 40, SHADE);
        c.line(u, rail, u + 27, rail + 24, STONE);
        c.line(u, rail + 24, u + 27, rail, STONE);
    }
    c.rect(0, rail, c.w, 2, FOAM);
    for i in 0..14 {
        let a = (t * 0.74 + i as f32 / 14.).fract();
        let r = 1 + (a * 6.) as i32;
        c.disk(
            x + 21 - (a * a * 48.) as i32,
            rail - 23 - (a * 20.) as i32,
            r,
            if a < 0.5 { FOAM } else { STONE },
        );
    }
    // A mail wagon coupled to a small steam engine.
    c.rect(x - 35, rail - 15, 33, 10, BLUE);
    c.rect(x - 35, rail - 15, 33, 2, MINT);
    c.rect(x - 2, rail - 9, 34, 4, PINK);
    c.rect(x + 1, rail - 26, 13, 18, ORANGE);
    c.rect(x + 3, rail - 23, 9, 10, SKY);
    c.rect(x - 1, rail - 28, 17, 3, GOLD);
    c.rect(x + 14, rail - 17, 16, 10, LEAF);
    c.rect(x + 20, rail - 23, 5, 7, ORANGE);
    c.rect(x + 18, rail - 24, 9, 2, GOLD);
    star(c, x + 31, rail - 13, 3, WHITE);
    for dx in [-28, -9, 7, 23] {
        c.disk(x + dx, rail - 4, 4, SKY);
        c.ring(x + dx, rail - 4, 4, GOLD);
        let (sin, cos) = (t * 10.).sin_cos();
        c.line(
            x + dx,
            rail - 4,
            x + dx + (sin * 3.) as i32,
            rail - 4 + (cos * 3.) as i32,
            ICE,
        );
    }
    passengers(c, x - 21, rail - 15, t, 1);
}

fn cable_car(c: &mut Canvas, x: i32, y: i32, t: f32) {
    for i in 0..=c.w / 48 + 1 {
        let scroll = (t * 18.) as i32;
        let px = i * 48 - scroll % 48;
        let peak = y + hash(i + 80 + scroll / 48) % 24;
        for j in 0..c.h - peak {
            let r = j * 3 / 4;
            c.line(
                px - r,
                peak + j,
                px + r,
                peak + j,
                if j < 7 { FOAM } else { NEAR },
            );
        }
    }
    landmarks::draw(c, 6, c.w - 23 - (t * 6.) as i32, y - 1, t);
    for i in 0..60 {
        let u = (hash(i + 7) - (t * 8.) as i32).rem_euclid(c.w);
        let v = y - 24 + (hash(i) + (t * 13.) as i32) % 70;
        c.dot(u, v, ICE);
    }
    let w = c.w;
    let cable = |u: i32| y - 4 - (u - w / 2) * 30 / w;
    c.line(0, cable(0), w, cable(w), FOAM);
    let hook = cable(x);
    let cx = x + ((t * 3.).sin() * 3.) as i32;
    let floor = hook + 29;
    for s in [-1, 1] {
        c.disk(x + s * 4, cable(x + s * 4), 2, GOLD);
        c.line(x + s * 4, hook, cx + s * 14, hook + 8, ICE);
        c.rect(cx + s * 15 - 1, hook + 8, 2, 24, ORANGE);
    }
    c.rect(cx - 17, hook + 7, 35, 3, PINK);
    c.rect(cx - 14, hook + 10, 28, 20, SKY);
    c.rect(cx - 16, floor, 33, 7, PINK);
    c.rect(cx - 14, floor + 5, 29, 2, GOLD);
    passengers(c, cx - 5, floor, t, 1);
}

fn dawn(c: &mut Canvas, y: i32, t: f32, u: f32) {
    let x = c.w / 2;
    let sun = y + 26 - (ease(u) * 18.) as i32;
    for i in 0..24 {
        let a = i as f32 * TAU / 24. + t * 0.28;
        let (v, w) = a.sin_cos();
        let length = if i % 2 == 0 { 29. } else { 23. };
        c.line(
            x + (v * 18.) as i32,
            sun + (w * 18.) as i32,
            x + (v * length) as i32,
            sun + (w * length) as i32,
            SHADE,
        );
    }
    c.disk(x, sun, 16, ORANGE);
    c.ring(x, sun, 18, GOLD);
    for j in 0..7 {
        let angle = t * 0.6 + j as f32 * TAU / 7.;
        let r = 44. - ease(u) * 19.;
        star(
            c,
            x + (r * angle.cos()) as i32,
            sun + (r * angle.sin() * 0.66) as i32,
            2,
            ICE,
        );
    }
    // The seven stars close around the letter as its flap folds shut.
    let flap = (-11. * (u * PI).cos()).round() as i32;
    c.rect(x - 12, sun - 7, 25, 16, WHITE);
    for s in [-1, 1] {
        for i in 0..2 {
            c.line(x + s * 12, sun + 8 - i, x, sun - 2 - i, SKY);
            c.line(x + s * 12, sun - 7 + i, x, sun - 7 + flap + i, SKY);
        }
        if flap < 0 {
            c.line(x + s * 12, sun - 8, x, sun - 8 + flap, ICE);
        }
    }
    if u > 0.8 {
        c.disk(x, sun + 3, 5, SKY);
        c.disk(x, sun + 3, 3, PINK);
    }
}
