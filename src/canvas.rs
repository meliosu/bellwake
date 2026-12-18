use std::fmt::Write;

// Indices in this palette double as priority when two objects share a cell.
pub type Ink = u8;
pub const SKY: Ink = 0;
pub const FAR: Ink = 1;
pub const NEAR: Ink = 2;
pub const STONE: Ink = 3;
pub const SHADE: Ink = 4;
pub const FOAM: Ink = 5;
pub const LEAF: Ink = 6;
pub const BLUE: Ink = 7;
pub const MINT: Ink = 8;
pub const ORANGE: Ink = 9;
pub const GOLD: Ink = 10;
pub const PINK: Ink = 11;
pub const ICE: Ink = 12;
pub const WHITE: Ink = 13;

const PALETTES: [[u32; 14]; crate::level::COUNT + 1] = [
    [
        0x091328, 0x182b48, 0x224463, 0x315a74, 0x417e95, 0x74b9c9, 0x39ad9a, 0x4ed3fa, 0x78ffd3,
        0xff884e, 0xffda73, 0xff617c, 0xb7eaff, 0xfff9e6,
    ],
    [
        0x170e2f, 0x2a2049, 0x433665, 0x584d84, 0x886ca5, 0xc0a1df, 0x6ab5b9, 0x6adefc, 0x80ffc7,
        0xff9053, 0xffde87, 0xff6384, 0xd4eaff, 0xfff9ed,
    ],
    [
        0x230f23, 0x401c34, 0x632944, 0x7c3d53, 0xab5863, 0xdf978b, 0x74beb6, 0x62d8ef, 0x7dffb2,
        0xff9546, 0xffdf78, 0xff5874, 0xffdcc2, 0xfff9ef,
    ],
    [
        0x092338, 0x173b58, 0x235778, 0x386887, 0x5b8dad, 0x95c6dc, 0x44b7a3, 0x59d7fb, 0x83ffcc,
        0xff9756, 0xffde74, 0xff6880, 0xd3f6ff, 0xfffaeb,
    ],
    [
        0x0b2228, 0x17383b, 0x205252, 0x346766, 0x57928a, 0x88c1b6, 0x66bc87, 0x6fe3ff, 0xaaffad,
        0xff9446, 0xffe578, 0xff6897, 0xe6fff6, 0xfff9ec,
    ],
    [
        0x1d1029, 0x362243, 0x57325c, 0x704579, 0x996c98, 0xd7b0db, 0x62bfc1, 0x6edaff, 0x7affd0,
        0xff9348, 0xffdf77, 0xff6488, 0xe7eeff, 0xfffbef,
    ],
    [
        0x101332, 0x242955, 0x373f74, 0x455595, 0x806faa, 0xc4a1f2, 0x63b5ba, 0x62cfff, 0x86ffd7,
        0xff8842, 0xffd568, 0xff607b, 0xc8eeff, 0xffffef,
    ],
    [
        0x321f43, 0x573254, 0x8d4566, 0xa15371, 0xde7e7c, 0xffc692, 0x50c7ac, 0x55dafa, 0x8affcc,
        0xff9644, 0xffdb72, 0xff7985, 0xcdfaff, 0xfff9ea,
    ],
];

#[derive(Default, Clone, Copy, PartialEq)]
struct Cell {
    bits: u8,
    letter: u8,
    ink: Ink,
}

pub struct Canvas {
    pub braille: bool,
    pub w: i32,
    pub h: i32,
    cells: Vec<Cell>,
    previous: Vec<Cell>,
    previous_colors: Option<[u32; 14]>,
    blend: Option<(usize, u32)>,
}

