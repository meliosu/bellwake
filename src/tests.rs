use super::*;

// A replay driven exclusively by normal controls. Each tuple gives the
// takeoff point, the approximate landing target and the number of jumps or a special move.
// Zero jumps means walking onto a spring.
type Leap = (i32, i32, u8);
const DASH: u8 = 3;
const GLIDE: u8 = 4;
const GUARD: u8 = 5;
const ROUTES: [&[Leap]; level::COUNT] = [
    &[
        (58, 104, 1),
        (122, 150, 1),
        (158, 193, 2),
        (200, 262, 2),
        (284, 319, 1),
        (324, 360, 1),
        (366, 405, 1),
        (418, 462, 1),
    ],
    &[
        (50, 99, 2),
        (108, 162, 2),
        (180, 248, 2),
        (254, 312, 2),
        (315, 374, 2),
        (384, 446, 2),
        (458, 513, 2),
        (519, 575, 2),
    ],
    &[
        (48, 108, 0),
        (136, 195, 2),
        (206, 243, 1),
        (247, 283, 0),
        (294, 360, 1),
        (391, 427, 1),
        (429, 465, 1),
        (467, 529, 0),
        (547, 608, 2),
    ],
    &[
        (73, 179, DASH),
        (221, 265, 2),
        (265, 291, 2),
        (300, 357, 1),
        (363, 423, 2),
        (475, 573, DASH),
        (580, 615, 1),
        (616, 663, 2),
        (685, 734, 2),
    ],
    &[
        (48, 115, 0),
        (146, 295, GLIDE),
        (305, 344, 1),
        (350, 408, 2),
        (439, 486, 1),
        (489, 522, 0),
        (531, 695, GLIDE),
        (707, 734, 1),
        (735, 790, 2),
        (809, 867, 2),
    ],
    &[
        (46, 125, GUARD),
        (136, 196, 2),
        (200, 254, 2),
        (261, 306, 1),
        (307, 360, 2),
        (388, 429, 1),
        (430, 483, 2),
        (492, 562, 2),
        (568, 636, 2),
        (664, 758, DASH),
        (758, 824, 2),
    ],
    &[
        (47, 82, 1),
        (89, 118, 1),
        (119, 168, 2),
        (173, 233, 2),
        (260, 308, 1),
        (325, 383, 0),
        (401, 446, 1),
        (446, 482, 1),
        (494, 548, 2),
        (549, 605, 2),
        (606, 634, 1),
        (640, 645, 0),
        (650, 709, 1),
        (729, 796, 2),
    ],
];

fn travel(g: &mut Game, target: f32, land: bool, jumps: u8) {
    let jumps = if jumps == GUARD {
        g.action(Action::Shield);
        0
    } else {
        jumps
    };
    for tick in 0..480 {
        if (jumps >= 1 && tick == 0) || (matches!(jumps, 2 | DASH) && tick == 51) {
            g.action(Action::Jump);
        }
        if jumps == DASH && tick == 78 {
            g.action(Action::Dash);
        }
        if jumps == GLIDE && tick == 36 {
            g.action(Action::Glide);
        }
        g.action(Action::Sing);
        let dir = if g.pip.x < target - 2. { 1. } else { 0. };
        g.tick(dir, 160.);
        assert_eq!(
            g.falls,
            0,
            "fell on island {} moving toward {target}",
            g.index + 1
        );
        if g.mode == Mode::Ring {
            return;
        }
        if (!land && g.pip.x >= target - 2.)
            || (land && tick > 24 && g.pip.floor.is_some() && dir == 0.)
        {
            return;
        }
    }
    panic!(
        "timed out on {} heading for {target}, at {},{}",
        g.index + 1,
        g.pip.x,
        g.pip.y
    );
}

#[test]
fn deliver_every_letter() {
    let mut g = Game::new();
    g.action(Action::Confirm);
    for (index, route) in ROUTES.iter().enumerate() {
        assert_eq!(g.index, index);
        assert_eq!(g.mode, Mode::Talk);
        g.action(Action::Skip);
        for &(from, to, jumps) in *route {
            eprintln!(
                "{}: {from} -> {to} from {:.0},{:.0}",
                index + 1,
                g.pip.x,
                g.pip.y
            );
            travel(&mut g, from as f32, false, 0);
            travel(&mut g, to as f32, true, jumps);
        }
        let bell = g.level.bell;
        travel(&mut g, bell, false, 0);
        assert!(g.stamps[index], "missed stamp on island {}", index + 1);
        assert_eq!(g.notes, [true; 3]);
        assert_eq!(g.mode, Mode::Ring);
        for _ in 0..((game::TRANSITION + game::ARRIVAL) / DT).ceil() as usize + 2 {
            g.tick(0., 160.);
        }
    }
    assert_eq!(g.mode, Mode::Ending);
    g.action(Action::Skip);
    assert_eq!(g.mode, Mode::Won);
}

