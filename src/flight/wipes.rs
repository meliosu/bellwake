//! Each shape assigns a time in [0,1] to each dot. The leading edge
//! covers the journey, then the trailing edge uncovers the destination.
use super::Route;
use crate::{canvas::*, scenery::hash};

pub(super) fn draw(c: &mut Canvas, route: Route, p: f32) {
    let edge = match route {
        Route::Sail => BLUE,
        Route::Balloon => ORANGE,
        Route::Seed => MINT,
        Route::Train => ICE,
        Route::CableCar => FOAM,
        Route::Dawn => GOLD,
        Route::Plane => unreachable!(),
    };
    let front = p * 1.1 - 0.05;
    let back = front - 1.1;
    let w = c.w as f32;
    let h = c.h as f32;
    // A Braille cell shares one ink. Clear both dot columns before painting
    // either one, otherwise the old scene can tint the new one.
    let mut paint = Vec::with_capacity(c.h as usize * 2);
    for x in 0..c.w {
        let u = x as f32 / w;
        let offset = match route {
            Route::Sail => 0.06 * (x as f32 * 0.09 + p * 4.).sin() + 0.03 * (x as f32 * 0.22).sin(),
            Route::Balloon => (hash(x / 6) % 16) as f32 * 0.01,
            Route::Seed => (u - 0.5).abs() * 1.7,
            _ => 0.,
        };
        for y in 0..c.h {
            let v = y as f32 / h;
            let distance = match route {
                Route::Sail => 0.1 + 0.8 * (1. - v) + offset,
                Route::Balloon => (1. - v) * 0.84 + offset,
                Route::Seed => 0.92 - offset + 0.07 * ((y as f32 * 0.15 + p * 3.).sin()),
                Route::Train => 0.95 * (1. - u) + 0.05 * v,
                Route::CableCar => (u - 0.5).abs() + (v - 0.5).abs(),
                Route::Dawn => (x as f32 - w / 2.).hypot(y as f32 - h / 2.) / (0.5 * w.hypot(h)),
                Route::Plane => unreachable!(),
            };
            let depth = (front - distance).min(distance - back);
            if depth < 0. {
                continue;
            }
            let stripe = match route {
                Route::Sail => (distance * 13.).fract() < 0.14,
                Route::Balloon => x % 6 == 0 || (y + hash(x / 6)) % 21 == 0,
                Route::Seed => (x + (y % 24 - 12).abs()) % 18 == 0,
                Route::Train => (x + (p * w) as i32) % 27 < 3 || y % 24 == 0,
                Route::CableCar => (x + y) % 23 == 0 || (x - y) % 23 == 0,
                Route::Dawn => (distance * 10.).fract() < 0.11,
                Route::Plane => unreachable!(),
            };
            let color = if depth < 0.012 {
                edge
            } else if depth < 0.035 || stripe {
                STONE
            } else if (x + y) % 3 == 0 {
                FAR
            } else {
                SKY
            };
            c.dot(x, y, SKY);
            if color != SKY {
                paint.push((x, y, color));
            }
        }
        if x % 2 == 1 {
            for (px, py, ink) in paint.drain(..) {
                c.dot(px, py, ink);
            }
        }
    }
}