impl Canvas {
    pub fn new(cols: u16, rows: u16) -> Self {
        let w = i32::from(cols) * 2;
        let h = i32::from(rows) * 4;
        Self {
            braille: false,
            w,
            h,
            cells: vec![Cell::default(); (w * h / 8) as usize],
            previous: vec![],
            previous_colors: None,
            blend: None,
        }
    }
    pub fn clear(&mut self) {
        self.cells.fill(Cell::default());
        self.blend = None;
    }
    pub fn dot(&mut self, x: i32, y: i32, ink: Ink) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return;
        }
        let cell = &mut self.cells[((y / 4) * (self.w / 2) + x / 2) as usize];
        let bit = 1 << [[0, 1, 2, 6], [3, 4, 5, 7]][x as usize % 2][y as usize % 4];
        cell.letter = 0;
        if ink == SKY {
            cell.bits &= !bit;
            if cell.bits == 0 {
                cell.ink = SKY;
            }
        } else {
            // A terminal cell has only one ink. Knock out scenery dots when
            // painting a sprite so its silhouette survives a busy background.
            if ink >= LEAF && cell.ink < LEAF {
                cell.bits = 0;
            }
            cell.bits |= bit;
            cell.ink = cell.ink.max(ink);
        }
    }
    pub fn line(&mut self, x: i32, y: i32, u: i32, v: i32, ink: Ink) {
        let n = (x - u).abs().max((y - v).abs()).max(1);
        for i in 0..=n {
            self.dot(x + ((u - x) * i) / n, y + ((v - y) * i) / n, ink);
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for j in y.max(0)..(y + h).min(self.h) {
            for i in x.max(0)..(x + w).min(self.w) {
                self.dot(i, j, ink);
            }
        }
    }
    pub fn disk(&mut self, x: i32, y: i32, r: i32, ink: Ink) {
        for dy in -r..=r {
            let dx = ((r * r - dy * dy) as f32).sqrt() as i32;
            self.rect(x - dx, y + dy, dx * 2 + 1, 1, ink);
        }
    }
    pub fn ring(&mut self, x: i32, y: i32, r: i32, ink: Ink) {
        for a in 0..=(r * 3 / 4) {
            let b = ((r * r - a * a) as f32).sqrt().round() as i32;
            for dx in [-1, 1] {
                for dy in [-1, 1] {
                    self.dot(x + dx * a, y + dy * b, ink);
                    self.dot(x + dx * b, y + dy * a, ink);
                }
            }
        }
    }
    pub fn text(&mut self, x: i32, y: i32, s: &str, ink: Ink, scale: i32) {
        for (i, c) in s.bytes().enumerate() {
            for (j, col) in glyph(c).iter().enumerate() {
                for k in 0..7 {
                    if col & (1 << k) != 0 {
                        self.rect(
                            x + (i as i32 * 6 + j as i32) * scale,
                            y + k * scale,
                            scale,
                            scale,
                            ink,
                        );
                    }
                }
            }
        }
    }
    // Labels are laid out in dot coordinates, in the same frame buffer as
    // the art. Native text occupies one cell per printable ASCII character.
    pub fn label(&mut self, x: i32, y: i32, s: &str, ink: Ink) {
        if self.braille {
            self.text(x, y, s, ink, 1);
            return;
        }
        debug_assert!(s.bytes().all(|b| (32..127).contains(&b)));
        if !(0..self.h).contains(&y) {
            return;
        }
        let cols = self.w / 2;
        for (i, letter) in s.bytes().enumerate() {
            let col = x / 2 + i as i32;
            if (0..cols).contains(&col) {
                self.cells[(y / 4 * cols + col) as usize] = Cell {
                    letter,
                    ink,
                    bits: 0,
                };
            }
        }
    }
    pub fn center(&mut self, y: i32, s: &str, ink: Ink) {
        let half = s.len() as i32 * if self.braille { 3 } else { 1 };
        self.label((self.w / 2 - half) & !1, y, s, ink);
    }
    // Limit full-screen color changes on slow terminals during a crossing.
    pub fn blend_to(&mut self, destination: usize, fraction: f32) {
        self.blend = Some((destination, (fraction.clamp(0., 1.) * 24.).round() as u32));
    }
    // Send only dirty runs. Explicit cursor positioning avoids line wrap in the last column.
    pub fn encode(&mut self, palette: usize, out: &mut String) {
        out.clear();
        let mut colors = PALETTES[palette];
        if let Some((destination, step)) = self.blend {
            for (color, to) in colors.iter_mut().zip(PALETTES[destination]) {
                let channel = |shift: u32| {
                    let a = (*color >> shift) & 255;
                    let b = (to >> shift) & 255;
                    ((a * (24 - step) + b * step + 12) / 24) << shift
                };
                *color = channel(16) | channel(8) | channel(0);
            }
        }
        let redraw = self.previous_colors.replace(colors) != Some(colors);
        if redraw {
            let bg = colors[0];
            write!(
                out,
                "\x1b[48;2;{};{};{}m",
                bg >> 16,
                bg >> 8 & 255,
                bg & 255
            )
            .unwrap();
        }
        let cols = self.w as usize / 2;
        let mut pen = None;
        let mut cursor = None;
        for (i, &cell) in self.cells.iter().enumerate() {
            if !redraw && self.previous[i] == cell {
                continue;
            }
            if cursor != Some(i) || i.is_multiple_of(cols) {
                write!(out, "\x1b[{};{}H", i / cols + 1, i % cols + 1).unwrap();
            }
            if (cell.bits != 0 || cell.letter != 0) && pen != Some(cell.ink) {
                let rgb = colors[cell.ink as usize];
                write!(
                    out,
                    "\x1b[38;2;{};{};{}m",
                    rgb >> 16,
                    rgb >> 8 & 255,
                    rgb & 255
                )
                .unwrap();
                pen = Some(cell.ink);
            }
            out.push(if cell.letter != 0 {
                char::from(cell.letter)
            } else {
                char::from_u32(0x2800 + u32::from(cell.bits)).unwrap()
            });
            cursor = Some(i + 1);
        }
        self.previous.clone_from(&self.cells);
    }
}

