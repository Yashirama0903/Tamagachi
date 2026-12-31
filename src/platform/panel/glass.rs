//! Liquid-glass treatment for layered Win32 bitmaps. The only backdrop
//! sampled is our own artwork. No desktop capture or extra animation timer.
use super::*;

pub(super) const WHITE: u32 = 0xf6faff;
pub(super) const MINT: u32 = 0x91ffe1;
pub(super) const INK: u32 = 0x10172e;
pub(super) const TILE: u32 = 0x364366;
pub(super) const MUTED: u32 = 0xd5dffb;

pub(super) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = (t.clamp(0., 1.) * 256.) as u32;
    let channel = |shift: u32| {
        ((((a >> shift) & 255) * (256 - t) + ((b >> shift) & 255) * t + 128) >> 8) << shift
    };
    channel(0) | channel(8) | channel(16)
}

// Our softly lit background can be sampled at displaced coordinates inside
// a lens, keeping the result independent of paint order and display scaling.
pub(super) fn light(x: f32, y: f32) -> u32 {
    let glow = |cx: f32, cy: f32, r: f32| {
        let (u, v) = ((x - cx) / r, (y - cy) / r);
        let t = (1. - u * u - v * v).max(0.);
        t * t
    };
    let base = mix(0x101831, 0x50468b, glow(22., 134., 220.));
    let base = mix(base, 0x176681, glow(330., 225., 202.));
    let base = mix(base, 0x624386, glow(205., 455., 207.));
    mix(base, 0x19596c, glow(-15., 393., 154.))
}

fn distance(x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let u = r - x.min(w - x);
    let v = r - y.min(h - y);
    r - ((u.max(0.).powi(2) + v.max(0.).powi(2)).sqrt() + u.max(v).min(0.))
}

pub(super) fn edge(color: u32, d: f32, x: f32, y: f32, scale: f32) -> u32 {
    if d <= -0.5 / scale {
        return 0;
    }
    let rim = (1.45 - d * scale).clamp(0., 1.);
    let opacity = (0.5 + d * scale).clamp(0., 1.);
    let highlight = 0.23 + 0.42 * (1. - (x + y * 0.6) / 300.).max(0.);
    let alpha = (((224. + rim * 31.) * opacity) as u32).max(1);
    (alpha << 24) | mix(color, 0xe1faff, rim * highlight)
}

// GDI writes zero alpha for painted text and pixel art. Restore it without
// losing the true translucent background, then premultiply for Windows.
pub(super) fn compose(c: u32) -> u32 {
    if c == 0 {
        return 0;
    }
    let a = c >> 24;
    if a == 0 || a == 255 {
        return c | 0xff000000;
    }
    let channel = |shift: u32| ((((c >> shift) & 255) * a + 127) / 255) << shift;
    (a << 24) | channel(0) | channel(8) | channel(16)
}

impl Paper<'_> {
    pub(super) unsafe fn backdrop(&self) {
        let scale = self.dpi as f32 / 96.;
        let height = self.height as f32 / scale;
        self.with_pixels(|pixels| {
            for (j, row) in pixels.chunks_exact_mut(self.width).enumerate() {
                let y = (j as f32 + 0.5) / scale;
                for (i, p) in row.iter_mut().enumerate() {
                    let x = (i as f32 + 0.5) / scale;
                    let d = distance(x, y, WIDTH as f32, height, 23.);
                    *p = edge(light(x, y), d, x, y, scale);
                }
            }
        });
    }

    pub(super) unsafe fn lens(&self, x: i32, y: i32, w: i32, h: i32, r: i32, tint: u32, hot: bool) {
        let scale = self.dpi as f32 / 96.;
        let l = self.px(x).max(0) as usize;
        let top = self.px(y).max(0) as usize;
        let end_x = (self.px(x + w) as usize).min(self.width);
        let end_y = (self.px(y + h) as usize).min(self.height);
        let (w, h) = (w as f32, h as f32);
        let r = (r as f32).min(w.min(h) * 0.5);
        let spot = (GLINT.with(Cell::get) * 24 + 12 - x) as f32;
        let contrast = state().settings.opaque();
        let bright = matches!(tint, MINT | 0xffd38a);
        self.with_pixels(|buf| {
            for j in top..end_y {
                let v = (j as f32 + 0.5) / scale - y as f32;
                let fy = v / h;
                for i in l..end_x {
                    let u = (i as f32 + 0.5) / scale - x as f32;
                    let d = distance(u, v, w, h, r);
                    if d * scale < -0.5 {
                        continue;
                    }
                    let out = &mut buf[j * self.width + i];
                    let fx = u / w;
                    let curvature = (1. - d / 9.).clamp(0., 1.).powi(2);
                    let bend = curvature * 32.;
                    let sample = light(
                        x as f32 + u + (fx - 0.5) * bend,
                        y as f32 + v + (fy - 0.5) * bend,
                    );
                    let base = mix(*out, sample, 0.18 + 0.48 * curvature);
                    let body = mix(base, tint, if bright { 0.92 } else { 0.48 });
                    let gloss = (1. - fy).powi(3) * 0.105
                        + 0.045 * (1. - fx)
                        + if hot {
                            0.065 + 0.16 * (1. - ((u - spot) / 40.).powi(2)).max(0.) * (1. - fy)
                        } else {
                            0.
                        };
                    let body = mix(body, WHITE, gloss);
                    let reflected = (1. - (fx * 0.65 + fy * 0.35) * 2.).abs();
                    let body = mix(body, 0xc1f5ff, curvature * (0.06 + 0.16 * reflected));
                    let rim = (1.8 - d * scale).clamp(0., 1.);
                    let color = mix(body, 0xf2ffff, rim * (0.20 + 0.62 * reflected.powi(2)));
                    let color = if contrast && !bright {
                        mix(if hot { 0x213c5a } else { 0x080c1c }, WHITE, rim)
                    } else {
                        color
                    };
                    let alpha = if bright || *out == 0 { 255u32 } else { 239u32 };
                    *out = (alpha << 24) | mix(*out, color, 0.5 + d * scale);
                }
            }
        });
    }
}

#[test]
fn layered_colors_are_premultiplied_and_corners_are_clear() {
    assert_eq!(compose(0), 0);
    assert_eq!(compose(0xffffff), 0xffffffff);
    assert_eq!(compose(0x804020ff), 0x80201080);
    assert_eq!(
        edge(WHITE, distance(0., 0., 336., 414., 23.), 0., 0., 1.),
        0
    );
    for scale in [1., 1.25, 1.5, 2.] {
        for i in 0..100 {
            let c = compose(edge(light(90., 80.), i as f32 / 10., 90., 80., scale));
            for shift in [0, 8, 16] {
                assert!((c >> shift) & 255 <= c >> 24);
            }
        }
    }
}
