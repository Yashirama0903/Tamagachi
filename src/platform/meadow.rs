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
#[derive(Clone, Copy)]
struct Span {
    off: u32,
    start: u32,
    len: u16,
}

struct Layer {
    spans: Vec<Span>,
    data: Vec<u32>,
}

impl Layer {
    fn from_scratch(buf: &[u32]) -> Self {
        let mut spans = Vec::new();
        let mut data = Vec::new();
        let mut i = 0;
        let n = buf.len();
        while i < n {
            if buf[i] == 0 {
                i += 1;
                continue;
            }
            let off = i;
            let row_end = (i / W as usize + 1) * W as usize;
            while i < row_end && buf[i] != 0 {
                i += 1;
            }
            let start = data.len() as u32;
            data.extend_from_slice(&buf[off..i]);
            spans.push(Span {
                off: off as u32,
                start,
                len: (i - off) as u16,
            });
        }
        Self { spans, data }
    }
    #[inline]
    fn blit(&self, dst: &mut [u32]) {
        for sp in &self.spans {
            let off = sp.off as usize;
            let len = sp.len as usize;
            let st = sp.start as usize;
            dst[off..off + len].copy_from_slice(&self.data[st..st + len]);
        }
    }
}

struct BackdropCache {
    key: (u16, u16, i32, i32),
    sky: Vec<u32>,
    mid: Layer,
    fg_back: Layer,
    fg_front: Layer,
    water_rows: [u32; 35],
    water_shimmer: u32,
    water_ripple: u32,
    cloud_colors: [u32; 4],
    cap: u32,
    season: usize,
    night: bool,
    snow: bool,
    sun: i32,
    season_name: &'static str,
    light_name: &'static str,
}

