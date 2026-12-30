//! Short, interruptible actions. Draw at native resolution before the
//! shared coat/palette pass, so the same animal appears in every pose.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trick {
    Stretch,
    Sneeze,
    Scratch,
    Roll,
    ChaseTail,
    Peek,
    Shy,
    Lonely,
    Bored,
    Nuzzle,
    HighFive,
    Doze,
    Balance,
}
impl Trick {
    pub const SOLO: [Self; 5] = [
        Self::Stretch,
        Self::Sneeze,
        Self::Scratch,
        Self::Roll,
        Self::ChaseTail,
    ];
    pub fn delay(self) -> u32 {
        match self {
            Self::ChaseTail | Self::Roll => 85,
            Self::Doze => 285,
            Self::Bored | Self::Lonely => 160,
            _ => 116,
        }
    }
}

use Trick::*;
fn paw(c: &mut Canvas, x: i32, y: i32) {
    c.dot(x, y, 4, INK);
    c.dot(x, y, 3, DARK);
    c.oval(x, y + 1, 2, 1, ROSE);
    for dx in [-2, 0, 2] {
        c.block(x + dx, y - 2, 1, 2, CREAM)
    }
}
fn reach(c: &mut Canvas, from: (i32, i32), to: (i32, i32)) {
    for (r, col) in [(3, INK), (2, DARK)] {
        for j in 0..=16 {
            c.dot(
                from.0 + (to.0 - from.0) * j / 16,
                from.1 + (to.1 - from.1) * j / 16,
                r,
                col,
            )
        }
    }
    paw(c, to.0, to.1);
}
pub(super) fn draw(c: &mut Canvas, k: Species, action: Trick, frame: u8) -> i32 {
    let i = (frame % 16) as usize;
    let beat = [0, 1, 2, 1][i % 4];
    let rise = [0, 1, 3, 5, 7, 8, 8, 8, 8, 8, 8, 7, 5, 3, 1, 0][i];
    let dy = match action {
        Sneeze => [0, -1, 0, -1, 0, -1, -2, -2, 4, 5, 3, 1, 0, 1, 0, 0][i],
        Stretch => -rise / 4,
        Scratch => beat,
        Shy | Lonely | Bored | Doze => rise / 2 + beat / 2,
        Balance => [3, 4, 2, 0, -1, 0, 1, 0, -1, 0, 1, 0, -1, 0, 0, 0][i],
        Peek => 2 - rise / 2 + beat / 2,
        Nuzzle => beat,
        HighFive => 1 - rise / 3,
        _ => 0,
    };
    let face = match action {
        Balance if i > 2 => Pose::Happy,
        Peek | ChaseTail => Pose::Idle,
        HighFive | Nuzzle | Scratch => Pose::Happy,
        Shy if i < 4 || i >= 12 => Pose::Idle,
        Sneeze if i < 3 || i >= 11 => Pose::Idle,
        _ => Pose::Blink,
    };
    let turning_away = action == ChaseTail && (2..=5).contains(&(i % 8));
    if !turning_away {
        c.tail(Pose::Wag(frame), k);
    }
    c.body(
        if action == ChaseTail {
            Pose::Trot(frame, false)
        } else {
            Pose::Idle
        },
        if action == Stretch { dy } else { 0 },
        k,
    );
    c.face(face, dy, k);
    match action {
        Balance => {
            // Compress on impact, then tip the outstretched paws in opposition.
            let tilt = [0, 0, 1, 3, 5, 4, 2, 0, -2, -4, -3, -1, 1, 2, 1, 0][i];
            for s in [-1, 1] {
                reach(
                    c,
                    (19 + 8 * s, 35),
                    (19 + s * (9 + rise * 3 / 4), 37 - rise / 2 + s * tilt),
                );
            }
            if (2..6).contains(&i) {
                c.spark(39, 13 - i as i32);
            }
        }
        Stretch => {
            for s in [-1, 1] {
                reach(
                    c,
                    (19 + s * 8, 35),
                    (19 + s * (8 + rise / 2), 36 - rise * 2),
                );
            }
            if rise > 5 {
                c.spark(40, 11 + beat)
            }
        }
        Sneeze => {
            if (8..14).contains(&i) {
                c.oval(19, 29 + dy, 3, 2, INK);
                c.block(18, 30 + dy, 3, 1, ROSE);
                let d = (i as i32 - 8) * 2;
                for (x, y) in [(13, 35), (10, 31), (16, 36)] {
                    c.dot((x - d).max(2), y + d / 2, 1, 0xff9ee6ff);
                }
            } else if i < 8 {
                c.dot(19, 29 + dy, 1 + beat, ROSE);
            }
        }
        Scratch => {
            let top = 38 - (rise * (10 + beat * 3) / 8);
            reach(c, (13, 40), (12 - rise, top));
            if rise >= 6 {
                c.block(1, top - 7, 2, 3, 0xffffce74);
                c.block(4, top - 9, 1, 3, 0xffffce74);
            }
        }
        Roll => {
            // Tuck the paws over the belly during the roll.
            for s in [-1, 1] {
                paw(c, 19 + s * (8 - rise / 2), 36 - rise / 2)
            }
        }
        ChaseTail => {
            // Show the back of the head and the tail sweeping across the
            // foreground for the far half of each spin.
            if turning_away {
                c.oval(19, 22, 15, 11, INK);
                c.oval(19, 22, 14, 10, COAT);
                c.oval(19, 18, 11, 5, LIGHT);
                c.oval(19, 20, 12, 6, COAT);
                let sweep = [-2, -1, 1, 2][i % 8 - 2];
                if matches!(k, Species::Panda | Species::Rabbit) {
                    let x = 19 + sweep * 3;
                    c.dot(x, 37, 5, INK);
                    c.dot(x, 37, 4, if k == Species::Panda { DARK } else { MILK });
                    c.dot(x - 1, 35, 1, LIGHT);
                } else {
                    for r in [4, 3] {
                        for j in 0..=7 {
                            let x = 19 + sweep * j;
                            let y = 38 - j * 2;
                            let color = match (k, j) {
                                (Species::Dragon, 7) => 0xffffa343,
                                (_, 7) => MILK,
                                (Species::RedPanda, 1 | 2 | 5 | 6) => RUST,
                                _ => LIGHT,
                            };
                            c.dot(x, y, r, if r == 4 { INK } else { color });
                        }
                    }
                }
            }
            if i % 4 == 0 {
                c.block(2, 42, 6, 2, CREAM);
                c.block(5, 39, 3, 1, MILK)
            }
        }
        Peek => {
            // Look past the near edge and lift a paw to investigate.
            for x in [12, 26] {
                c.block(x - 3, 21 + dy, 2, 3, INK);
                c.block(x - 2, 21 + dy, 1, 1, MILK)
            }
            reach(c, (11, 36), (11 - rise * 3 / 4, 36 - rise));
            if rise > 3 {
                let y = 6 + beat;
                for (x, j, w) in [
                    (0, 0, 6),
                    (-1, 2, 2),
                    (5, 2, 2),
                    (3, 4, 4),
                    (2, 6, 2),
                    (2, 10, 2),
                ] {
                    c.block(37 + x, y + j, w, 2, 0xffffd580)
                }
            }
        }
        Shy => {
            for s in [-1, 1] {
                reach(c, (19 + 8 * s, 36), (19 + 7 * s, 36 - rise))
            }
        }
        Lonely => {
            c.oval(19, 30 + dy, 3, 2, INK);
            c.oval(19, 32 + dy, 3, 2, MILK);
            let y = 26 + dy + i as i32 % 8;
            c.dot(10, y, 2, 0xff78caff);
            c.block(9, y - 1, 1, 1, MILK);
        }
        Bored => {
            for x in [12, 26] {
                c.block(x - 2, 24 + dy, 5, 1, INK);
                c.block(x - 1, 25 + dy, 2, 1, INK)
            }
            for j in 0..=i.min(11) / 4 {
                c.dot(33 + j as i32 * 5, 9 + beat, 1, MILK)
            }
        }
        Nuzzle => {
            c.heart(4, 10 - rise);
            c.heart(33, 5 + beat);
            c.block(7, 25 + dy, 5, 2, ROSE);
            reach(c, (10, 36), (10 - rise / 2, 36 - rise / 2));
        }
        HighFive => {
            reach(c, (11, 36), (11 - 6 * rise / 8, 36 - 2 * rise));
            if rise == 8 {
                c.spark(5, 10 + beat)
            }
        }
        Doze => {
            for x in [33, 40] {
                let y = if x == 33 { 10 } else { 3 } + beat;
                c.block(x, y, 6, 2, MILK);
                c.block(x, y + 5, 6, 2, MILK);
                for j in 1..5 {
                    c.block(x + 5 - j, y + j, 2, 1, MILK)
                }
            }
        }
    }
    dy
}
pub(super) fn orient(c: &mut Canvas, action: Trick, i: u8, right: bool) {
    if action == Roll && (1..15).contains(&i) {
        let (s, t) = (std::f64::consts::TAU * i as f64 / 15.).sin_cos();
        let src = c.0;
        for y in 0..48 {
            for x in 0..48 {
                let px = x as f64 - 23.5;
                let py = y as f64 - 24.;
                let u = (23.5 + px * t + py * s).round() as i32;
                let v = (24. + py * t - px * s).round() as i32;
                c.0[y][x] =
                    if (0..48).contains(&u) && (0..48).contains(&v) && px * px + py * py <= 552. {
                        src[v as usize][u as usize]
                    } else {
                        0
                    };
            }
        }
    }
    if right ^ (action == ChaseTail && i % 8 >= 4) {
        for row in &mut c.0 {
            row.reverse()
        }
    }
}
#[test]
fn every_action_is_animated_mirrored_and_clickable() {
    for k in Species::ALL {
        for action in Trick::SOLO
            .into_iter()
            .chain([Peek, Shy, Lonely, Bored, Nuzzle, HighFive, Doze, Balance])
        {
            let mut frames = Vec::new();
            for i in 0..16 {
                let mut f = render(Pose::Act(action, i, false), k);
                assert!(f[24][24] != 0 && f[24][23] != 0);
                for y in [0, 47] {
                    for x in [0, 47] {
                        assert_eq!(f[y][x], 0, "{k:?} {action:?} {i}")
                    }
                }
                assert!(f.iter().flatten().all(|&a| a == 0 || a >> 24 == 255));
                for r in &mut f {
                    r.reverse()
                }
                assert_eq!(f, render(Pose::Act(action, i, true), k));
                if !frames.contains(&f) {
                    frames.push(f)
                }
            }
            assert!(frames.len() >= 4, "{k:?} {action:?}");
        }
    }
}
