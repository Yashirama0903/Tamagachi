use super::ffi::*;
use crate::sprite::{scaled_pet_styled, Pose};
use std::{mem::size_of, ptr::null_mut};

// A top-down 32-bit BGRA surface. Opaque colours and zeroes are already premultiplied.
struct Surface {
    dc: Handle,
    bitmap: Handle,
    previous: Handle,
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
        let s = super::state();
        let seed = s.profile.map_or(0, |p| p.seed);
        scaled_pet_styled(
            pose,
            side as usize,
            std::slice::from_raw_parts_mut(bits, (side * side) as usize),
            s.kind,
            seed,
            s.sparkle,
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
        })
    }
}
use std::cell::RefCell;

struct CachedSurface {
    side: i32,
    dc: Handle,
    bitmap: Handle,
    previous: Handle,
    bits: *mut u32,
}
impl Drop for CachedSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
impl CachedSurface {
    unsafe fn ensure(&mut self, side: i32) -> bool {
        if self.side == side && self.dc != 0 && !self.bits.is_null() {
            return true;
        }
        if self.dc != 0 {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
            self.dc = 0;
            self.bitmap = 0;
            self.previous = 0;
            self.bits = null_mut();
            self.side = 0;
        }
        let dc = CreateCompatibleDC(0);
        if dc == 0 {
            return false;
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
            return false;
        }
        let previous = SelectObject(dc, bitmap);
        if previous == 0 {
            DeleteObject(bitmap);
            DeleteDC(dc);
            return false;
        }
        self.side = side;
        self.dc = dc;
        self.bitmap = bitmap;
        self.previous = previous;
        self.bits = bits;
        true
    }
}
thread_local! {
    static PET_SURFACE: RefCell<CachedSurface> = const {
        RefCell::new(CachedSurface {
            side: 0,
            dc: 0,
            bitmap: 0,
            previous: 0,
            bits: null_mut(),
        })
    };
    static BALL_SURFACE: RefCell<CachedSurface> = const {
        RefCell::new(CachedSurface {
            side: 0,
            dc: 0,
            bitmap: 0,
            previous: 0,
            bits: null_mut(),
        })
    };
}

pub unsafe fn present(h: Handle, side: i32, pose: Pose, at: Point) -> bool {
    let s = super::state();
    present_as(h, side, pose, at, s.kind, s.sparkle)
}

pub unsafe fn present_as(
    h: Handle,
    side: i32,
    pose: Pose,
    at: Point,
    kind: crate::sprite::Species,
    sparkle: u8,
) -> bool {
    let seed = super::state().profile.map_or(0, |p| p.seed);
    let slot = if matches!(pose, Pose::Ball | Pose::BallRoll(_)) {
        &BALL_SURFACE
    } else {
        &PET_SURFACE
    };
    slot.with(|cell| {
        let Ok(mut surf) = cell.try_borrow_mut() else {
            return false;
        };
        if !surf.ensure(side) {
            return false;
        }
        let slice = std::slice::from_raw_parts_mut(surf.bits, (side * side) as usize);
        scaled_pet_styled(pose, side as usize, slice, kind, seed, sparkle);
        #[cfg(test)]
        if matches!(pose, Pose::Clock(..)) && side >= 80 {
            if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
                let bytes =
                    std::slice::from_raw_parts(surf.bits.cast::<u8>(), (side * side * 4) as usize);
                std::fs::write(format!("{folder}/held-{side}x{side}.raw"), bytes).unwrap();
            }
        }
        UpdateLayeredWindow(
            h,
            0,
            &at,
            &Point { x: side, y: side },
            surf.dc,
            &Point::default(),
            0,
            &[0, 0, 255, 1],
            2,
        ) != 0
    })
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

// Explicit WM_NCHITTEST for shells that treat a layered window as a full rectangle.
// Match the pixel-center sampling in scaled_pet_styled, including negative monitors.
pub(super) unsafe fn hit_test(
    h: Handle,
    lp: isize,
    side: i32,
    pose: Pose,
    kind: crate::sprite::Species,
    sparkle: u8,
) -> isize {
    let at = super::pos(h);
    let x = lp as i16 as i32 - at.x;
    let y = (lp >> 16) as i16 as i32 - at.y;
    let seed = super::state().profile.map_or(0, |p| p.seed);
    if opaque(x, y, side, pose, kind, seed, sparkle) {
        1
    } else {
        -1
    } // HTCLIENT or HTTRANSPARENT
}
fn opaque(
    x: i32,
    y: i32,
    side: i32,
    pose: Pose,
    kind: crate::sprite::Species,
    seed: u32,
    sparkle: u8,
) -> bool {
    if !(0..side).contains(&x) || !(0..side).contains(&y) {
        return false;
    }
    let sample = |n: i32| (2 * n + 1) as usize * crate::sprite::SIDE / (2 * side) as usize;
    crate::sprite::with_cached_styled(pose, kind, seed, sparkle, |frame| {
        frame[sample(y)][sample(x)] >> 24 != 0
    })
}

#[test]
fn pointer_mask_tracks_rendered_pixels() {
    for k in crate::sprite::Species::ALL {
        for n in [64, 117, 144] {
            let mut pixels = vec![0; n * n];
            let pose = Pose::Trot(3, true);
            scaled_pet_styled(pose, n, &mut pixels, k, 23, 2);
            for (i, pixel) in pixels.iter().enumerate() {
                assert_eq!(
                    opaque((i % n) as i32, (i / n) as i32, n as i32, pose, k, 23, 2),
                    pixel >> 24 != 0
                );
            }
            assert!(!opaque(-1, 0, n as i32, pose, k, 23, 2));
        }
    }
}