impl BackdropCache {
    fn build(month: u16, hour: u16, width: i32, height: i32) -> Self {
        let aspect = width as f64 * 164. / (height as f64 * W as f64);
        let sx = |v: i32| (v as f64 / aspect.max(1.)).round() as i32;
        let sy = |v: i32| (v as f64 * aspect.min(1.)).round() as i32;
        let season = ((month % 12) / 3) as usize;
        let night = !(6..20).contains(&hour);
        let dusk = matches!(hour, 6..=7 | 17..=19);
        let snow = season == 0;
        let season_name = ["Winter", "Spring", "Summer", "Autumn"][season];
        let light_name = if night {
            "Night"
        } else if hour < 8 {
            "Dawn"
        } else if dusk {
            "Dusk"
        } else {
            "Day"
        };
        let (top, horizon, far, near, water) = if night {
            (0x131738, 0x997aaf, 0x514c86, 0x383967, 0x5665a1)
        } else if dusk {
            (0x8167b4, 0xffc789, 0xa57498, 0x805581, 0xeb9c8d)
        } else {
            (0x50afdc, 0xffefd1, 0x91bacc, 0x6292aa, 0x72cce0)
        };
        let sky_fn = |y: i32| mix(top, horizon, (y * 100 / 82).clamp(0, 100));
        let sun = if hour < 12 { 134 } else { 154 };

        // Layer 0: Sky + sun/moon glow + sun/moon disk
        let mut s = Scene {
            pixels: vec![0; (W * H) as usize],
            hits: [None; 6],
            season: season_name,
            light: light_name,
        };
        for y in 0..H {
            s.line(0, y, W, sky_fn(y));
        }
        for j in (1..=6).rev() {
            let r = 9 + j * 2;
            let ry = sy(r).max(1);
            for y in -ry..=ry {
                let d =
                    sx((((ry * ry - y * y) as f64).sqrt() * r as f64 / ry as f64).round() as i32);
                s.line(
                    sun - d,
                    36 + y,
                    2 * d + 1,
                    mix(sky_fn(36 + y), 0xffe6ad, 24 - 3 * j),
                );
            }
        }
        s.oval(sun, 36, sx(10).max(1), sy(10).max(1), 0xffefbf);
        if night {
            s.oval(
                sun + sx(4),
                36 - sy(3),
                sx(8).max(1),
                sy(8).max(1),
                sky_fn(33),
            );
        }
        let sky = s.pixels;

        let cloud_colors =
            [33, 47, 22, 56].map(|y| mix(sky_fn(y), 0xfff6eb, if night { 18 } else { 67 }));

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

        // Layer 1: Mountains + back treeline
        let mut m = Scene {
            pixels: vec![0; (W * H) as usize],
            hits: [None; 6],
            season: season_name,
            light: light_name,
        };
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
                m.boxy(x + dx, h, 1, 98 - h, shade);
                let c_h = (10 - dx.abs() * 12 / w + noise(dx / 3) % 5 - dx.abs() / 4).max(0);
                m.boxy(
                    x + dx,
                    h,
                    1,
                    c_h,
                    if dx < 0 {
                        mix(horizon, 0xffffff, 74)
                    } else {
                        mix(col, 0xffffff, 46)
                    },
                );
            }
        }
        let tree_col = mix(near, b, 45);
        for x in 0..W {
            let y = 76 + ((x as f64 / 34.).sin() * 5.) as i32;
            let h = noise(x) % 9;
            m.boxy(x, y - h, 1, 30, tree_col);
        }
        let mid = Layer::from_scratch(&m.pixels);

        let mut water_rows = [0u32; 35];
        for (idx, wr) in water_rows.iter_mut().enumerate() {
            *wr = mix(water, near, idx as i32 * 2);
        }
        let water_shimmer = mix(water, 0xffefc0, 60);
        let water_ripple = mix(water, horizon, 38);

        // Layer 2: Riverbank + mid pines + grass slope + 400 tufts + 4 foreground pines + wildflowers
        m.pixels.fill(0);
        let grass_top = mix(grass, cap, 40);
        for x in 0..W {
            let bank = 87 + (x - 54).abs() / 5;
            if x < 110 {
                m.boxy(x, bank, 1, 112 - bank, b);
                m.line(x, bank, 1, cap);
            }
            if x % 5 == 0 && (x < 48 || x > 183) {
                m.pine(x, 95 + noise(x) % 7, 13 + noise(x + 1) % 24, a, b, cap);
            }
            let slope = 103 + ((x as f64 / 35.).sin() * 4.) as i32;
            m.boxy(x, slope, 1, H - slope, grass);
            m.boxy(x, slope, 1, 3, grass_top);
        }
        let tuft_light = mix(grass, 0xffffff, 19);
        let tuft_dark = mix(grass, b, 19);
        for i in 0..400 {
            let (x, y) = (noise(i + 310) % W, 110 + noise(i * 7) % 56);
            m.line(
                x,
                y,
                1 + noise(i * 5) % 5,
                if i % 3 == 0 { tuft_light } else { tuft_dark },
            );
        }
        for (x, y, h) in [(20, 112, 64), (0, 128, 90), (202, 106, 51), (223, 121, 85)] {
            m.pine(x, y, h, a, b, cap);
        }
        let flower_grass = mix(grass, b, 48);
        for x in 0..W {
            let h = 156 + ((x as f64 / 13.).sin() * 4.) as i32 + noise(x) % 4;
            m.boxy(x, h, 1, H - h, flower_grass);
            if x % 3 == 0 {
                m.boxy(x, h - 3, 1, 6, b);
                m.line(x - 1, h - 3, 3, if x % 2 == 0 { 0xffdf94 } else { cap });
            }
        }
        let fg_back = Layer::from_scratch(&m.pixels);
        let fg_front = Layer {
            spans: Vec::new(),
            data: Vec::new(),
        };

        Self {
            key: (month, hour, width, height),
            sky,
            mid,
            fg_back,
            fg_front,
            water_rows,
            water_shimmer,
            water_ripple,
            cloud_colors,
            cap,
            season,
            night,
            snow,
            sun,
            season_name,
            light_name,
        }
    }
}

