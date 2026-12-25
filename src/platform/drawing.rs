use super::ffi::*;
use crate::sprite::{scaled_pet, Pose};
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
