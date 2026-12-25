//! Pixel layers for Pip. Zero alpha is part of the hit mask, including the corners.
pub const SIDE: usize = 48;
pub type Frame = [[u32; SIDE]; SIDE];
const INK: u32 = 0xff321e32;
const DARK: u32 = 0xff603347;
const RUST: u32 = 0xffb54335;
const COAT: u32 = 0xffef6837;
const LIGHT: u32 = 0xffffa454;
const MILK: u32 = 0xfffff3d7;
const CREAM: u32 = 0xffffcc97;
const ROSE: u32 = 0xffff8b85;
const PINE: u32 = 0xff176661;
const TEAL: u32 = 0xff22b89d;
const MINT: u32 = 0xff92f6bb;

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Pose {
    #[default]
    Idle,
    Blink,
    Picked,
    Happy,
    Eat(u8, bool), // frame, treat
    Ball,
    Clock(u16, bool),
    Climb(u8),
    Nap(u8),
    Rub(u8),
    Trot(u8, bool),
    Bounce(u8),
    Wag(u8),
    Hungry(u8),
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Species {
    #[default]
    RedPanda,
    Dragon,
    Dog,
    Panda,
    Cat,
    Rabbit,
}
impl Species {
    pub const ALL: [Self; 6] = [
        Self::RedPanda,
        Self::Dragon,
        Self::Dog,
        Self::Panda,
        Self::Cat,
        Self::Rabbit,
    ];
    pub fn label(self) -> &'static str {
        ["Red panda", "Dragon", "Dog", "Panda", "Cat", "Rabbit"][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Pip", "Ember", "Biscuit", "Bao", "Miso", "Clover"][self as usize]
    }
    fn palette(self) -> [u32; 8] {
        match self {
            Self::RedPanda => [COAT, LIGHT, RUST, DARK, CREAM, TEAL, MINT, PINE],
            Self::Dragon => [
                0xff41c89b, 0xffa2f8bf, 0xff159480, 0xff16555d, 0xffffdd89, 0xffed583f, 0xffffba76,
                0xffb53937,
            ],
            Self::Dog => [
                0xffffb64d, 0xffffd587, 0xffc17534, 0xff8b472b, 0xffffdeac, 0xff3287e8, 0xff9edfff,
                0xff234883,
            ],
            Self::Panda => [
                0xfffffaf2, 0xffffffff, 0xffc9bfd2, 0xff49415b, 0xffe7dce3, 0xff60af52, 0xffccf793,
                0xff397340,
            ],
            Self::Cat => [
                0xffa79ae6, 0xffd2c5ff, 0xff7261ae, 0xff534977, 0xfff5dacb, 0xfffa5581, 0xffffabc0,
                0xffb13967,
            ],
            Self::Rabbit => [
                0xffffe4e9, 0xfffff8fa, 0xffec9eb7, 0xffab5f83, 0xffffc6c4, 0xffef8343, 0xffffd690,
                0xffca4835,
            ],
        }
    }
}

struct Canvas(Frame);
impl Canvas {
    fn block(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for row in y..y + h {
            self.0[row as usize][x as usize..(x + w) as usize].fill(color)
        }
    }
    fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: u32) {
        for b in -ry..=ry {
            let mut a = rx;
            while a * a * ry * ry + b * b * rx * rx > rx * rx * ry * ry + rx * ry * ry / 2 {
                a -= 1
            }
            self.block(x - a, y + b, 2 * a + 1, 1, color);
        }
    }
    fn dot(&mut self, x: i32, y: i32, r: i32, c: u32) {
        self.oval(x, y, r, r, c)
    }
    fn ears(&mut self, y: i32, kind: Species) {
        use Species::*;
        for s in [-1, 1] {
            let x = 19 + s * 11;
            match kind {
                RedPanda => {
                    self.dot(x, y - 10, 6, INK);
                    self.dot(x, y - 10, 5, MILK);
                    self.dot(x, y - 10, 4, CREAM);
                    self.dot(x, y - 9, 3, DARK)
                }
                Panda => {
                    self.dot(x, y - 10, 6, INK);
                    self.dot(x, y - 10, 5, DARK);
                    self.dot(x, y - 10, 3, INK)
                }
                Dog => {
                    self.oval(x + s * 2, y - 2, 6, 9, INK);
                    self.oval(x + s * 2, y - 2, 5, 8, DARK)
                }
                Rabbit => {
                    let x = x - 4 * s;
                    self.oval(x, y - 13, 5, 7, INK);
                    self.oval(x, y - 13, 4, 6, COAT);
                    self.oval(x, y - 13, 2, 5, RUST)
                }
                Cat => {
                    for i in 0..11 {
                        let a = 1 + i / 2;
                        let cx = x + s * (2 - i / 3);
                        self.block(cx - a, y - 17 + i, 2 * a + 1, 1, INK);
                        if i > 0 {
                            self.block(
                                cx - a + 1,
                                y - 17 + i,
                                2 * a - 1,
                                1,
                                if i > 3 { ROSE } else { COAT },
                            )
                        }
                    }
                }
                Dragon => {
                    for i in 0..11 {
                        let a = 1 + i / 4;
                        let cx = x + s * (2 - i / 2);
                        self.block(cx - a, y - 18 + i, 2 * a + 1, 1, INK);
                        if i > 0 {
                            self.block(
                                cx - a + 1,
                                y - 18 + i,
                                2 * a - 1,
                                1,
                                if i % 4 == 0 { 0xffe88d31 } else { 0xffffda63 },
                            )
                        }
                    }
                    self.oval(x + s * 3, y - 6, 5, 4, INK);
                    self.oval(x + s * 3, y - 6, 4, 3, COAT);
                    self.oval(x + s * 3, y - 6, 2, 2, RUST);
                }
            }
        }
    }
    fn crest(&mut self, y: i32, kind: Species) {
        use Species::*;
        match kind {
            Dog => {
                self.oval(19, y - 4, 3, 6, MILK);
                for s in [-1, 1] {
                    let x = 19 + s * 15;
                    self.oval(x, y - 1, 4, 7, INK);
                    self.oval(x, y - 1, 3, 6, DARK);
                    self.oval(x, y - 3, 2, 3, RUST);
                }
            }
            Dragon => {
                for (a, b) in [(0, -8), (-3, -6), (3, -6)] {
                    self.dot(19 + a, y + b, 1, 0xffffd660)
                }
                for i in 0..5 {
                    self.block(17 + i / 2, y - 16 + i, 5 - 2 * (i / 2), 1, INK)
                }
                self.dot(19, y - 13, 3, INK);
                self.dot(19, y - 13, 2, LIGHT);
            }
            Cat => {
                for (a, b) in [(-4, 3), (0, 5), (4, 3)] {
                    self.block(18 + a, y - 10, 2, b, RUST)
                }
            }
            Rabbit => {
                self.oval(19, y - 10, 4, 3, INK);
                self.oval(19, y - 10, 3, 2, COAT);
            }
            _ => {}
        }
    }
    fn other_tail(&mut self, species: Species, lift: i32) {
        use Species::*;
        match species {
            Panda | Rabbit => {
                let x = 32 + lift / 3;
                self.dot(x, 39, 5, INK);
                self.dot(x, 39, 4, if species == Rabbit { MILK } else { DARK });
                self.dot(
                    x - 1,
                    37,
                    1,
                    if species == Rabbit { CREAM } else { 0xff746d82 },
                );
            }
            Dragon => {
                // Scalloped wing and a pointed, flame-tipped tail.
                for i in 0..14 {
                    let x = 29 + i;
                    let y = 26 - i / 2 - lift / 2;
                    let h = 14 - i / 3 - (i % 6 - 3i32).abs();
                    self.block(x, y, 1, h, INK);
                    if i != 0 && i != 13 {
                        self.block(x, y + 2, 1, h - 3, if i % 6 == 0 { DARK } else { RUST })
                    }
                }
                for (x, y, r) in [
                    (28, 40, 5),
                    (33, 41, 4),
                    (37, 40, 4),
                    (40, 37, 3),
                    (41, 33 - lift / 2, 3),
                ] {
                    self.dot(x, y, r, INK)
                }
                for (x, y, r) in [
                    (28, 40, 4),
                    (33, 41, 3),
                    (37, 40, 3),
                    (40, 37, 2),
                    (41, 33 - lift / 2, 2),
                ] {
                    self.dot(x, y, r, COAT)
                }
                let y = 30 - lift / 2;
                self.dot(42, y, 4, INK);
                self.dot(42, y, 3, 0xffff6634);
                self.block(42, y - 6, 2, 5, 0xfffd6132);
                self.dot(42, y + 1, 2, 0xffffd74c);
            }
            Dog | Cat => {
                let x = if species == Dog { 39 + lift / 2 } else { 40 };
                let points = [
                    (28, 39),
                    (32, 40),
                    (36, 39),
                    (39, 36),
                    (40, 33),
                    (x, 30 - lift / 2),
                    (x - 1, 27 - lift / 2),
                    (x - 3, 25 - lift / 2),
                ];
                for (x, y) in points {
                    self.dot(x, y, 4, INK)
                }
                for (i, (x, y)) in points.into_iter().enumerate() {
                    self.dot(
                        x,
                        y,
                        3,
                        if i >= 6 {
                            MILK
                        } else if i % 3 == 0 && species == Cat {
                            RUST
                        } else {
                            COAT
                        },
                    )
                }
            }
            RedPanda => {}
        }
    }
    fn face(&mut self, pose: Pose, dy: i32, kind: Species) {
        let y = 22 + dy;
        self.ears(y, kind);
        self.oval(19, y, 16, 12, INK);
        self.oval(19, y, 15, 11, RUST);
        self.oval(19, y - 1, 14, 10, LIGHT);
        self.oval(19, y, 14, 10, COAT);
        self.block(4, y, 30, 4, COAT);
        self.crest(y, kind);
        for side in [-1, 1] {
            let x = 19 + side * 7;
            match kind {
                Species::RedPanda => {
                    self.oval(x + side * 3, y + 4, 4, 4, CREAM);
                    self.oval(x + side * 3, y + 3, 4, 4, MILK);
                    self.oval(x + side, y + 1, 4, 4, RUST);
                    self.oval(x + side, y + 2, 3, 3, DARK);
                    self.oval(x - side, y - 4, 2, 1, MILK);
                }
                Species::Panda => {
                    self.oval(x + side, y + 1, 5, 5, DARK);
                    self.oval(x, y, 3, 4, INK);
                }
                Species::Dog if side == -1 => {
                    self.oval(x, y, 5, 5, RUST);
                    self.oval(x, y - 4, 2, 1, MILK);
                }
                Species::Cat => {
                    for j in [3, 6] {
                        self.block(x + side * 7 - 2, y + j, 5, 1, INK);
                    }
                }
                Species::Dragon => {
                    self.oval(x + side * 4, y - 2, 2, 1, LIGHT);
                    self.dot(x + side * 5, y + 1, 1, RUST);
                }
                _ => {}
            }
            self.block(x + side * 4 - 1, y + 4, 3, 2, ROSE);
            match pose {
                Pose::Nap(_) | Pose::Blink => self.block(x - 2, y + 2, 5, 1, INK),
                Pose::Rub(_) | Pose::Eat(_, _) | Pose::Happy => {
                    self.block(x - 2, y + 1, 5, 2, INK);
                    self.block(x - 1, y, 3, 1, INK);
                    self.block(x - 1, y + 2, 3, 1, DARK);
                }
                _ => {
                    self.oval(x, y + 1, 2, 3, INK);
                    self.block(x - 1, y - 1, 2, 2, 0xffffffff);
                    self.block(x + 1, y + 2, 1, 1, CREAM);
                }
            }
        }
        self.oval(19, y + 6, 7, 4, CREAM);
        self.oval(19, y + 5, 6, 4, MILK);
        self.block(17, y + 3, 5, 2, INK);
        self.block(18, y + 5, 3, 1, INK);
        self.block(18, y + 3, 2, 1, DARK);
        if matches!(
            pose,
            Pose::Happy | Pose::Picked | Pose::Eat(1 | 3 | 5 | 7, _) | Pose::Rub(_)
        ) {
            self.oval(19, y + 7, 2, 1, INK);
            self.block(18, y + 8, 3, 1, ROSE);
        } else {
            self.block(19, y + 6, 1, 1, INK);
            self.block(17, y + 7, 2, 1, INK);
            self.block(20, y + 7, 2, 1, INK);
        }
        if kind == Species::Dragon {
            self.oval(19, y + 4, 6, 3, CREAM);
            for x in [16, 22] {
                self.block(x, y + 3, 1, 2, DARK)
            }
        }
        if kind == Species::Dog && !matches!(pose, Pose::Eat(..) | Pose::Nap(_)) {
            self.oval(19, y + 8, 2, 2, INK);
            self.oval(19, y + 8, 1, 1, ROSE)
        }
        if matches!(kind, Species::Cat | Species::Rabbit) {
            self.block(18, y + 3, 3, 2, ROSE);
        }
        if !matches!(kind, Species::RedPanda | Species::Panda) {
            return;
        }
        // A two-leaf sprout.
        self.block(18, y - 15, 3, 5, INK);
        self.oval(16, y - 15, 4, 2, INK);
        self.oval(16, y - 15, 3, 1, TEAL);
        self.oval(22, y - 16, 4, 3, INK);
        self.oval(22, y - 16, 3, 2, TEAL);
        self.block(22, y - 17, 3, 1, MINT);
        self.block(19, y - 14, 1, 3, PINE);
    }
    fn tail(&mut self, pose: Pose, kind: Species) {
        let lift = match pose {
            Pose::Picked => 3,
            Pose::Wag(i) | Pose::Trot(i, _) | Pose::Rub(i) => [0, 2, 4, 2, 0, -2][i as usize % 6],
            _ => 0,
        };
        if kind != Species::RedPanda {
            self.other_tail(kind, lift);
            return;
        }
        for (x, y) in [(28, 39), (33, 39), (37, 36), (40, 32), (40, 28), (40, 25)] {
            self.dot(x, y - lift, 6, INK)
        }
        for (x, y, c) in [
            (40, 25, MILK),
            (40, 28, CREAM),
            (40, 31, RUST),
            (39, 34, LIGHT),
            (37, 37, RUST),
            (33, 39, LIGHT),
            (28, 39, RUST),
        ] {
            self.dot(x, y - lift, 5, c)
        }
    }
    fn body(&mut self, pose: Pose, dy: i32, kind: Species) {
        self.oval(19, 36 + dy, 11, 8, INK);
        self.oval(19, 36 + dy, 10, 7, RUST);
        self.oval(19, 36 + dy, 9, 6, COAT);
        self.oval(19, 37 + dy, 6, 5, CREAM);
        for s in [-1, 1] {
            let stride = match pose {
                Pose::Trot(i, _) => match kind {
                    Species::Rabbit => [0, 1, 2, 2, 1, 0, -1, -1][i as usize % 8],
                    Species::Dog => [2, 1, -1, -2, -1, 1][i as usize % 6],
                    Species::Panda => [0, 0, 1, 1, 0, 0, -1, -1][i as usize % 8],
                    Species::Dragon if flying(i) => -2,
                    Species::Cat => [-1, 0, 1, 2, 1, 0, -1, -2][i as usize % 8],
                    _ => 0,
                },
                _ => 0,
            };
            let x = 19 + s * (7 + stride);
            let dy = dy
                + match pose {
                    Pose::Trot(i, _) if kind == Species::Rabbit => {
                        [0, -1, -2, -2, -1, 0, 0, 0][i as usize % 8]
                    }
                    Pose::Trot(i, _) if kind == Species::Dragon && flying(i) => -2,
                    Pose::Trot(i, _) => {
                        if (i % 4 < 2) == (s == 1) {
                            -2
                        } else {
                            0
                        }
                    }
                    _ => 0,
                };
            self.oval(x, 42 + dy, 4, 3, INK);
            self.oval(x, 42 + dy, 3, 2, DARK);
            self.block(x - 1, 41 + dy, 2, 1, 0xff965465);
            let arm = if matches!(pose, Pose::Happy | Pose::Picked | Pose::Bounce(_)) {
                12
            } else {
                8
            };
            self.dot(19 + s * arm, 36 + dy, 3, INK);
            self.dot(19 + s * arm, 36 + dy, 2, DARK);
        }
        self.oval(26, 36 + dy, 3, 5, INK);
        self.oval(26, 36 + dy, 2, 4, PINE);
        self.block(25, 37 + dy, 3, 2, TEAL);
        self.oval(19, 32 + dy, 12, 4, INK);
        self.oval(19, 32 + dy, 11, 3, PINE);
        self.oval(19, 31 + dy, 11, 3, TEAL);
        self.block(13, 34 + dy, 6, 1, MINT);
        self.dot(23, 34 + dy, 2, INK);
        self.dot(23, 34 + dy, 1, 0xffffc948);
    }
}
fn flying(i: u8) -> bool {
    (12..36).contains(&(i % 56))
}
pub fn render(pose: Pose, kind: Species) -> Frame {
    let mut c = Canvas([[0; SIDE]; SIDE]);
    if pose == Pose::Ball {
        c.dot(24, 24, 23, INK);
        c.dot(24, 24, 20, 0xffc42a54);
        c.dot(22, 21, 17, 0xfffe5068);
        for y in 21..28 {
            c.block(4, y, 41, 1, MILK);
        }
        c.oval(17, 12, 6, 3, MILK);
        c.dot(33, 34, 3, 0xfff69285);
        return c.0;
    }
    let dy = match pose {
        Pose::Happy => -2,
        Pose::Picked => -1,
        Pose::Trot(i, _) => match kind {
            Species::Panda => [1, 1, 0, -1, 0, 1, 1, 0, -1, 0][i as usize % 10],
            Species::Dog => [0, -1, -2, -1, 0, 1][i as usize % 6],
            Species::Rabbit => [1, 0, -1, -1, -1, 0, 1, 1][i as usize % 8],
            Species::Cat => [0, 0, -1, -1, 0, 0, -1, -1][i as usize % 8],
            _ => [0, -1, -2, -1][i as usize % 4],
        },
        Pose::Bounce(i) => [0, 1, 0, -1, -2, -2, -1, 0, 1, 0][i as usize % 10],
        Pose::Eat(i, _) | Pose::Rub(i) => {
            if i % 2 == 0 {
                0
            } else {
                -1
            }
        }
        Pose::Nap(i) => 1 + (i % 2) as i32,
        _ => 0,
    };
    c.tail(pose, kind);
    if let Pose::Trot(i, _) = pose {
        if kind == Species::Dragon && flying(i) {
            let beat = [1, 5, 10, 13, 10, 5, 0, -5, -8, -5, 0, 1][i as usize % 12];
            for wing in [-1, 1] {
                for j in 0..15 {
                    let x = 19 + wing * (5 + j);
                    let y = 30 - beat * j / 14 - j / 3;
                    let h = 11 - j / 2 - (j % 5 - 2i32).abs();
                    c.block(x, y, 1, h, INK);
                    if j < 14 {
                        c.block(x, y + 2, 1, h - 3, if j % 5 == 0 { PINE } else { LIGHT });
                    }
                }
            }
        }
    }
    c.body(pose, dy, kind);
    c.face(pose, if pose == Pose::Blink { 1 } else { dy }, kind);
    let palette = kind.palette();
    for pixel in c.0.iter_mut().flatten() {
        *pixel = match *pixel {
            COAT => palette[0],
            LIGHT => palette[1],
            RUST => palette[2],
            DARK => palette[3],
            CREAM => palette[4],
            TEAL => palette[5],
            MINT => palette[6],
            PINE => palette[7],
            0xff965465 => palette[2],
            x => x,
        }
    }
    if pose == Pose::Happy {
        for (i, row) in [
            "0110110", "1111111", "1111111", "0111110", "0011100", "0001000",
        ]
        .iter()
        .enumerate()
        {
            for (j, ch) in row.bytes().enumerate() {
                if ch == b'1' {
                    c.block(38 + j as i32, 5 + i as i32, 1, 1, 0xfffa4569)
                }
            }
        }
        c.block(39, 6, 1, 1, MILK);
    }
    match pose {
        Pose::Climb(i) => {
            // First hook both paws over the lip. As the chest clears it,
            // alternate the supporting paw and the one reaching up.
            let n = i.min(32) as i32;
            let offset =
                [36, 35, 32, 28, 24, 21, 19, 19, 18, 17, 14, 10, 6, 3, 1, 0][n.min(15) as usize];
            let old = c.0;
            c.0 = [[0; SIDE]; SIDE];
            let lip = (40 + (n - 9).max(0)).min(48);
            for row in offset..lip {
                c.0[row as usize] = old[(row - offset) as usize];
            }
            if lip < 48 {
                let len = (17 - (n - 12).max(0) * 3).max(1);
                c.block(21 - len, lip, 2 * len, 1, INK);
                if lip < 47 {
                    c.block(21 - len, lip + 1, 2 * len, 1, MINT);
                }
            }
            for (x, lag) in [(6, 0), (32, 4)] {
                if n < lag / 2 {
                    continue;
                }
                let reach = [0, 2, 6, 10, 9, 6, 4, 1][((n + lag) % 8) as usize];
                let y = if n < 10 {
                    39
                } else if n < 15 {
                    39 - (n - 10)
                } else {
                    36 - reach
                };
                let shoulder = (35 + offset).min(39);
                c.block(x - 2, y, 5, (shoulder - y).max(0), INK);
                c.block(x - 1, y, 3, (shoulder - y).max(0), palette[2]);
                c.oval(x, y, 4, 3, INK);
                c.oval(x, y, 3, 2, palette[1]);
                for toe in [-1, 1] {
                    c.block(x + toe, y + 1, 1, 2, palette[2]);
                }
            }
            if n >= 26 {
                c.spark(41, 8 + (n - 26) / 2);
            }
        }
        Pose::Clock(seconds, relax) => {
            // A stepped bezel, inset dark face and unobstructed 3x5 digits.
            let light = if relax { 0xffffd38a } else { 0xff81eed3 };
            for (x, y, w, h, color) in [
                (2, 31, 36, 17, INK),
                (0, 33, 40, 13, INK),
                (2, 32, 36, 15, light),
                (1, 33, 38, 13, light),
                (3, 33, 34, 13, 0xff151c30),
                (2, 34, 36, 11, 0xff151c30),
            ] {
                c.block(x, y, w, h, color);
            }
            let digits = [
                0x7b6f, 0x2492, 0x73e7, 0x73cf, 0x5bc9, 0x79cf, 0x79ef, 0x7249, 0x7bef, 0x7bcf,
            ];
            for (i, n) in [
                seconds / 600,
                seconds / 60 % 10,
                seconds % 60 / 10,
                seconds % 10,
            ]
            .into_iter()
            .enumerate()
            {
                let bits = digits[n as usize % 10];
                let x = [5, 12, 22, 29][i];
                for j in 0..15 {
                    if bits & (1 << (14 - j)) != 0 {
                        c.block(x + 2 * (j % 3), 35 + (j / 3) * 2, 2, 2, light);
                    }
                }
            }
            for y in [37, 41] {
                c.block(19, y, 2, 2, light);
            }
            for x in [2, 38] {
                c.dot(x, 34, 2, INK);
                c.dot(x, 34, 1, palette[1]);
            }
        }
        Pose::Eat(i, treat) => {
            let y = 36 - (i % 2) as i32 * 4;
            c.food(19, y, treat, i);
            for s in [-1, 1] {
                c.dot(19 + s * 6, y + 2, 3, INK);
                c.dot(19 + s * 6, y + 2, 2, DARK)
            }
            if i > 3 {
                c.block(11, y - 4, 2, 2, LIGHT);
                c.block(25, y - 6, 2, 2, MILK)
            }
        }
        Pose::Rub(i) => {
            c.heart(36, 9 - (i % 5) as i32);
            c.heart(1, 6 + (i % 3) as i32);
        }
        Pose::Nap(i) => {
            let y = 3 + (i % 3) as i32;
            for (x, dy) in [(32, 7), (39, 0)] {
                c.block(x, y + dy, 6, 2, INK);
                c.block(x, y + dy + 5, 6, 2, INK);
                for j in 0..4 {
                    c.block(x + 4 - j, y + dy + j + 1, 2, 2, INK)
                }
            }
        }
        Pose::Hungry(i) => c.food(39, 7 + i as i32 % 2, false, 0),
        Pose::Bounce(i) => c.spark(40, 8 + (i % 3) as i32),
        Pose::Trot(_, true) => {
            for row in &mut c.0 {
                row.reverse()
            }
        }
        _ => {}
    }
    if let Pose::Trot(i, _) = pose {
        // Keep an air gap below both feet. The whole sprite lifts as one,
        // including its tail and ears, without moving its collision bounds.
        let lift = match kind {
            Species::Rabbit => [0, 3, 7, 9, 7, 3, 0, 0][i as usize % 8],
            Species::Dragon if flying(i) => {
                ((i % 56 - 11).min(36 - i % 56) as usize * 2).min(8) + usize::from(i % 8 < 4)
            }
            _ => 0,
        };
        if matches!(kind, Species::Dragon | Species::Rabbit) {
            let old = c.0;
            c.0 = [[0; SIDE]; SIDE];
            for y in 0..38 {
                for x in 0..38 {
                    c.0[10 - lift + y][5 + x] = old[(y * 48 + 24) / 38][(x * 48 + 24) / 38];
                }
            }
        }
        let shift = match kind {
            Species::Panda => [-2, -2, -1, 0, 1, 2, 2, 1, 0, -1][i as usize % 10],
            Species::Cat => {
                if i % 8 < 4 {
                    1
                } else {
                    -1
                }
            }
            _ => 0i32,
        };
        for row in &mut c.0 {
            if shift < 0 {
                row.rotate_left((-shift) as usize);
                row[48 - (-shift) as usize..].fill(0)
            }
            if shift > 0 {
                row.rotate_right(shift as usize);
                row[..shift as usize].fill(0)
            }
        }
    }
    c.0
}
impl Canvas {
    fn spark(&mut self, x: i32, y: i32) {
        self.block(x - 1, y - 4, 3, 9, 0xffffb229);
        self.block(x - 4, y - 1, 9, 3, 0xffffb229);
        self.dot(x, y, 1, MILK);
    }
    fn heart(&mut self, x: i32, y: i32) {
        for (j, (a, b)) in [(1, 2), (0, 7), (0, 7), (1, 5), (2, 3), (3, 1)]
            .into_iter()
            .enumerate()
        {
            self.block(x + a, y + j as i32, b, 1, 0xfff03b68)
        }
        self.block(x + 4, y, 2, 1, 0xfff03b68)
    }
    fn ball(&mut self, x: i32, y: i32) {
        self.dot(x, y, 5, INK);
        self.dot(x, y, 4, 0xfffb4759);
        self.block(x - 4, y, 9, 2, MILK);
        self.dot(x - 1, y - 2, 1, MILK);
    }
    fn food(&mut self, x: i32, y: i32, treat: bool, step: u8) {
        if treat {
            self.dot(x, y, 6, INK);
            self.dot(x, y, 5, 0xffdc7738);
            self.dot(x, y - 1, 4, 0xffffc563);
            for (a, b) in [(-2, -3), (2, -2), (1, 2), (-3, 1)] {
                self.block(x + a, y + b, 2, 2, DARK)
            }
            if step >= 4 {
                self.dot(x + 3, y - 3, 3, MILK)
            }
        } else {
            self.oval(x, y, 7, 5, INK);
            self.oval(x, y - 1, 6, 4, MILK);
            self.block(x - 5, y - 2, 3, 2, TEAL);
            self.block(x, y - 3, 3, 2, 0xffeb4839);
            self.block(x - 6, y, 13, 3, PINE);
            self.block(x - 5, y + 2, 11, 2, TEAL);
            self.block(x - 7, y, 15, 1, INK);
        }
    }
}
pub fn symbol(which: usize) -> Frame {
    let mut c = Canvas([[0; SIDE]; SIDE]);
    match which {
        0 | 1 => c.food(24, 24, which == 1, 0),
        2 => c.ball(24, 24),
        _ => {
            c.dot(24, 24, 6, INK);
            c.dot(24, 24, 5, 0xffffbf42);
            c.dot(27, 21, 4, 0xffeee6ff);
            c.block(28, 18, 2, 2, INK)
        }
    }
    c.0
}
#[allow(dead_code)]
pub fn scaled(pose: Pose, size: usize, output: &mut [u32]) {
    scaled_pet(pose, size, output, Species::RedPanda)
}
pub fn scaled_pet(pose: Pose, size: usize, output: &mut [u32], kind: Species) {
    let frame = render(pose, kind);
    for (y, row) in output.chunks_exact_mut(size).enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = frame[(2 * y + 1) * SIDE / (2 * size)][(2 * x + 1) * SIDE / (2 * size)];
        }
    }
}
#[test]
fn all_poses_have_clickable_faces_and_clear_corners() {
    for pose in [Pose::Idle, Pose::Happy, Pose::Blink, Pose::Picked] {
        for n in [16, 64, 96, 144, 240, 384] {
            let mut pixels = vec![0; n * n];
            scaled(pose, n, &mut pixels);
            for i in [0, n - 1, n * n - 1, n * (n - 1)] {
                assert_eq!(pixels[i], 0);
            }
            assert_eq!(pixels[n / 2 * n + n / 2] >> 24, 255);
            assert!(pixels.iter().all(|&c| c == 0 || c >> 24 == 255));
        }
    }
}