thread_local! {
    static BACKDROP: std::cell::RefCell<Option<BackdropCache>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub fn landscape(month: u16, hour: u16, frame: u32) -> Scene {
    landscape_fit(month, hour, frame, W, 164)
}
pub fn landscape_fit(month: u16, hour: u16, frame: u32, width: i32, height: i32) -> Scene {
    let t = (frame % 1_000_000) as i32;
    BACKDROP.with(|cell| {
        let mut slot = cell.borrow_mut();
        let need_rebuild = slot
            .as_ref()
            .is_none_or(|c| c.key != (month, hour, width, height));
        if need_rebuild {
            *slot = Some(BackdropCache::build(month, hour, width, height));
        }
        let c = slot.as_ref().unwrap();
        let mut s = Scene {
            pixels: c.sky.clone(),
            hits: [None; 6],
            season: c.season_name,
            light: c.light_name,
        };
        if c.night {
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
        for (idx, (start, y, w)) in [(7, 33, 14), (73, 47, 17), (166, 22, 12), (201, 56, 19)]
            .into_iter()
            .enumerate()
        {
            let x = (start + t / (5 + idx as i32) + 36) % (W + 72) - 36;
            let col = c.cloud_colors[idx];
            s.oval(x, y, w, 3, col);
            s.oval(x - 4, y - 3, w / 2, 4, col);
            s.oval(x + 4, y - 2, w / 3, 3, col);
            s.line(x - w - 8, y + 4, w + 7, col);
        }
        c.mid.blit(&mut s.pixels);
        for (idx, &row_col) in c.water_rows.iter().enumerate() {
            let y = 83 + idx as i32;
            s.line(0, y, W, row_col);
            let n = noise(y + t / 9) % 17;
            s.line(c.sun - 9 + n / 2, y, 4 + n / 2, c.water_shimmer);
            for j in 0..6 {
                s.line(
                    (noise(j + y * 11) + t / 5) % W,
                    y,
                    2 + noise(j * y) % 8,
                    c.water_ripple,
                );
            }
        }
        c.fg_back.blit(&mut s.pixels);
        s.cottage(66, 91, c.snow, c.night, t);
        c.fg_front.blit(&mut s.pixels);
        for i in 0..if c.snow { 29 } else { 12 } {
            let angle = (t as f64 / 20. + i as f64 * 3.).sin();
            let x = (noise(i * 11 + 1) + t / 3 + (angle * 4.) as i32) % W;
            let y = (noise(i + 7) + t / (if c.snow { 2 + i % 3 } else { 5 + i % 4 })) % 164;
            if c.snow {
                s.line(x, y, 1 + i % 2, 0xfffaff);
            } else {
                s.line(x, y, 3, c.cap);
                s.line(
                    x + (angle * 1.5) as i32,
                    y + 1,
                    2,
                    if c.season == 1 { 0xffe0ee } else { 0xffc460 },
                );
            }
        }
        s
    })
}
impl Scene {
    fn mini_heart(&mut self, x: i32, y: i32) {
        self.line(x - 2, y, 2, 0xf03b68);
        self.line(x + 1, y, 2, 0xf03b68);
        self.line(x - 2, y + 1, 5, 0xf03b68);
        self.line(x - 1, y + 2, 3, 0xf03b68);
        self.line(x, y + 3, 1, 0xf03b68);
        self.line(x - 1, y, 1, 0xfff3d7);
    }
    fn mini_spark(&mut self, x: i32, y: i32, col: u32) {
        self.line(x - 1, y, 3, col);
        self.boxy(x, y - 1, 1, 3, col);
        self.line(x, y, 1, 0xfff8e6);
    }
    fn mini_z(&mut self, x: i32, y: i32) {
        self.line(x, y, 3, 0x321e32);
        self.line(x + 1, y + 1, 1, 0x321e32);
        self.line(x, y + 2, 3, 0x321e32);
    }
    fn mini_puff(&mut self, x: i32, y: i32) {
        self.line(x - 1, y, 3, 0xf3faff);
        self.line(x, y - 1, 1, 0xdbeaf2);
    }
    #[cfg(test)]
    pub fn residents(&mut self, p: Profile, frame: u32) {
        self.fit_residents(p, frame, W, 164)
    }
    // Keep pets square when the scene is wider or taller than its default shape.
    pub fn fit_residents(&mut self, p: Profile, frame: u32, pixel_w: i32, pixel_h: i32) {
        let mut pets = [Species::RedPanda; 6];
        let mut count = 0usize;
        for k in Species::ALL {
            if p.allowed(k) {
                pets[count] = k;
                count += 1;
            }
        }
        let lanes = if count > 3 { 2 } else { 1 };
        let cap = if count > 3 { 36 } else { 40 };
        let ratio = pixel_w as f64 * 164. / (pixel_h as f64 * W as f64);
        let size = (cap as f64 / ratio.max(1.)).round().max(1.) as i32;
        let tall = (cap as f64 * ratio.min(1.)).round().max(1.) as i32;
        let mut u_map = [0u8; 64];
        let size_u = (size as usize).min(64);
        for u in 0..size_u {
            u_map[u] = (((2 * u as i32 + 1) * 48) / (2 * size)).min(47) as u8;
        }
        let t = frame % 1_000_000;

        #[derive(Clone, Copy)]
        struct Slot {
            kind: Species,
            x: i32,
            y: i32,
            base: i32,
            pause: bool,
            right: bool,
        }
        let mut slots = [Slot {
            kind: Species::RedPanda,
            x: 0,
            y: 0,
            base: 0,
            pause: false,
            right: false,
        }; 6];
        for (i, &k) in pets[..count].iter().enumerate() {
            let cols = (count + lanes - 1 - i % lanes) / lanes;
            let width = (W - 16) / cols as i32;
            let span = (width - size - 3).max(1);
            let rate = [26, 42, 37, 18, 29, 38][k as usize];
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
                120 + 38 * (i % 2) as i32
            };
            let y = base - tall;
            let pause = phase < 0 || (phase >= span && phase < span + 9);
            slots[i] = Slot {
                kind: k,
                x,
                y,
                base,
                pause,
                right: phase < span,
            };
        }

        // Detect nearby pet pairs for periodic friendly social greetings.
        let mut partner = [None::<usize>; 6];
        for a in 0..count {
            if partner[a].is_some() {
                continue;
            }
            for b in (a + 1)..count {
                if partner[b].is_some() {
                    continue;
                }
                let dx = ((slots[a].x + size / 2) - (slots[b].x + size / 2)).abs();
                let dy = (slots[a].base - slots[b].base).abs();
                if dx <= 68 && dy <= 42 && (t / 48 + a as u32 + b as u32) % 3 == 0 {
                    partner[a] = Some(b);
                    partner[b] = Some(a);
                    break;
                }
            }
        }

        for i in 0..count {
            let slot = slots[i];
            let k = slot.kind;
            let x = slot.x;
            let base = slot.base;
            let y = slot.y;
            let mut lift_px = 0i32;
            let mut shadow_scale = 100i32;

            let pose = if let Some(p_idx) = partner[i] {
                let p_slot = slots[p_idx];
                match ((t / 12) + i as u32) % 3 {
                    0 => Pose::Happy,
                    1 => Pose::Wag(((t / 3) as u8).wrapping_add(i as u8)),
                    _ => Pose::Trot(0, p_slot.x > x),
                }
            } else if slot.pause && (t + i as u32 * 17) % 64 < 16 {
                let phase = t + i as u32 * 17;
                let frame = (phase % 16) as u8;
                if phase / 64 % 2 == 0 {
                    k.groom(phase / 128, frame)
                } else {
                    Pose::Act(
                        crate::sprite::Trick::SOLO[(phase as usize / 128 + i) % 5],
                        frame,
                        slot.right,
                    )
                }
            } else if slot.pause {
                match k {
                    Species::RedPanda => {
                        if (t / 24) % 2 == 0 {
                            Pose::Wag((t / 3) as u8)
                        } else if t % 23 == 0 {
                            Pose::Blink
                        } else {
                            Pose::Idle
                        }
                    }
                    Species::Dragon => {
                        if (t / 20) % 2 == 0 {
                            Pose::Bounce((t / 3) as u8)
                        } else if t % 23 == 0 {
                            Pose::Blink
                        } else {
                            Pose::Idle
                        }
                    }
                    Species::Dog => {
                        if (t / 18) % 2 == 0 {
                            Pose::Bounce((t / 2) as u8)
                        } else {
                            Pose::Wag((t / 2) as u8)
                        }
                    }
                    Species::Panda => Pose::Nap((t / 8) as u8),
                    Species::Cat => {
                        if (t / 22) % 2 == 0 {
                            Pose::Happy
                        } else if t % 19 == 0 {
                            Pose::Blink
                        } else {
                            Pose::Idle
                        }
                    }
                    Species::Rabbit => {
                        if (t / 16) % 2 == 0 {
                            lift_px = [0, 1, 2, 1][(t as usize / 3) % 4];
                            shadow_scale = 100 - lift_px * 12;
                            Pose::Happy
                        } else if t % 23 == 0 {
                            Pose::Blink
                        } else {
                            Pose::Idle
                        }
                    }
                }
            } else {
                let step = (t + i as u32 * 13) as u8;
                match k {
                    Species::Rabbit => {
                        lift_px = [0, 2, 4, 5, 4, 2, 0, 0][step as usize % 8];
                        shadow_scale = 100 - lift_px * 9;
                    }
                    Species::Dragon if (12..36).contains(&(step % 56)) => {
                        lift_px = (((step % 56 - 11).min(36 - step % 56) as i32) / 2).min(5)
                            + i32::from(step % 8 < 4);
                        shadow_scale = 100 - lift_px * 8;
                    }
                    _ => {}
                }
                Pose::Trot(step, slot.right)
            };

            let shadow_rx = ((size * 2 / 5) * shadow_scale / 100).max(4);
            self.oval(
                x + size / 2,
                base - 2,
                shadow_rx,
                2,
                if k == p.active { 0xffcf68 } else { 0x637e87 },
            );
            let draw_y = (y - lift_px).max(25);
            let seed = super::journal::seed(k, p.seed);
            let shiny = crate::sprite::is_shiny(seed, k);
            let sparkle_phase = ((t / 4) as u8).wrapping_add(i as u8);
            crate::sprite::with_cached_styled(pose, k, seed, sparkle_phase, |img| {
                for j in 0..tall {
                    let py = draw_y + j;
                    if !(0..H).contains(&py) {
                        continue;
                    }
                    let sy = (((2 * j + 1) * 48) / (2 * tall)).min(47) as usize;
                    let src_row = &img[sy];
                    let row_off = (py * W) as usize;
                    for u in 0..size {
                        let px = x + u;
                        if !(0..W).contains(&px) {
                            continue;
                        }
                        let sx = if (u as usize) < 64 {
                            u_map[u as usize] as usize
                        } else {
                            (((2 * u + 1) * 48) / (2 * size)).min(47) as usize
                        };
                        let pixel = src_row[sx];
                        if pixel != 0 {
                            self.pixels[row_off + px as usize] = pixel & 0xffffff;
                        }
                    }
                }
            });

            // Shiny pets shimmer with orbiting starlight sparkles in the biome.
            if shiny {
                let orbit = ((t / 6 + i as u32 * 2) % 4) as i32;
                let (sx, sy) = match orbit {
                    0 => (x + 2, (draw_y + 2).max(26)),
                    1 => (x + size - 3, (draw_y + 3).max(26)),
                    2 => (x + size - 2, (draw_y + tall / 2).max(26)),
                    _ => (x + 1, (draw_y + tall / 2 + 2).max(26)),
                };
                self.mini_spark(sx, sy, if orbit % 2 == 0 { 0xffea75 } else { 0xa8f5ff });
            }

            // Species-specific ambient visual flourishes & pet-to-pet social emotes.
            let bob = ((t / 5 + i as u32) % 3) as i32;
            if let Some(p_idx) = partner[i] {
                if i < p_idx {
                    let p_slot = slots[p_idx];
                    let mx = (x + p_slot.x + size) / 2;
                    let my = (draw_y.min(p_slot.y) + 2 - bob).max(26);
                    if (t / 24) % 2 == 0 {
                        self.mini_heart(mx, my);
                    } else {
                        self.mini_spark(mx, my + 1, 0xffd15c);
                    }
                }
            } else if slot.pause {
                match k {
                    Species::RedPanda if (t / 24) % 2 == 0 => {
                        self.mini_heart(x + size - 4, (draw_y - 2 - bob).max(26));
                    }
                    Species::Dragon if (t / 20) % 2 == 0 => {
                        let ey = (draw_y + 4 - (t % 8) as i32).max(26);
                        self.mini_spark(x + size - 3, ey, 0xffb229);
                    }
                    Species::Dog => {
                        self.mini_spark(x + 3, (draw_y + 1 - bob).max(26), 0xffdc7b);
                    }
                    Species::Panda => {
                        let zy = (draw_y - 1 - (t / 6 % 5) as i32).max(26);
                        self.mini_z(x + size - 5, zy);
                    }
                    Species::Cat if (t / 22) % 2 == 0 => {
                        let sx = x + size - 2 + ((t / 4) % 3) as i32;
                        let sy = (draw_y + 7 - bob).max(26);
                        self.mini_spark(sx, sy, 0x9ef0ff);
                    }
                    Species::Rabbit if lift_px == 0 && (t / 16) % 2 == 0 => {
                        self.mini_puff(x + size / 2 - 5, base - 2);
                        self.mini_puff(x + size / 2 + 5, base - 2);
                    }
                    _ => {}
                }
            } else {
                match k {
                    Species::Dragon if lift_px > 0 => {
                        let trail_x = if slot.right { x - 2 } else { x + size + 1 };
                        self.mini_spark(trail_x, draw_y + tall / 2 + bob, 0xffb229);
                    }
                    Species::Rabbit if lift_px == 0 => {
                        let puff_x = if slot.right { x + 3 } else { x + size - 3 };
                        self.mini_puff(puff_x, base - 2);
                    }
                    _ => {}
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
