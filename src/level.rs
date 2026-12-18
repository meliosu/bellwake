//! Positions are in Braille dots. Y increases downward, and a ledge's Y is its top.
#[derive(Clone, Copy)]
pub struct Ledge {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub travel: f32,
}
impl Ledge {
    pub fn left(self, time: f32) -> f32 {
        self.x + self.travel * (time * 1.65 + self.x).sin()
    }
    pub fn contains(self, x: f32, time: f32) -> bool {
        (-2.0..=self.width + 2.).contains(&(x - self.left(time)))
    }
}

#[derive(Clone, Copy)]
pub enum Kind {
    Crab,
    Moth,
    Cannon,
    Frog,
    Owl,
    Puffer,
}

pub struct Spawn {
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub patrol: f32,
}

pub struct Level {
    pub title: &'static str,
    pub dialogue: &'static [(&'static str, &'static str)],
    pub ledges: Vec<Ledge>,
    pub notes: [(f32, f32); 3],
    pub stamp: (f32, f32),
    pub spikes: Vec<(f32, f32, f32)>,
    pub springs: Vec<(f32, f32)>,
    pub enemies: Vec<Spawn>,
    pub bell: f32,
}

fn rock(x: i32, y: i32, width: i32) -> Ledge {
    Ledge {
        x: x as f32,
        y: y as f32,
        width: width as f32,
        travel: 0.,
    }
}
fn ferry(x: i32, y: i32) -> Ledge {
    Ledge {
        travel: 13.,
        ..rock(x, y, 34)
    }
}
fn crab(x: i32, ground: i32, patrol: i32) -> Spawn {
    Spawn {
        kind: Kind::Crab,
        x: x as f32,
        y: ground as f32 - 4.,
        patrol: patrol as f32,
    }
}
fn moth(x: i32, y: i32, patrol: i32) -> Spawn {
    Spawn {
        kind: Kind::Moth,
        x: x as f32,
        y: y as f32,
        patrol: patrol as f32,
    }
}
fn cannon(x: i32, ground: i32) -> Spawn {
    Spawn {
        kind: Kind::Cannon,
        x: x as f32,
        y: ground as f32 - 6.,
        patrol: 0.,
    }
}

fn frog(x: i32, ground: i32, patrol: i32) -> Spawn {
    Spawn {
        kind: Kind::Frog,
        ..crab(x, ground, patrol)
    }
}
fn owl(x: i32, y: i32) -> Spawn {
    Spawn {
        kind: Kind::Owl,
        ..moth(x, y, 9)
    }
}
fn puffer(x: i32, y: i32) -> Spawn {
    Spawn {
        kind: Kind::Puffer,
        ..moth(x, y, 12)
    }
}

