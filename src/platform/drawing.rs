use super::ffi::*;
use crate::sprite::{scaled_pet, Pose};
use std::{mem::size_of, ptr::null_mut};

// A top-down 32-bit BGRA surface. Opaque colours and zeroes are already premultiplied.
struct Surface {
    dc: Handle,
    bitmap: Handle,
    previous: Handle,
    pixels: *mut u32,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
impl Surface {
    unsafe fn new(side: i32, pose: Pose) -> Option<Self> {
        let dc = CreateCompatibleDC(0);
        if dc == 0 {
            return None;
        }
        let header = Dib {
            size: size_of::<Dib>() as u32,
            width: side,
            height: -side,
            planes: 1,
            depth: 32,
            rest: [0; 6],
        };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &header, 0, &mut bits, 0, 0);
        if bitmap == 0 || bits.is_null() {
            DeleteObject(bitmap);
            DeleteDC(dc);
            return None;
        }
        let previous = SelectObject(dc, bitmap);
        if previous == 0 {
            DeleteObject(bitmap);
            DeleteDC(dc);
            return None;
        }
        scaled_pet(
            pose,
            side as usize,
            std::slice::from_raw_parts_mut(bits, (side * side) as usize),
            super::state().kind,
        );
        #[cfg(test)]
        if matches!(pose, Pose::Clock(..)) && side >= 80 {
            if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
                let bytes =
                    std::slice::from_raw_parts(bits.cast::<u8>(), (side * side * 4) as usize);
                std::fs::write(format!("{folder}/held-{side}x{side}.raw"), bytes).unwrap();
            }
        }
        Some(Self {
            dc,
            bitmap,
            previous,
            pixels: bits,
        })
    }
}
pub unsafe fn present(h: Handle, side: i32, pose: Pose, at: Point) -> bool {
    let Some(surface) = Surface::new(side, pose) else {
        return false;
    };
    UpdateLayeredWindow(
        h,
        0,
        &at,
        &Point { x: side, y: side },
        surface.dc,
        &Point::default(),
        0,
        &[0, 0, 255, 1],
        2,
    ) != 0
}
// A ring of comet sparks spins up in the hand, streams out during flight
// and opens into a short starburst on landing. No extra windows or timers.
pub unsafe fn ball(
    h: Handle,
    p: Point,
    d: i32,
    frame: u32,
    effect: u8,
    v: (f64, f64),
    court: Rect,
) {
    if effect == 0 {
        present(h, d, Pose::Ball, p);
        return;
    }
    let side = 3 * d;
    let Some(surface) = Surface::new(side, Pose::Ball) else {
        return;
    };
    let pixels = std::slice::from_raw_parts_mut(surface.pixels, (side * side) as usize);
    pixels.fill(0);
    let origin = Point {
        x: p.x - d,
        y: p.y - d,
    };
    let (_, icons) = super::desktop::snapshot(court);
    let mut dot = |x: i32, y: i32, r: i32, color: u32| {
        let (xx, yy) = (x + origin.x, y + origin.y);
        if xx - r < court.left
            || xx + r >= court.right
            || yy - r < court.top
            || yy + r >= court.bottom
            || icons.iter().any(|a| {
                xx + r >= a.left && xx - r < a.right && yy + r >= a.top && yy - r < a.bottom
            })
        {
            return;
        }
        for j in -r..=r {
            for i in -r..=r {
                if (i * i + j * j <= r * r || i == 0 || j == 0)
                    && (0..side).contains(&(x + i))
                    && (0..side).contains(&(y + j))
                {
                    pixels[((y + j) * side + x + i) as usize] = color;
                }
            }
        }
    };
    let t = frame as f64;
    let mid = side as f64 * 0.5;
    for i in 0..18 {
        let u = i as f64 / 18.;
        let angle = if effect == 2 {
            v.1.atan2(v.0) + std::f64::consts::PI + 0.28 * (i as f64 * 2.4 + t * 0.5).sin()
        } else {
            u * std::f64::consts::TAU + if effect == 1 { t * 0.042 } else { 0.2 }
        };
        let dist = d as f64
            * match effect {
                1 => 0.68 + 0.08 * (t * 0.12 + u * 12.).sin(),
                2 => 0.54 + 0.78 * u,
                _ => 0.63 + 0.07 * (t - 21.).clamp(0., 10.),
            };
        let (x, y) = (
            (mid + angle.cos() * dist) as i32,
            (mid + angle.sin() * dist) as i32,
        );
        let r = (d / 15).max(1);
        let color = match i % 3 {
            0 => 0xffffce4c,
            1 => 0xff72ede1,
            _ => 0xffffffff,
        };
        dot(x, y, if i % 3 == 0 { r } else { 1 }, color);
        if i % 5 == 0 {
            for k in -r * 2..=r * 2 {
                dot(x + k, y, 0, color);
                dot(x, y + k, 0, color);
            }
            dot(x, y, 1, 0xffffffff);
        }
    }
    let frame = crate::sprite::render(Pose::Ball, super::state().kind);
    let (sn, cs) = (if effect == 3 {
        0.
    } else if effect == 1 {
        t * 0.048
    } else {
        t * 0.38
    })
    .sin_cos();
    for y in 0..d {
        for x in 0..d {
            let a = (x as f64 + 0.5) * 48. / d as f64 - 24.;
            let b = (y as f64 + 0.5) * 48. / d as f64 - 24.;
            let i = (24. + a * cs + b * sn).round() as i32;
            let j = (24. + b * cs - a * sn).round() as i32;
            if (0..48).contains(&i) && (0..48).contains(&j) {
                pixels[((d + y) * side + d + x) as usize] = frame[j as usize][i as usize];
            }
        }
    }
    UpdateLayeredWindow(
        h,
        0,
        &origin,
        &Point { x: side, y: side },
        surface.dc,
        &Point::default(),
        0,
        &[0, 0, 255, 1],
        2,
    );
}
pub unsafe fn tray_icon() -> Handle {
    let Some(surface) = Surface::new(32, Pose::Idle) else {
        return 0;
    };
    SelectObject(surface.dc, surface.previous);
    let mask = CreateBitmap(32, 32, 1, 1, [0u8; 128].as_ptr().cast());
    if mask == 0 {
        return 0;
    }
    let icon = CreateIconIndirect(&Icon {
        icon: 1,
        x: 0,
        y: 0,
        mask,
        color: surface.bitmap,
    });
    DeleteObject(mask);
    icon
}