fn playing() -> Game {
    let mut g = Game::new();
    g.action(Action::Confirm);
    g.action(Action::Skip);
    g.tick(0., 160.);
    g
}

#[test]
fn notes_are_checkpoints_and_bells_need_all_three() {
    let mut g = playing();
    g.pip.x = g.level.bell;
    g.tick(0., 160.);
    assert_eq!(g.mode, Mode::Play);
    assert!(g.hint_left > 0.);
    let (x, y) = g.level.notes[0];
    g.pip.x = x;
    g.pip.y = y;
    g.tick(0., 160.);
    assert_eq!(g.notes, [true, false, false]);
    g.pip.x = 138.;
    g.pip.y = 92.;
    g.tick(0., 160.);
    assert_eq!((g.pip.x, g.pip.y), (x, y));
    assert_eq!(g.pip.hearts, 2);
    assert_eq!(g.falls, 1);
}

#[test]
fn coyote_time_and_air_jump_have_a_limit() {
    let mut g = playing();
    g.pip.x = 73.;
    g.tick(1., 160.);
    assert_eq!(g.pip.floor, None);
    for _ in 0..2 {
        g.action(Action::Jump);
        g.tick(1., 160.);
        assert!(g.pip.vy < -85.);
        for _ in 0..12 {
            g.tick(1., 160.);
        }
    }
    let vy = g.pip.vy;
    g.action(Action::Jump);
    g.tick(1., 160.);
    assert!(g.pip.vy > vy);
}

#[test]
fn song_intercepts_fire_and_obeys_cooldown() {
    let mut g = playing();
    g.shots.push(game::Shot {
        x: g.pip.x + 9.,
        y: g.pip.y - 6.,
        vx: -39.,
        vy: 0.,
    });
    g.action(Action::Sing);
    for _ in 0..60 {
        g.tick(0., 160.);
    }
    assert_eq!(g.pip.hearts, 3);
    assert!(g.shots.is_empty());
    assert!(g.radius().is_none());
    g.action(Action::Sing);
    assert!(g.radius().is_none());
    for _ in 0..60 {
        g.tick(0., 160.);
    }
    g.action(Action::Sing);
    assert!(g.radius().is_some());
}

#[test]
fn legacy_and_enhanced_keyboards_stop_on_the_ground() {
    for releases in [true, false] {
        let mut g = playing();
        let mut input = Input {
            releases,
            ..Input::default()
        };
        let mut key = KeyEvent::new(KeyCode::Right, KeyModifiers::NONE);
        input.key(key, &mut g);
        for _ in 0..30 {
            input.tick(&mut g, 160.);
        }
        if releases {
            assert_eq!(input.dir, 1.);
            key.kind = KeyEventKind::Release;
            input.key(key, &mut g);
        }
        assert_eq!(input.dir, 0.);
        assert!(g.pip.x > 24.);
        let time = g.time;
        g.action(Action::Pause);
        input.tick(&mut g, 160.);
        assert_eq!(g.time, time);
    }
}

#[test]
fn braille_mapping_and_frame_diffs() {
    let mut c = Canvas::new(1, 1);
    let mut s = String::new();
    for x in 0..2 {
        for y in 0..4 {
            c.clear();
            c.dot(x, y, canvas::GOLD);
            c.encode(0, &mut s);
            assert!(s.ends_with(['⠁', '⠂', '⠄', '⡀', '⠈', '⠐', '⠠', '⢀'][(4 * x + y) as usize]));
            c.encode(0, &mut s);
            assert!(s.is_empty());
        }
    }
}

#[test]
fn render_dialogue_and_both_endings_at_minimum_size() {
    let mut g = Game::new();
    let mut buf = String::new();
    let mut draw = |g: &Game| {
        // Check a complete frame. A dialogue diff may contain just regular letters.
        let mut c = Canvas::new(80, 24);
        render::draw(&mut c, g, 1.3);
        c.encode(g.palette(), &mut buf);
        assert!(buf.chars().any(|ch| ('⠁'..='⣿').contains(&ch)));
        assert!(
            buf.chars()
                .all(|ch| ch.is_ascii() || ('⠀'..='⣿').contains(&ch))
        );
    };
    for braille in [false, true] {
        g.braille = braille;
        draw(&g);
        for i in 0..level::COUNT {
            g.index = i;
            g.mode = Mode::Pause;
            g.action(Action::Restart);
            while g.mode == Mode::Talk {
                draw(&g);
                g.action(Action::Confirm);
            }
            draw(&g);
            g.action(Action::Pause);
            draw(&g);
            g.mode = Mode::Ring;
            for t in [0.23, 0.6, 1., 1.4, 2., 3.3, 4.7, 5.32] {
                g.elapsed = t;
                draw(&g);
            }
        }
        for complete in [false, true] {
            g.stamps.fill(complete);
            g.mode = Mode::Ending;
            assert_eq!(g.dialogue().len(), if complete { 4 } else { 3 });
            while g.mode == Mode::Ending {
                draw(&g);
                g.action(Action::Confirm);
            }
            draw(&g);
            g.action(Action::Confirm);
            assert_eq!(g.mode, Mode::Title);
        }
    }
}