#[test]
fn every_pet_peeks_then_pulls_itself_up() {
    for kind in Species::ALL {
        let peek = render(Pose::Climb(0), kind);
        assert!(peek[..33].iter().flatten().all(|&p| p == 0));
        for i in 0..=32 {
            let f = render(Pose::Climb(i), kind);
            assert!(f.iter().flatten().any(|&p| p != 0));
            if i >= 15 {
                assert_ne!(f[24][19], 0);
            }
        }
        assert_ne!(render(Pose::Climb(15), kind), render(Pose::Climb(19), kind));
    }
}
#[test]
fn every_species_supports_every_motion() {
    let mut unique = Vec::new();
    for kind in Species::ALL {
        let face = render(Pose::Idle, kind);
        assert!(!unique.contains(&face));
        unique.push(face);
        for i in 0..56 {
            for pose in [
                Pose::Idle,
                Pose::Picked,
                Pose::Happy,
                Pose::Blink,
                Pose::Trot(i, false),
                Pose::Trot(i, true),
                Pose::Nap(i),
                Pose::Eat(i, true),
                Pose::Eat(i, false),
                Pose::Rub(i),
                Pose::Wag(i),
                Pose::Bounce(i),
                Pose::Ball,
                Pose::Clock(1500, false),
                Pose::Hungry(i),
            ] {
                let f = render(pose, kind);
                assert_ne!(f[24][24], 0);
                assert_eq!(f[0][0], 0);
            }
        }
    }
}
