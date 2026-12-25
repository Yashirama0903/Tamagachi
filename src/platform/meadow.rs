//! Tiny original landscape. One art pixel is about two display pixels.
//! The clock and the animation phase are inputs so frames are reproducible.
use super::*;
pub const W: i32 = 224;
pub const H: i32 = 188;
pub type Hits = [Option<Rect>; 6];
pub struct Scene {
    pub pixels: Vec<u32>,
    pub hits: Hits,
    pub season: &'static str,
    pub light: &'static str,
}
fn mix(a: u32, b: u32, t: i32) -> u32 {
    let f = |k| {
        ((((a >> k) & 255u32) as i32 * (100 - t) + ((b >> k) & 255u32) as i32 * t) / 100) as u32
    };
    f(16) << 16 | f(8) << 8 | f(0)
}
fn noise(i: i32) -> i32 {
    let x = (i as u32).wrapping_mul(2654435761);
    ((x ^ (x >> 16)).wrapping_mul(2246822519) >> 12) as i32
}
impl Scene {
    fn line(&mut self, x: i32, y: i32, n: i32, c: u32) {
        let (l, r) = (x.max(0), (x + n).min(W));
        if l < r && (0..H).contains(&y) {
            self.pixels[(y * W + l) as usize..(y * W + r) as usize].fill(c)
        }
    }
    fn boxy(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for i in 0..h {
            self.line(x, y + i, w, c)
        }
    }
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for j in -h..=h {
            let a =
                (w as f64 * (1. - (j as f64 / (h as f64 + 0.25)).powi(2)).sqrt()).round() as i32;
            self.line(x - a, y + j, 2 * a + 1, c);
        }
    }
    fn pine(&mut self, x: i32, y: i32, h: i32, a: u32, b: u32, cap: u32) {
        self.boxy(x - 1, y - h + 3, 3, h, 0x422f46);
        for tier in (0..4).rev() {
            let top = y - h + tier * h / 6;
            let size = h * (7 + tier) / 24;
            for j in 0..size {
                let half = (j * (6 + tier) / 12 + noise(j / 2 + x) % 2).max(1);
                let shade = if j < size / 5 {
                    cap
                } else if j > size * 4 / 5 {
                    a
                } else {
                    b
                };
                self.line(x - half, top + j, half * 2 + 1, shade);
                self.line(x + 1, top + j, half, if j < size / 5 { b } else { a });
                if j % 4 == 2 {
                    self.line(x - half, top + j, half / 2 + 1, cap)
                }
            }
        }
    }
    fn cottage(&mut self, x: i32, y: i32, snow: bool, night: bool, t: i32) {
        let wall = if night { 0x754157 } else { 0xb56446 };
        let roof = if snow { 0xe9f4ff } else { 0xffac61 };
        let ink = 0x412843;
        for i in 0..4 {
            let m = (t / 4 + 9 * i) % 36;
            let xx = x + 9 + m / 5 + ((m as f64 / 5.).sin() * 2.) as i32;
            if m < 27 {
                self.oval(
                    xx,
                    y - 25 - m / 2,
                    1 + m / 8,
                    1 + m / 12,
                    if night { 0x9da4ca } else { 0xffedd3 },
                )
            }
        }
        self.boxy(x + 7, y - 26, 5, 14, ink);
        self.boxy(x + 6, y - 26, 7, 2, roof);
        self.boxy(x - 15, y - 12, 31, 14, ink);
        self.boxy(x - 14, y - 12, 29, 12, wall);
        for j in 0..14 {
            let w = j + 5;
            self.line(x - w, y - 24 + j, 2 * w + 1, ink);
            self.line(
                x - w + 1,
                y - 24 + j,
                2 * w - 1,
                if j < 3 { roof } else { 0x964351 },
            );
            if j > 3 {
                self.line(x - j + 3, y - 24 + j, 2 * j - 5, wall)
            }
            self.line(x - w, y - 24 + j, 3, roof);
            self.line(x + w - 2, y - 24 + j, 3, roof);
        }
        self.boxy(x - 3, y - 9, 7, 10, ink);
        self.boxy(x - 2, y - 8, 5, 9, 0x97504b);
        for i in [-10, 10] {
            self.boxy(x + i - 3, y - 9, 7, 8, ink);
            for j in [0, 3] {
                for k in [0, 3] {
                    self.boxy(x + i - 2 + j, y - 8 + k, 2, 2, 0xffdc7b)
                }
            }
            self.line(x + i - 4, y - 1, 9, roof);
        }
        self.oval(x, y - 15, 3, 3, ink);
        self.oval(x, y - 15, 2, 2, 0xffe792);
        self.line(x - 5, y + 1, 11, 0xd98d5c);
    }
}
#[cfg(test)]
pub fn landscape(month: u16, hour: u16, frame: u32) -> Scene {
    landscape_fit(month, hour, frame, W, 164)
}
pub fn landscape_fit(month: u16, hour: u16, frame: u32, width: i32, height: i32) -> Scene {
    // Keep the sun and moon round when one edge is stretched.
    let aspect = width as f64 * 164. / (height as f64 * W as f64);
    let sx = |v: i32| (v as f64 / aspect.max(1.)).round() as i32;
    let sy = |v: i32| (v as f64 * aspect.min(1.)).round() as i32;
    let t = (frame % 1_000_000) as i32;
    let season = ((month % 12) / 3) as usize;
    let night = !(6..20).contains(&hour);
    let dusk = matches!(hour,6..=7|17..=19);
    let snow = season == 0;
    let mut s = Scene {
        pixels: vec![0; (W * H) as usize],
        hits: [None; 6],
        season: ["Winter", "Spring", "Summer", "Autumn"][season],
        light: if night {
            "Night"
        } else if hour < 8 {
            "Dawn"
        } else if dusk {
            "Dusk"
        } else {
            "Day"
        },
    };
    let (top, horizon, far, near, water) = if night {
        (0x131738, 0x997aaf, 0x514c86, 0x383967, 0x5665a1)
    } else if dusk {
        (0x8167b4, 0xffc789, 0xa57498, 0x805581, 0xeb9c8d)
    } else {
        (0x50afdc, 0xffefd1, 0x91bacc, 0x6292aa, 0x72cce0)
    };
    let sky = |y: i32| mix(top, horizon, (y * 100 / 82).clamp(0, 100));
    for y in 0..H {
        s.line(0, y, W, sky(y))
    }
    if night {
        for i in 0..61 {
            let (x, y) = (noise(i + 21) % W, noise(i * 3 + 7) % 63);
            let a = if (t / 10 + i) % 7 == 0 {
                0xffffdd
            } else {
                0xaabfe2
            };
            s.line(x, y, 1, a);
            if i % 11 == 0 {
                s.line(x - 1, y, 3, a);
                s.boxy(x, y - 1, 1, 3, a);
            }
        }
    }
    let sun = if hour < 12 { 134 } else { 154 };
    for j in (1..=6).rev() {
        let r = 9 + j * 2;
        let ry = sy(r).max(1);
        for y in -ry..=ry {
            let d = sx((((ry * ry - y * y) as f64).sqrt() * r as f64 / ry as f64).round() as i32);
            s.line(
                sun - d,
                36 + y,
                2 * d + 1,
                mix(sky(36 + y), 0xffe6ad, 24 - 3 * j),
            );
        }
    }
    s.oval(sun, 36, sx(10).max(1), sy(10).max(1), 0xffefbf);
    if night {
        s.oval(sun + sx(4), 36 - sy(3), sx(8).max(1), sy(8).max(1), sky(33))
    }
    for (idx, (start, y, w)) in [(7, 33, 14), (73, 47, 17), (166, 22, 12), (201, 56, 19)]
        .into_iter()
        .enumerate()
    {
        let x = (start + t / (5 + idx as i32) + 36) % (W + 72) - 36;
        let c = mix(sky(y), 0xfff6eb, if night { 18 } else { 67 });
        s.oval(x, y, w, 3, c);
        s.oval(x - 4, y - 3, w / 2, 4, c);
        s.oval(x + 4, y - 2, w / 3, 3, c);
        s.line(x - w - 8, y + 4, w + 7, c);
    }
    for (x, y, w, col) in [
        (12, 48, 54i32, far),
        (69, 40, 60, far),
        (181, 46, 57, far),
        (120, 55, 49, near),
        (43, 57, 44, near),
        (219, 53, 48, near),
    ] {
        for dx in -w..=w {
            let h = y + dx.abs() * 44 / w + noise((x + dx) / 3) % 3;
            let shade = if dx < 0 { mix(col, horizon, 23) } else { col };
            s.boxy(x + dx, h, 1, 98 - h, shade);
            let cap = (10 - dx.abs() * 12 / w + noise(dx / 3) % 5 - dx.abs() / 4).max(0);
            s.boxy(
                x + dx,
                h,
                1,
                cap,
                if dx < 0 {
                    mix(horizon, 0xffffff, 74)
                } else {
                    mix(col, 0xffffff, 46)
                },
            );
        }
    }
    let tint = |c| {
        if night {
            mix(c, 0x232151, 55)
        } else if dusk {
            mix(c, 0xab5867, 27)
        } else {
            c
        }
    };
    let a = tint([0x164557, 0x215951, 0x145546, 0x682f46][season]);
    let b = tint([0x417984, 0x478149, 0x268159, 0xbe5637][season]);
    let cap = tint([0xe6fcff, 0xffadc3, 0x91c65e, 0xffb546][season]);
    let grass = tint([0xd3eef7, 0xb6dc72, 0x8acb69, 0xe2a053][season]);
    for x in 0..W {
        let y = 76 + ((x as f64 / 34.).sin() * 5.) as i32;
        let h = noise(x) % 9;
        s.boxy(x, y - h, 1, 30, mix(near, b, 45));
    }
    for y in 83..118 {
        s.line(0, y, W, mix(water, near, (y - 83) * 2));
        let n = noise(y + t / 9) % 17;
        s.line(sun - 9 + n / 2, y, 4 + n / 2, mix(water, 0xffefc0, 60));
        for j in 0..6 {
            s.line(
                (noise(j + y * 11) + t / 5) % W,
                y,
                2 + noise(j * y) % 8,
                mix(water, horizon, 38),
            );
        }
    }
    for x in 0..W {
        let bank = 87 + (x - 54).abs() / 5;
        if x < 110 {
            s.boxy(x, bank, 1, 112 - bank, b);
            s.line(x, bank, 1, cap)
        }
        if x % 5 == 0 && (x < 48 || x > 183) {
            s.pine(x, 95 + noise(x) % 7, 13 + noise(x + 1) % 24, a, b, cap);
        }
        let slope = 103 + ((x as f64 / 35.).sin() * 4.) as i32;
        s.boxy(x, slope, 1, H - slope, grass);
        s.boxy(x, slope, 1, 3, mix(grass, cap, 40));
    }
    s.cottage(66, 91, snow, night, t);
    for i in 0..400 {
        let (x, y) = (noise(i + 310) % W, 110 + noise(i * 7) % 56);
        s.line(
            x,
            y,
            1 + noise(i * 5) % 5,
            mix(grass, if i % 3 == 0 { 0xffffff } else { b }, 19),
        );
    }
    for (x, y, h) in [(20, 112, 64), (0, 128, 90), (202, 106, 51), (223, 121, 85)] {
        s.pine(x, y, h, a, b, cap)
    }
    for x in 0..W {
        let h = 156 + ((x as f64 / 13.).sin() * 4.) as i32 + noise(x) % 4;
        s.boxy(x, h, 1, H - h, mix(grass, b, 48));
        if x % 3 == 0 {
            s.boxy(x, h - 3, 1, 6, b);
            s.line(x - 1, h - 3, 3, if x % 2 == 0 { 0xffdf94 } else { cap })
        }
    }
    for i in 0..if snow { 29 } else { 12 } {
        let angle = (t as f64 / 20. + i as f64 * 3.).sin();
        let x = (noise(i * 11 + 1) + t / 3 + (angle * 4.) as i32) % W;
        let y = (noise(i + 7) + t / (if snow { 2 + i % 3 } else { 5 + i % 4 })) % 164;
        if snow {
            s.line(x, y, 1 + i % 2, 0xfffaff)
        } else {
            s.line(x, y, 3, cap);
            s.line(
                x + (angle * 1.5) as i32,
                y + 1,
                2,
                if season == 1 { 0xffe0ee } else { 0xffc460 },
            );
        }
    }
    s
}
impl Scene {
    #[cfg(test)]
    pub fn residents(&mut self, p: Profile, frame: u32) {
        self.fit_residents(p, frame, W, 164)
    }
    // Keep pets square when the scene is wider or taller than its default shape.
    pub fn fit_residents(&mut self, p: Profile, frame: u32, pixel_w: i32, pixel_h: i32) {
        let pets: Vec<_> = Species::ALL.into_iter().filter(|&k| p.allowed(k)).collect();
        let count = pets.len();
        let lanes = if count > 3 { 2 } else { 1 };
        for (i, k) in pets.into_iter().enumerate() {
            let cols = (count + lanes - 1 - i % lanes) / lanes;
            let width = (W - 16) / cols as i32;
            let cap = if count > 3 { 32 } else { 40 };
            let ratio = pixel_w as f64 * 164. / (pixel_h as f64 * W as f64);
            let size = (cap as f64 / ratio.max(1.)).round().max(1.) as i32;
            let tall = (cap as f64 * ratio.min(1.)).round().max(1.) as i32;
            let span = width - size - 3;
            let rate = [26, 42, 37, 18, 29, 38][k as usize];
            let t = frame % 1_000_000;
            let phase = ((t as i32 * rate / 100 + 7 + i as i32 * 31) % (2 * (span + 9))) - 9;
            let x = 8
                + width * (i / lanes) as i32
                + if phase > span {
                    2 * span + 9 - phase
                } else {
                    phase
                }
                .clamp(0, span);
            let base = if lanes == 1 {
                144 + ((t as f64 / 39. + i as f64).sin() * 8.) as i32
            } else {
                122 + 32 * (i % 2) as i32
            };
            let y = base - tall;
            let pause = phase < 0 || phase >= span && phase < span + 9;
            let pose = if pause {
                if t % 23 == 0 {
                    Pose::Blink
                } else {
                    Pose::Idle
                }
            } else {
                Pose::Trot((t + i as u32 * 13) as u8, phase < span)
            };
            let img = crate::sprite::render(pose, k);
            self.oval(
                x + size / 2,
                base - 2,
                size * 2 / 5,
                2,
                if k == p.active { 0xffcf68 } else { 0x637e87 },
            );
            for j in 0..tall {
                for u in 0..size {
                    let pixel = img[(j * 48 / tall) as usize][(u * 48 / size) as usize];
                    if pixel != 0 {
                        self.line(x + u, y + j, 1, pixel & 0xffffff)
                    }
                }
            }
            self.hits[k as usize] = Some(Rect {
                left: x,
                top: y,
                right: x + size,
                bottom: base,
            });
        }
    }
}
#[test]
fn scene_changes_slowly_and_each_resident_can_be_selected() {
    let mut p = Profile::new(Species::Dog, Care::default());
    for (m, h) in [(12, 23), (3, 7), (6, 12), (9, 17)] {
        let first = landscape(m, h, 0);
        let next = landscape(m, h, 1);
        let changed = first
            .pixels
            .iter()
            .zip(next.pixels)
            .filter(|(a, b)| **a != *b)
            .count();
        assert!(changed < first.pixels.len() / 10);
        assert_ne!(first.pixels, landscape(m, h, 60).pixels);
    }
    for n in 0..6 {
        let mut s = landscape(1, 0, 19);
        s.residents(p, 19);
        assert_eq!(s.hits.iter().flatten().count(), n + 1);
        for (i, r) in s.hits.iter().enumerate() {
            if let Some(r) = r {
                assert!(r.left >= 0 && r.right <= W && r.top > 24 && r.bottom <= 164);
                for other in s.hits[i + 1..].iter().flatten() {
                    assert!(
                        other.left >= r.right
                            || r.left >= other.right
                            || r.bottom <= other.top
                            || other.bottom <= r.top
                    );
                }
            }
        }
        match n {
            0 => p.catches = 5,
            1 => p.strokes = 12,
            2 => p.bond = 85,
            3 => p.meals = 10,
            _ => p.best = 7,
        }
    }
}
