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
    Fetch(u8, bool),
    Nap(u8),
    Rub(u8),
    Trot(u8, bool),
    Bounce(u8),
    Wag(u8),
    Hungry(u8),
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
    fn face(&mut self, pose: Pose, dy: i32) {
        let y = 22 + dy;
        for side in [-1, 1] {
            let x = 19 + side * 11;
            self.dot(x, y - 10, 6, INK);
            self.dot(x, y - 10, 5, MILK);
            self.dot(x, y - 10, 4, CREAM);
            self.dot(x, y - 9, 3, DARK);
        }
        self.oval(19, y, 16, 12, INK);
        self.oval(19, y, 15, 11, RUST);
        self.oval(19, y - 1, 14, 10, LIGHT);
        self.oval(19, y, 14, 10, COAT);
        self.block(4, y, 30, 4, COAT);
        for side in [-1, 1] {
            let x = 19 + side * 7;
            self.oval(x + side * 3, y + 4, 4, 4, CREAM);
            self.oval(x + side * 3, y + 3, 4, 4, MILK);
            self.oval(x + side, y + 1, 4, 4, RUST);
            self.oval(x + side, y + 2, 3, 3, DARK);
            self.oval(x - side, y - 4, 2, 1, MILK);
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
        // A two-leaf sprout.
        self.block(18, y - 15, 3, 5, INK);
        self.oval(16, y - 15, 4, 2, INK);
        self.oval(16, y - 15, 3, 1, TEAL);
        self.oval(22, y - 16, 4, 3, INK);
        self.oval(22, y - 16, 3, 2, TEAL);
        self.block(22, y - 17, 3, 1, MINT);
        self.block(19, y - 14, 1, 3, PINE);
    }
    fn tail(&mut self, pose: Pose) {
        let lift = match pose {
            Pose::Picked => 3,
            Pose::Wag(i) | Pose::Trot(i, _) | Pose::Rub(i) => [0, 2, 4, 2, 0, -2][i as usize % 6],
            _ => 0,
        };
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
    fn body(&mut self, pose: Pose, dy: i32) {
        self.oval(19, 36 + dy, 11, 8, INK);
        self.oval(19, 36 + dy, 10, 7, RUST);
        self.oval(19, 36 + dy, 9, 6, COAT);
        self.oval(19, 37 + dy, 6, 5, CREAM);
        for s in [-1, 1] {
            let x = 19 + s * 7;
            let dy = dy
                + match pose {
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
            let arm = if matches!(
                pose,
                Pose::Happy | Pose::Picked | Pose::Bounce(_) | Pose::Fetch(_, true)
            ) {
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
pub fn render(pose: Pose) -> Frame {
    let mut c = Canvas([[0; SIDE]; SIDE]);
    let dy = match pose {
        Pose::Happy => -2,
        Pose::Picked => -1,
        Pose::Trot(i, _) => [0, -1, -2, -1][i as usize % 4],
        Pose::Bounce(i) | Pose::Fetch(i, _) => [0, 1, 0, -1, -2, -2, -1, 0, 1, 0][i as usize % 10],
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
    c.tail(pose);
    c.body(pose, dy);
    c.face(pose, if pose == Pose::Blink { 1 } else { dy });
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
        Pose::Fetch(i, hit) => {
            let t = i.min(9) as i32;
            let x = if hit { 41 - 22 * t / 9 } else { 39 - t * 3 };
            let y = if hit {
                33 - (9 - t) * t
            } else {
                18 - ((9 - t) * t) / 2
            };
            c.ball(x, y);
            if hit && i > 6 {
                c.spark(36, 10)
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
pub fn scaled(pose: Pose, size: usize, output: &mut [u32]) {
    let frame = render(pose);
    for (y, row) in output.chunks_exact_mut(size).enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = frame[(2 * y + 1) * SIDE / (2 * size)][(2 * x + 1) * SIDE / (2 * size)];
        }
    }
}
#[test]
fn all_poses_have_clickable_faces_and_clear_corners() {
    for pose in [Pose::Idle, Pose::Happy, Pose::Blink, Pose::Picked] {
        for n in [16, 96, 144, 192, 240, 384] {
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
