//! Read-only check for the running pet's notification icon on the interactive desktop.
#![windows_subsystem = "windows"]
use std::mem::size_of;
#[repr(C)]
struct Identifier {
    size: u32,
    window: isize,
    id: u32,
    guid: [u32; 4],
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconGetRect(icon: *const Identifier, rect: *mut [i32; 4]) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn MessageBoxW(owner: isize, body: *const u16, title: *const u16, flags: u32) -> i32;
}
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
fn main() {
    unsafe {
        let window = FindWindowW(
            wide("Tamagachi.Pip.Overlay.v1").as_ptr(),
            wide("Tamagachi").as_ptr(),
        );
        let info = Identifier {
            size: size_of::<Identifier>() as u32,
            window,
            id: 1,
            guid: [0; 4],
        };
        let mut rect = [0; 4];
        let result = if window == 0 {
            String::from("Open Tamagachi first, then run this check again.")
        } else {
            let code = Shell_NotifyIconGetRect(&info, &mut rect);
            if code >= 0 {
                format!("Windows found Pip's notification icon.\nTray location in pixels: {rect:?}\n\nIf you don't see Pip by the clock, open the hidden icons arrow.")
            } else {
                format!("Pip is running. Windows could not locate the notification icon ({code:#010x}). Right-click Pip for controls.")
            }
        };
        MessageBoxW(
            0,
            wide(&result).as_ptr(),
            wide("Tamagachi tray check").as_ptr(),
            0x40040,
        );
    }
}
