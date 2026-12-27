//! Pixel layers for Pip. Zero alpha is part of the hit mask, including the corners.
#[path = "antics.rs"]
mod antics;
pub use antics::Trick;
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
    BallRoll(u8),
    Clock(u16, bool),
    Climb(u8),
    Nap(u8),
    Rub(u8),
    Trot(u8, bool),
    Bounce(u8),
    Wag(u8),
    Hungry(u8),
    Groom(Gesture, u8),
    Act(Trick, u8, bool),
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    Pant,
    Wash,
    Ears,
    Yawn,
}

impl Species {
    // A different favourite for each species, then rotate through the full set.
    pub fn groom(self, turn: u32, frame: u8) -> Pose {
        use Gesture::*;
        let offset = [1, 0, 0, 3, 1, 2][self as usize];
        Pose::Groom(
            [Pant, Wash, Ears, Yawn][(turn as usize + offset) % 4],
            frame,
        )
    }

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
    fn shiny_palette(self) -> [u32; 8] {
        match self {
            Self::RedPanda => [
                0xffffb84d, 0xffffe599, 0xffd97828, 0xff6b392c, 0xfffff4d9, 0xff9b6dff, 0xffd7c2ff,
                0xff5a38a8,
            ],
            Self::Dragon => [
                0xff8d68e8, 0xffd2beff, 0xff5b3da8, 0xff36226b, 0xffffeb9e, 0xffffb838, 0xffffe894,
                0xffc96d18,
            ],
            Self::Dog => [
                0xffb8d4f2, 0xffe8f4ff, 0xff7aa3cf, 0xff466287, 0xfff5faff, 0xfff04d6c, 0xffffb3c1,
                0xffa62442,
            ],
            Self::Panda => [
                0xfffff2f6, 0xffffffff, 0xfff0c2d4, 0xff783b5c, 0xffffe4ee, 0xff35c49b, 0xffa8ffe4,
                0xff1e7861,
            ],
            Self::Cat => [
                0xffffcf78, 0xffffebbd, 0xffd4963b, 0xff7a5022, 0xfffff6e3, 0xff45d9b6, 0xffb3ffeb,
                0xff1f8572,
            ],
            Self::Rabbit => [
                0xffd6ecff, 0xfff2f9ff, 0xff8cb9e8, 0xff4f6d9e, 0xffe8f4ff, 0xffff6e8a, 0xffffc2cf,
                0xffba3252,
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum FurPattern {
    #[default]
    Classic,
    Spotted,
    Striped,
    Tuxedo,
    Dappled,
    Bicolor,
}
impl FurPattern {
    pub fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Spotted => "Spotted",
            Self::Striped => "Striped",
            Self::Tuxedo => "Tuxedo",
            Self::Dappled => "Dappled",
            Self::Bicolor => "Bicolor",
        }
    }
}

#[inline]
fn pet_hash(seed: u32, kind: Species) -> u32 {
    let mut h = seed ^ ((kind as u32).wrapping_add(1).wrapping_mul(0x9e37_79b9));
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

/// Exact 25% shiny chance per pet (derived stably from the save seed).
#[inline]
pub fn is_shiny(seed: u32, kind: Species) -> bool {
    seed != 0 && (pet_hash(seed, kind) & 3) == 0
}

/// Deterministic randomized fur pattern per pet.
#[inline]
pub fn pattern(seed: u32, kind: Species) -> FurPattern {
    if seed == 0 {
        return FurPattern::Classic;
    }
    match (pet_hash(seed, kind) >> 2) % 6 {
        0 => FurPattern::Classic,
        1 => FurPattern::Spotted,
        2 => FurPattern::Striped,
        3 => FurPattern::Tuxedo,
        4 => FurPattern::Dappled,
        _ => FurPattern::Bicolor,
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
                Pose::Groom(Gesture::Yawn, 2..=13) => self.block(x - 2, y + 2, 5, 1, INK),
                Pose::Groom(Gesture::Wash | Gesture::Ears, 2..=13)
                | Pose::Rub(_)
                | Pose::Eat(_, _)
                | Pose::Happy => {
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
    fn gesture(&mut self, action: Gesture, frame: u8, dy: i32) {
        let i = (frame % 16) as usize;
        // Ease in and out so paws start and finish at the shoulder.
        let reach = [0, 2, 5, 8, 10, 10, 10, 10, 10, 10, 10, 10, 8, 5, 2, 0][i];
        let wave = [0, 2, 3, 1, 0][i % 5];
        let y = 29 + dy;
        match action {
            Gesture::Pant => {
                let tip = y + 1 + (wave + 3) * reach / 10;
                self.oval(19, y + 1, 4, 2, INK);
                self.block(16, y + 1, 7, tip - y, INK);
                self.oval(19, tip, 3, 2, INK);
                self.block(17, y + 1, 5, tip - y, 0xffde4e6b);
                self.oval(19, tip, 2, 1, ROSE);
                self.block(19, y + 1, 1, (tip - y - 1).max(0), 0xffb03654);
            }
            Gesture::Wash | Gesture::Ears => {
                let (x, py) = if action == Gesture::Wash {
                    (11 + 6 * reach / 10, 36 + dy - (3 + wave) * reach / 10)
                } else {
                    (11 - 5 * reach / 10, 36 + dy - (17 + 2 * wave) * reach / 10)
                };
                for (radius, color) in [(3, INK), (2, DARK)] {
                    for j in 0..=12 {
                        self.dot(
                            11 + (x - 11) * j / 12,
                            36 + dy + (py - 36 - dy) * j / 12,
                            radius,
                            color,
                        );
                    }
                }
                self.dot(x, py, 4, INK);
                self.dot(x, py, 3, CREAM);
                self.oval(x, py + 1, 2, 1, ROSE);
                for toe in [-2, 0, 2] {
                    self.block(x + toe, py - 2, 1, 2, DARK);
                }
                if action == Gesture::Wash && reach >= 8 {
                    self.oval(19, y, 3, 1, INK);
                    self.oval(18, y + 1, 2, 1 + wave / 2, 0xffee6284);
                    self.block(17, y + 1, 2, 1, ROSE);
                }
            }
            Gesture::Yawn => {
                let r = 1 + 4 * reach / 10;
                self.oval(19, y + 1, r + 1, r, INK);
                self.oval(19, y + r - 1, r - 1, 1, ROSE);
                if reach >= 8 {
                    self.block(16, y - 1, 1, 2, MILK);
                    self.block(22, y - 1, 1, 2, MILK);
                }
            }
        }
    }
    fn tail(&mut self, pose: Pose, kind: Species) {
        let lift = match pose {
            Pose::Picked => 3,
            Pose::Groom(Gesture::Pant, i) | Pose::Wag(i) | Pose::Trot(i, _) | Pose::Rub(i) => {
                [0, 2, 4, 2, 0, -2][i as usize % 6]
            }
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
#[allow(dead_code)]
pub fn render(pose: Pose, kind: Species) -> Frame {
    render_styled(pose, kind, 0, 0)
}

pub fn render_styled(pose: Pose, kind: Species, seed: u32, sparkle: u8) -> Frame {
    let mut c = Canvas([[0; SIDE]; SIDE]);
    if let Pose::Ball | Pose::BallRoll(_) = pose {
        let phase = match pose {
            Pose::BallRoll(p) => p % 12,
            _ => 0,
        };
        c.dot(24, 24, 23, INK);
        c.dot(24, 24, 20, 0xffc42a54);
        c.dot(22, 21, 17, 0xfffe5068);
        if phase == 0 {
            for y in 21..28 {
                c.block(4, y, 41, 1, MILK);
            }
        } else {
            let angle = (phase as f64) * std::f64::consts::PI / 12.0;
            let (sa, ca) = angle.sin_cos();
            // Tilt the equatorial stripe slightly in 3D so it curves as the ball rolls.
            let nx = sa;
            let ny = ca * 0.92;
            let nz = sa * 0.39;
            for y in 4..45 {
                let dy = (y as i32 - 24) as f64;
                for x in 4..45 {
                    let dx = (x as i32 - 24) as f64;
                    let r2 = dx * dx + dy * dy;
                    if r2 <= 400.0 {
                        let dz = (400.0 - r2).sqrt();
                        let dist = (nx * dx + ny * dy + nz * dz).abs();
                        if dist <= 3.6 {
                            c.0[y][x] = if dx + dy > 14.0 { CREAM } else { MILK };
                        }
                    }
                }
            }
        }
        c.oval(17, 12, 6, 3, MILK);
        c.dot(33, 34, 3, 0xfff69285);
        return c.0;
    }
    let dy = if let Pose::Act(action, i, _) = pose {
        antics::draw(&mut c, kind, action, i)
    } else {
        let dy = match pose {
            Pose::Groom(Gesture::Yawn, 3..=12) => -1,
            Pose::Groom(_, i) => [0, 1, 1, 0, -1][i as usize % 5],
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
        if let Pose::Groom(action, i) = pose {
            c.gesture(action, i, dy);
        }
        dy
    };
    let pat = pattern(seed, kind);
    if pat != FurPattern::Classic {
        c.apply_fur_pattern(pat, dy, pet_hash(seed, kind) >> 5);
    }
    let shiny = is_shiny(seed, kind);
    let palette = if shiny {
        kind.shiny_palette()
    } else {
        kind.palette()
    };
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
        // Keep every species at full native 48x48 pixel resolution.
        // Lift Rabbit hops and Dragon flight cleanly within available headroom.
        let want_lift = match kind {
            Species::Rabbit => [0, 1, 3, 4, 3, 1, 0, 0][i as usize % 8],
            Species::Dragon if flying(i) => {
                ((i % 56 - 11).min(36 - i % 56) as usize).min(3) + usize::from(i % 8 < 4)
            }
            _ => 0,
        };
        if want_lift > 0 {
            let top_row =
                c.0.iter()
                    .position(|row| row.iter().any(|&p| p != 0))
                    .unwrap_or(0);
            let lift = want_lift.min(top_row.saturating_sub(1));
            if lift > 0 {
                for y in 0..SIDE - lift {
                    c.0[y] = c.0[y + lift];
                }
                for row in &mut c.0[SIDE - lift..] {
                    row.fill(0);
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
    if let Pose::Act(action, i, right) = pose {
        antics::orient(&mut c, action, i, right)
    }
    if shiny && !matches!(pose, Pose::Climb(_)) {
        c.shiny_sparkles(sparkle % 6);
    }
    c.0
}
impl Canvas {
    fn apply_fur_pattern(&mut self, pat: FurPattern, dy: i32, variant: u32) {
        let shift = (variant % 3) as i32 - 1;
        for y in 4..44i32 {
            let row = y as usize;
            for x in 5..35i32 {
                let col = x as usize;
                let px = self.0[row][col];
                if !matches!(px, COAT | LIGHT | RUST) {
                    continue;
                }
                let ry = y - dy;
                match pat {
                    FurPattern::Classic => {}
                    FurPattern::Spotted => {
                        let spots = [
                            (13 + shift, 12),
                            (24 + shift, 13),
                            (11, 20),
                            (27, 19),
                            (15 - shift, 36),
                            (23 + shift, 38),
                            (19, 10),
                        ];
                        if spots.iter().any(|&(sx, sy)| {
                            (x - sx).abs() <= 1
                                && (ry - sy).abs() <= 1
                                && ((x - sx).abs() + (ry - sy).abs()) <= 1
                        }) {
                            self.0[row][col] = if px == RUST { LIGHT } else { RUST };
                        }
                    }
                    FurPattern::Striped => {
                        let forehead = (9..=14).contains(&ry) && ((x + shift - 19).abs() % 3 == 0);
                        let flank = (33..=41).contains(&ry)
                            && ((ry + (variant as i32)) % 3 == 0)
                            && (x <= 14 || x >= 24);
                        if forehead || flank {
                            self.0[row][col] = if px == RUST { DARK } else { RUST };
                        }
                    }
                    FurPattern::Tuxedo => {
                        let bib = (34..=42).contains(&ry) && (16..=22).contains(&x);
                        let tips = ry <= 9 || ry >= 41;
                        if bib || tips {
                            self.0[row][col] = if bib { MILK } else { LIGHT };
                        }
                    }
                    FurPattern::Dappled => {
                        let h = ((x + shift) * 7 + ry * 13 + variant as i32) & 15;
                        if h == 0 || h == 1 {
                            self.0[row][col] = LIGHT;
                        } else if h == 7 {
                            self.0[row][col] = RUST;
                        }
                    }
                    FurPattern::Bicolor => {
                        let split = 19 + shift + (ry - 24) / 4;
                        if x < split {
                            self.0[row][col] = if px == RUST { COAT } else { LIGHT };
                        } else if x == split && ry % 2 == 0 {
                            self.0[row][col] = RUST;
                        }
                    }
                }
            }
        }
    }
    fn shiny_glint(&mut self, x: i32, y: i32, big: bool, col: u32) {
        if !(3..=44).contains(&x) || !(3..=44).contains(&y) {
            return;
        }
        let arm = if big { 2 } else { 1 };
        self.block(x - arm, y, arm * 2 + 1, 1, col);
        self.block(x, y - arm, 1, arm * 2 + 1, col);
        self.0[y as usize][x as usize] = 0xffffffff;
    }
    fn shiny_sparkles(&mut self, phase: u8) {
        let spots: [(i32, i32, u32); 6] = [
            (6, 7, 0xffffea75),
            (41, 6, 0xffa8f5ff),
            (42, 19, 0xffffea75),
            (5, 29, 0xffa8f5ff),
            (39, 36, 0xffffd452),
            (10, 5, 0xffffffff),
        ];
        let a = phase as usize % 6;
        let b = (a + 2) % 6;
        let c = (a + 4) % 6;
        let (ax, ay, ac) = spots[a];
        let (bx, by, bc) = spots[b];
        let (cx, cy, cc) = spots[c];
        self.shiny_glint(ax, ay, true, ac);
        self.shiny_glint(bx, by, false, bc);
        self.0[cy as usize][cx as usize] = cc;
    }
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

#[inline]
fn normalize_pose(pose: Pose, kind: Species) -> Pose {
    match pose {
        Pose::Trot(i, right) => {
            let period: u8 = match kind {
                Species::RedPanda | Species::Dog => 12,
                Species::Cat | Species::Rabbit => 24,
                Species::Panda => 120,
                Species::Dragon => 168,
            };
            Pose::Trot(i % period, right)
        }
        Pose::Wag(i) => Pose::Wag(i % 6),
        Pose::Bounce(i) => Pose::Bounce(i % 10),
        Pose::Nap(i) => Pose::Nap(i % 6),
        Pose::Hungry(i) => Pose::Hungry(i % 2),
        Pose::BallRoll(i) => Pose::BallRoll(i % 12),
        other => other,
    }
}

#[inline]
fn pose_hash(pose: Pose, kind: Species, seed: u32, sparkle: u8) -> usize {
    let tag: u32 = match pose {
        Pose::Idle => 1,
        Pose::Blink => 2,
        Pose::Picked => 3,
        Pose::Happy => 4,
        Pose::Ball => 5,
        Pose::Eat(a, b) => 0x100 | ((a as u32) << 1) | (b as u32),
        Pose::Clock(s, r) => 0x200 | ((s as u32) << 1) | (r as u32),
        Pose::Climb(a) => 0x300 | (a as u32),
        Pose::Nap(a) => 0x400 | (a as u32),
        Pose::Rub(a) => 0x500 | (a as u32),
        Pose::Trot(a, b) => 0x600 | ((a as u32) << 1) | (b as u32),
        Pose::Bounce(a) => 0x700 | (a as u32),
        Pose::Wag(a) => 0x800 | (a as u32),
        Pose::Hungry(a) => 0x900 | (a as u32),
        Pose::Groom(g, a) => 0xb00 | ((g as u32) << 4) | (a as u32),
        Pose::Act(action, i, right) => {
            0xc00 | ((action as u32) << 5) | ((i as u32) << 1) | right as u32
        }
        Pose::BallRoll(a) => 0xa00 | (a as u32),
    };
    let mut h = (tag
        ^ ((kind as u32).wrapping_mul(0x9e37_79b9))
        ^ seed.wrapping_mul(0x27d4_eb2d)
        ^ ((sparkle as u32).wrapping_mul(0x1656_67b1)))
    .wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h as usize) & 255
}

struct FrameSlot {
    key: Option<(Species, Pose, u32, u8)>,
    frame: Frame,
}

struct ScaleLut {
    size: usize,
    x_map: Vec<u8>,
}

thread_local! {
    static FRAME_CACHE: std::cell::RefCell<Vec<FrameSlot>> = std::cell::RefCell::new(Vec::new());
    static SCALE_LUT: std::cell::RefCell<ScaleLut> = const {
        std::cell::RefCell::new(ScaleLut { size: 0, x_map: Vec::new() })
    };
}

#[allow(dead_code)]
pub fn with_cached<R>(pose: Pose, kind: Species, f: impl FnOnce(&Frame) -> R) -> R {
    with_cached_styled(pose, kind, 0, 0, f)
}

pub fn with_cached_styled<R>(
    pose: Pose,
    kind: Species,
    seed: u32,
    sparkle: u8,
    f: impl FnOnce(&Frame) -> R,
) -> R {
    let norm = normalize_pose(pose, kind);
    let sp = if is_shiny(seed, kind) { sparkle % 6 } else { 0 };
    let eff_seed = if matches!(norm, Pose::Ball | Pose::BallRoll(_)) {
        0
    } else {
        seed
    };
    FRAME_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.is_empty() {
            cache.reserve_exact(256);
            for _ in 0..256 {
                cache.push(FrameSlot {
                    key: None,
                    frame: [[0; SIDE]; SIDE],
                });
            }
        }
        let idx = pose_hash(norm, kind, eff_seed, sp);
        let slot = &mut cache[idx];
        if slot.key != Some((kind, norm, eff_seed, sp)) {
            slot.frame = render_styled(norm, kind, eff_seed, sp);
            slot.key = Some((kind, norm, eff_seed, sp));
        }
        f(&slot.frame)
    })
}

#[allow(dead_code)]
pub fn scaled_pet(pose: Pose, size: usize, output: &mut [u32], kind: Species) {
    scaled_pet_styled(pose, size, output, kind, 0, 0);
}

pub fn scaled_pet_styled(
    pose: Pose,
    size: usize,
    output: &mut [u32],
    kind: Species,
    seed: u32,
    sparkle: u8,
) {
    if size == 0 {
        return;
    }
    SCALE_LUT.with(|lut_cell| {
        let mut lut = lut_cell.borrow_mut();
        if lut.size != size {
            lut.size = size;
            lut.x_map.clear();
            lut.x_map.reserve(size);
            let denom = 2 * size;
            for x in 0..size {
                lut.x_map.push(((2 * x + 1) * SIDE / denom) as u8);
            }
        }
        let x_map = &lut.x_map;
        let denom = 2 * size;
        with_cached_styled(pose, kind, seed, sparkle, |frame| {
            let mut prev_sy = usize::MAX;
            for y in 0..size {
                let sy = (2 * y + 1) * SIDE / denom;
                let row_start = y * size;
                if sy == prev_sy {
                    let prev_start = (y - 1) * size;
                    output.copy_within(prev_start..prev_start + size, row_start);
                } else {
                    prev_sy = sy;
                    let src_row = &frame[sy];
                    let dst_row = &mut output[row_start..row_start + size];
                    for (dst, &sx) in dst_row.iter_mut().zip(x_map.iter()) {
                        *dst = src_row[sx as usize];
                    }
                }
            }
        });
    });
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
                Pose::BallRoll(i),
                Pose::Clock(1500, false),
                Pose::Hungry(i),
            ] {
                let f = render(pose, kind);
                assert_ne!(f[24][24], 0);
                assert_eq!(f[0][0], 0);
            }
        }
    }
    // Rolling ball produces distinct, valid frames across its rotation cycle.
    let mut ball_frames = Vec::new();
    for phase in 0..12u8 {
        let f = render(Pose::BallRoll(phase), Species::RedPanda);
        assert_ne!(f[24][24], 0);
        assert_eq!(f[0][0], 0);
        assert!(!ball_frames.contains(&f));
        ball_frames.push(f);
    }
    // Every species keeps full native height during Trot (no 48->38 downscale).
    for kind in Species::ALL {
        let idle = render(Pose::Idle, kind);
        let trot = render(Pose::Trot(0, false), kind);
        let span = |f: &Frame| {
            let top = f.iter().position(|r| r.iter().any(|&p| p != 0)).unwrap();
            let bot = f.iter().rposition(|r| r.iter().any(|&p| p != 0)).unwrap();
            bot - top
        };
        assert!((span(&idle) as i32 - span(&trot) as i32).abs() <= 4);
    }
}

#[test]
fn randomized_fur_patterns_and_shiny_sparkle_chance() {
    for kind in Species::ALL {
        let mut shiny_count = 0usize;
        let mut seen_patterns = [false; 6];
        let mut sample_shiny_seed = 0u32;
        for seed in 1..=10_000u32 {
            if is_shiny(seed, kind) {
                shiny_count += 1;
                if sample_shiny_seed == 0 {
                    sample_shiny_seed = seed;
                }
            }
            seen_patterns[pattern(seed, kind) as usize] = true;
        }
        // 25% shiny chance across 10,000 seeds (expected 2,500).
        assert!(
            (2300..=2700).contains(&shiny_count),
            "unexpected shiny count {shiny_count} for {kind:?}"
        );
        assert!(seen_patterns.iter().all(|&seen| seen));

        // Verify distinct non-classic fur patterns visibly change the coat.
        let classic = render_styled(Pose::Idle, kind, 0, 0);
        for target_pat in 1..6u8 {
            let pat_seed = (1..=10_000u32)
                .find(|&s| !is_shiny(s, kind) && pattern(s, kind) as u8 == target_pat)
                .unwrap();
            let styled = render_styled(Pose::Idle, kind, pat_seed, 0);
            assert_ne!(styled, classic);
            assert_eq!(styled[0][0], 0);
            assert_ne!(styled[24][24], 0);
        }

        // Verify shiny pets have distinct palettes and animated sparkle frames.
        let mut sparkle_frames = Vec::new();
        for phase in 0..6u8 {
            let f = render_styled(Pose::Idle, kind, sample_shiny_seed, phase);
            assert_ne!(f, classic);
            assert_eq!(f[0][0], 0);
            assert_eq!(f[0][47], 0);
            assert_eq!(f[47][0], 0);
            assert_eq!(f[47][47], 0);
            assert_ne!(f[24][24], 0);
            assert!(!sparkle_frames.contains(&f));
            sparkle_frames.push(f);
        }
    }
}

#[test]
fn grooming_frames_move_and_keep_clear_edges() {
    for kind in Species::ALL {
        let mut sequences = Vec::new();
        for action in 0..4 {
            let mut frames = Vec::new();
            for i in 0..16 {
                let f = render_styled(kind.groom(action, i), kind, 42, 0);
                assert_ne!(f[24][24], 0);
                for corner in [f[0][0], f[0][47], f[47][0], f[47][47]] {
                    assert_eq!(corner, 0)
                }
                assert!(f.iter().flatten().all(|&p| p == 0 || p >> 24 == 255));
                if !frames.contains(&f) {
                    frames.push(f)
                }
            }
            assert!(frames.len() >= 5, "{kind:?}: {action}");
            assert!(!sequences.contains(&frames));
            sequences.push(frames);
        }
    }
}