// Five columns, low bit at the top. Used by the logo and the optional all-Braille interface.
fn glyph(c: u8) -> [u8; 5] {
    match c.to_ascii_uppercase() {
        b'A' => [126, 9, 9, 9, 126],
        b'B' => [127, 73, 73, 73, 54],
        b'C' => [62, 65, 65, 65, 34],
        b'D' => [127, 65, 65, 34, 28],
        b'E' => [127, 73, 73, 73, 65],
        b'F' => [127, 9, 9, 9, 1],
        b'G' => [62, 65, 73, 73, 122],
        b'H' => [127, 8, 8, 8, 127],
        b'I' => [65, 65, 127, 65, 65],
        b'J' => [32, 64, 65, 63, 1],
        b'K' => [127, 8, 20, 34, 65],
        b'L' => [127, 64, 64, 64, 64],
        b'M' => [127, 2, 12, 2, 127],
        b'N' => [127, 4, 8, 16, 127],
        b'O' => [62, 65, 65, 65, 62],
        b'P' => [127, 9, 9, 9, 6],
        b'Q' => [62, 65, 81, 33, 94],
        b'R' => [127, 9, 25, 41, 70],
        b'S' => [38, 73, 73, 73, 50],
        b'T' => [1, 1, 127, 1, 1],
        b'U' => [63, 64, 64, 64, 63],
        b'V' => [31, 32, 64, 32, 31],
        b'W' => [127, 32, 24, 32, 127],
        b'X' => [99, 20, 8, 20, 99],
        b'Y' => [3, 4, 120, 4, 3],
        b'Z' => [97, 81, 73, 69, 67],
        b'0' => [62, 81, 73, 69, 62],
        b'1' => [0, 66, 127, 64, 0],
        b'2' => [98, 81, 73, 73, 70],
        b'3' => [34, 65, 73, 73, 54],
        b'4' => [24, 20, 18, 127, 16],
        b'5' => [39, 69, 69, 69, 57],
        b'6' => [62, 73, 73, 73, 50],
        b'7' => [1, 113, 9, 5, 3],
        b'8' => [54, 73, 73, 73, 54],
        b'9' => [38, 73, 73, 73, 62],
        b'/' => [96, 16, 8, 4, 3],
        b'-' => [8, 8, 8, 8, 8],
        b'.' => [0, 96, 96, 0, 0],
        b',' => [0, 64, 48, 0, 0],
        b'!' => [0, 0, 95, 0, 0],
        b'?' => [2, 1, 81, 9, 6],
        b'\'' => [0, 0, 3, 0, 0],
        b':' => [0, 0, 54, 0, 0],
        b'<' => [8, 20, 34, 65, 0],
        b'>' => [0, 65, 34, 20, 8],
        b' ' => [0; 5],
        _ => panic!("missing glyph {}", c as char),
    }
}