#[test]
fn text_toggle_updates_the_same_frame_and_survives_a_restart() {
    let mut g = Game::new();
    let mut canvas = Canvas::new(80, 24);
    let mut frame = String::new();
    g.action(Action::Confirm);
    for braille in [false, true, false] {
        assert_eq!(g.braille, braille);
        render::draw(&mut canvas, &g, 0.);
        canvas.encode(g.palette(), &mut frame);
        assert_eq!(frame.contains("Enter  Continue"), !braille);
        assert_eq!(frame.contains("Pip! Your first day"), !braille);
        g.action(Action::ToggleText);
    }
    g.action(Action::Skip);
    g.action(Action::Pause);
    g.action(Action::Restart);
    assert!(g.braille);
}

#[test]
fn dash_and_glide_refresh_on_landing() {
    let mut g = playing();
    g.action(Action::Jump);
    for _ in 0..28 {
        g.tick(0., 160.);
    }
    g.action(Action::Glide);
    g.action(Action::Dash);
    let (x, y) = (g.pip.x, g.pip.y);
    for _ in 0..21 {
        g.tick(0., 160.);
    }
    assert!(g.pip.x > x + 28.);
    assert_eq!(g.pip.y, y);
    for _ in 0..78 {
        g.tick(0., 160.);
    }
    assert_eq!(g.pip.vy, 18.);
    assert!(!g.pip.can_dash());
    g.action(Action::Glide);
    for _ in 0..60 {
        g.tick(0., 160.);
    }
    assert!(!g.pip.gliding);
    assert!(g.pip.floor.is_some() && g.pip.can_dash());
}

#[test]
fn shield_stops_spikes_and_projectiles_until_it_expires() {
    let mut g = playing();
    g.level.spikes.push((20., 76., 12.));
    g.shots.push(game::Shot {
        x: 35.,
        y: 70.,
        vx: -20.,
        vy: 0.,
    });
    g.action(Action::Shield);
    for _ in 0..150 {
        g.tick(0., 160.);
    }
    assert!(g.shots.is_empty());
    assert_eq!(g.pip.hearts, 3);
    for _ in 0..30 {
        g.tick(0., 160.);
    }
    assert_eq!(g.pip.hearts, 2);
    g.action(Action::Shield);
    assert!(!g.pip.shielded());
}

#[test]
fn new_foes_jump_dive_and_fire_a_spread() {
    let mut g = Game::new();
    g.action(Action::Practice(4));
    g.action(Action::Skip);
    let mut apex = f32::MAX;
    let mut ground = f32::MIN;
    for _ in 0..180 {
        g.tick(0., 160.);
        apex = apex.min(g.enemies[0].y);
        ground = ground.max(g.enemies[0].y);
    }
    assert!(ground - apex > 20.);

    g.action(Action::Pause);
    g.action(Action::Menu);
    g.action(Action::Practice(3));
    g.action(Action::Skip);
    g.pip.x = 164.;
    g.tick(0., 160.);
    assert!(g.enemies[0].fire > 2.1);
    for _ in 0..114 {
        g.tick(1., 160.);
    }
    assert!((g.enemies[0].x - 164.).abs() < 1.);
    assert!(g.enemies[0].y > 65.);
    g.action(Action::Pause);
    g.action(Action::Menu);
    g.action(Action::Practice(5));
    g.action(Action::Skip);
    g.pip.x = 44.;
    for _ in 0..200 {
        g.tick(0., 160.);
    }
    assert_eq!(g.shots.len(), 3);
    assert!(g.shots[0].vy > g.shots[1].vy && g.shots[1].vy > g.shots[2].vy);
}

#[test]
fn practice_ends_after_one_bell_and_resets_for_campaign() {
    let mut g = Game::new();
    g.action(Action::Practice(5));
    assert_eq!(g.level.title, "STORM DOCKS");
    g.action(Action::Skip);
    g.notes.fill(true);
    g.pip.x = g.level.bell;
    g.pip.y = g.bell_y();
    for _ in 0..((game::TRANSITION + game::ARRIVAL) / DT).ceil() as usize + 2 {
        g.tick(0., 160.);
    }
    assert_eq!(g.mode, Mode::Won);
    assert!(g.practice);
    g.action(Action::Confirm);
    g.action(Action::Confirm);
    assert_eq!(g.index, 0);
    assert!(!g.practice);
}