pub const TITLES: [&str; 7] = [
    "SALT QUAY",
    "KITE MILL",
    "EMBER REEF",
    "GUST PASS",
    "RAIN GARDEN",
    "STORM DOCKS",
    "SUN SPIRE",
];
pub const COUNT: usize = TITLES.len();
pub fn level(index: usize) -> Level {
    match index {
        0 => Level {
            title: TITLES[index],
            dialogue: &[
                (
                    "MOSS",
                    "Pip! Your first day on the post, and the sun's gone missing.",
                ),
                ("PIP", "There's a letter in my bag. Addressed to Dawn."),
                (
                    "MOSS",
                    "Wake the seven bells. Three gold notes will ring each one.",
                ),
                ("PIP", "Two jumps, one pair of ears. Here goes!"),
            ],
            ledges: vec![
                rock(-10, 76, 80),
                rock(84, 68, 46),
                rock(144, 76, 78),
                rock(181, 50, 24),
                rock(238, 62, 54),
                rock(306, 74, 67),
                rock(387, 63, 38),
                rock(441, 76, 76),
            ],
            notes: [(106., 68.), (263., 62.), (405., 63.)],
            stamp: (193., 41.),
            spikes: vec![(335., 74., 12.)],
            springs: vec![],
            enemies: vec![crab(181, 76, 24), moth(301, 52, 18), crab(463, 76, 13)],
            bell: 488.,
        },
        1 => Level {
            title: TITLES[index],
            dialogue: &[
                (
                    "MOSS",
                    "Seen any red stamps? I used to lick those for the night post.",
                ),
                ("PIP", "One per island? I'll keep an eye out."),
                (
                    "MOSS",
                    "Watch the blue ferries. The wind has them on a short leash.",
                ),
            ],
            ledges: vec![
                rock(-10, 76, 66),
                ferry(82, 68),
                rock(142, 58, 50),
                rock(207, 74, 62),
                rock(237, 46, 25),
                ferry(295, 62),
                rock(355, 70, 53),
                rock(427, 55, 42),
                ferry(496, 71),
                rock(555, 62, 86),
            ],
            notes: [(162., 58.), (374., 70.), (575., 62.)],
            stamp: (249., 37.),
            spikes: vec![(226., 74., 14.), (391., 70., 10.)],
            springs: vec![],
            enemies: vec![
                moth(116, 51, 17),
                crab(252, 74, 9),
                moth(315, 44, 21),
                crab(448, 55, 12),
                moth(531, 55, 21),
            ],
            bell: 612.,
        },
        2 => Level {
            title: TITLES[index],
            dialogue: &[
                ("PIP", "Why does Dawn get a letter every day?"),
                (
                    "MOSS",
                    "She writes to the sea each dusk. He sends a reply by moonlight.",
                ),
                (
                    "MOSS",
                    "Hop on green buds. Sing with X to clear fire and foes.",
                ),
            ],
            ledges: vec![
                rock(-10, 76, 78),
                rock(90, 40, 56),
                rock(161, 60, 54),
                rock(239, 76, 68),
                rock(267, 34, 32),
                rock(341, 65, 58),
                rock(421, 76, 64),
                rock(507, 41, 49),
                rock(581, 62, 86),
            ],
            notes: [(108., 40.), (360., 65.), (529., 41.)],
            stamp: (283., 25.),
            spikes: vec![(172., 60., 15.), (286., 76., 12.), (438., 76., 16.)],
            springs: vec![(54., 76.), (254., 76.), (473., 76.)],
            enemies: vec![
                cannon(137, 40),
                moth(214, 49, 22),
                crab(278, 76, 12),
                cannon(389, 65),
                moth(478, 41, 15),
                crab(607, 62, 19),
            ],
            bell: 638.,
        },
        3 => Level {
            title: TITLES[index],
            dialogue: &[
                ("MOSS", "The bridge blew away. Again."),
                ("PIP", "So did my hat. I'll catch it on the other side."),
                (
                    "MOSS",
                    "Double jump, then dash with C. Land to get your air dash back.",
                ),
                (
                    "MOSS",
                    "When an owl flashes, move! It dives at your last position.",
                ),
            ],
            ledges: vec![
                rock(-10, 74, 90),
                rock(159, 74, 71),
                rock(248, 60, 62),
                rock(275, 34, 32),
                ferry(340, 70),
                rock(401, 66, 79),
                rock(556, 66, 65),
                rock(644, 54, 46),
                rock(717, 72, 86),
            ],
            notes: [(179., 74.), (423., 66.), (663., 54.)],
            stamp: (291., 25.),
            spikes: vec![(201., 74., 14.), (588., 66., 18.)],
            springs: vec![],
            enemies: vec![
                owl(145, 32),
                crab(270, 60, 12),
                moth(354, 49, 26),
                owl(451, 30),
                owl(554, 36),
                crab(611, 66, 6),
                moth(716, 44, 21),
                crab(738, 72, 13),
            ],
            bell: 776.,
        },
        4 => Level {
            title: TITLES[index],
            dialogue: &[
                ("PIP", "Moss, the frogs are singing our postal codes."),
                ("MOSS", "They used to sort the mail. Mind the high notes."),
                (
                    "MOSS",
                    "Tap Z in the air to glide on your scarf. Tap again to drop.",
                ),
                ("PIP", "A spring, a long glide... and dry socks for once."),
            ],
            ledges: vec![
                rock(-10, 76, 80),
                rock(89, 42, 70),
                // A lower return ledge lets a courier who overshot the first
                // note glide back across the garden from the right.
                rock(164, 64, 23),
                rock(280, 70, 78),
                rock(383, 58, 66),
                rock(469, 74, 85),
                rock(504, 36, 35),
                rock(667, 70, 74),
                rock(768, 54, 47),
                rock(839, 72, 85),
            ],
            notes: [(115., 42.), (408., 58.), (695., 70.)],
            stamp: (522., 27.),
            spikes: vec![(312., 70., 17.), (716., 70., 13.)],
            springs: vec![(55., 76.), (496., 74.)],
            enemies: vec![
                frog(140, 42, 12),
                moth(236, 44, 24),
                frog(300, 70, 13),
                owl(385, 30),
                frog(435, 58, 10),
                frog(532, 74, 15),
                moth(604, 47, 19),
                frog(787, 54, 15),
                owl(865, 33),
            ],
            bell: 899.,
        },
        5 => Level {
            title: TITLES[index],
            dialogue: &[
                ("PIP", "That puffer just punched three holes in my mailbag!"),
                (
                    "MOSS",
                    "Press V for a shield. It blocks spikes, foes and fire.",
                ),
                ("PIP", "And rain?"),
                ("MOSS", "For a second. Then you're a sponge with ears."),
            ],
            ledges: vec![
                rock(-10, 74, 156),
                ferry(179, 62),
                rock(243, 68, 71),
                rock(334, 52, 61),
                rock(421, 74, 96),
                rock(465, 42, 36),
                ferry(545, 63),
                rock(606, 57, 65),
                rock(753, 69, 105),
            ],
            notes: [(126., 74.), (360., 52.), (636., 57.)],
            stamp: (483., 33.),
            spikes: vec![
                (54., 74., 52.),
                (269., 68., 27.),
                (435., 74., 50.),
                (765., 69., 36.),
            ],
            springs: vec![],
            enemies: vec![
                puffer(102, 45),
                owl(195, 31),
                frog(257, 68, 9),
                cannon(307, 68),
                puffer(397, 38),
                frog(501, 74, 10),
                owl(548, 27),
                puffer(648, 30),
                moth(720, 51, 21),
                puffer(803, 47),
            ],
            bell: 833.,
        },
        6 => Level {
            title: TITLES[index],
            dialogue: &[
                (
                    "PIP",
                    "The envelope is empty! Just a pinch of salt and a wet corner.",
                ),
                ("MOSS", "Hold it to your ear, little postie."),
                ("PIP", "I hear waves. Oh. He's sent her the whole ocean."),
            ],
            ledges: vec![
                rock(-10, 75, 66),
                rock(73, 62, 51),
                ferry(151, 71),
                rock(214, 58, 54),
                rock(291, 74, 53),
                rock(366, 39, 48),
                rock(435, 67, 67),
                ferry(531, 59),
                rock(599, 74, 64),
                rock(627, 37, 29),
                rock(689, 58, 48),
                rock(761, 72, 92),
            ],
            notes: [(233., 58.), (383., 39.), (709., 58.)],
            stamp: (641., 28.),
            spikes: vec![
                (95., 62., 14.),
                (452., 67., 17.),
                (613., 74., 13.),
                (775., 72., 13.),
            ],
            springs: vec![(331., 74.), (645., 74.)],
            enemies: vec![
                frog(90, 62, 10),
                moth(162, 49, 23),
                cannon(258, 58),
                moth(356, 48, 16),
                crab(400, 39, 8),
                cannon(493, 67),
                owl(561, 31),
                crab(626, 74, 17),
                puffer(745, 46),
                cannon(800, 72),
            ],
            bell: 826.,
        },
        _ => unreachable!(),
    }
}