#[test]
fn wipes_match_on_both_sides_of_each_crossing() {
    // At the handoff the outgoing flight and incoming scene should produce
    // identical terminal output, including the interpolated background.
    for (width, height) in [(80, 24), (103, 29), (160, 44)] {
        for index in 0..level::COUNT {
            let mut g = Game::new();
            g.index = index;
            g.mode = Mode::Ring;
            g.elapsed = game::TRANSITION;
            g.braille = index % 2 == 0;
            let mut c = Canvas::new(width, height);
            let mut frame = String::new();
            render::draw(&mut c, &g, 4.);
            c.encode(g.palette(), &mut frame);
            assert!(!frame.is_empty());
            g.tick(0., c.w as f32);
            assert_eq!(g.arrival, game::ARRIVAL);
            render::draw(&mut c, &g, 4.);
            c.encode(g.palette(), &mut frame);
            assert!(
                frame.is_empty(),
                "flash at bell {} on {width}x{height}",
                index + 1
            );
            g.arrival = game::ARRIVAL / 2.;
            render::draw(&mut c, &g, 4.35);
            c.encode(g.palette(), &mut frame);
            assert!(!frame.is_empty());
        }
    }
}

#[test]
fn skipping_a_flight_lands_once_and_keeps_the_first_line() {
    for (practice, index, mode) in [
        (false, 0, Mode::Talk),
        (false, level::COUNT - 1, Mode::Ending),
        (true, 2, Mode::Won),
    ] {
        for skip_at in [
            0.28,
            2.14,
            3.8,
            game::TRANSITION - 0.3,
            game::TRANSITION + game::ARRIVAL / 2.,
        ] {
            let mut g = Game::new();
            g.mode = Mode::Ring;
            g.index = index;
            g.practice = practice;
            g.stamps[index] = true;
            for _ in 0..(skip_at / DT) as usize {
                g.tick(1., 160.);
            }
            g.action(Action::Skip);
            assert_eq!(g.mode, mode);
            assert_eq!(g.index, if mode == Mode::Talk { index + 1 } else { index });
            assert_eq!(g.page, 0);
            assert_eq!(g.arrival, 0.);
            assert_eq!(g.play_time, 0.);
            assert!(g.stamps[index]);
        }
    }
}

#[test]
fn each_landmark_moves_and_stays_distinct() {
    let frame = |stage, t| {
        let mut c = Canvas::new(80, 24);
        landmarks::draw(&mut c, stage, 80, 30, t);
        let mut out = String::new();
        c.encode(0, &mut out);
        out
    };
    let mut seen = std::collections::HashSet::new();
    for stage in 0..level::COUNT {
        let start = frame(stage, 0.);
        assert_ne!(start, frame(stage, 1.1));
        assert!(seen.insert(start));
    }
}

#[test]
fn every_route_has_distinct_moving_art_and_a_distinct_wipe() {
    // Compare dot patterns only. Palette changes and destination lettering
    // must not be enough to distinguish journeys.
    let dots = |index: usize, time: f32, wipe: bool| {
        let mut c = Canvas::new(80, 24);
        if wipe {
            flight::cover(&mut c, index, time);
        } else {
            let mut g = Game::new();
            g.index = index;
            g.mode = Mode::Ring;
            g.elapsed = time;
            render::draw(&mut c, &g, 0.);
            c.rect(0, 0, c.w, 28, canvas::SKY);
        }
        let mut out = String::new();
        c.encode(0, &mut out);
        out.chars()
            .filter(|ch| ('⠀'..='⣿').contains(ch))
            .collect::<String>()
    };
    let mut scenes = std::collections::HashSet::new();
    let mut wipes = std::collections::HashSet::new();
    for index in 0..level::COUNT {
        let start = dots(index, 3.3, false);
        assert_ne!(start, dots(index, 4.1, false));
        assert!(scenes.insert(start));
        assert!(wipes.insert(dots(index, 0.5, true)));
    }
}

#[test]
fn crossing_pauses_the_run_clock_for_seven_seconds() {
    let mut g = playing();
    g.mode = Mode::Ring;
    g.elapsed = 0.;
    let start = g.play_time;
    for _ in 0..830 {
        g.tick(1., 160.);
    }
    assert_eq!(g.mode, Mode::Talk);
    assert!(g.arrival > 0.);
    for _ in 0..13 {
        g.tick(1., 160.);
    }
    assert_eq!(g.arrival, 0.);
    assert_eq!(g.play_time, start);
    assert_eq!(g.page, 0);
}
