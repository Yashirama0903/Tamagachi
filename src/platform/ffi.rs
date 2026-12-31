//! Win32 ABI surface for 64-bit Windows. No foreign pointers are retained by Rust.
#![allow(non_snake_case)]
use std::ffi::c_void;
pub type Handle = isize;
pub type Proc = unsafe extern "system" fn(Handle, u32, usize, isize) -> isize;

#[derive(Default, Copy, Clone, Debug, PartialEq)]
#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[derive(Default, Copy, Clone, Debug, PartialEq)]
#[repr(C)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
pub struct Monitor {
    pub size: u32,
    pub bounds: Rect,
    pub work: Rect,
    pub flags: u32,
}
#[repr(C)]
pub struct Class {
    pub style: u32,
    pub proc: Proc,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: *const u16,
    pub name: *const u16,
}
#[repr(C)]
pub struct Message {
    pub window: Handle,
    pub msg: u32,
    pub wp: usize,
    pub lp: isize,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}
#[repr(C)]
pub struct Notify {
    pub size: u32,
    pub window: Handle,
    pub id: u32,
    pub flags: u32,
    pub callback: u32,
    pub icon: Handle,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub version: u32,
    pub title: [u16; 64],
    pub info_flags: u32,
    pub guid: [u32; 4],
    pub balloon: Handle,
}
#[repr(C)]
pub struct Icon {
    pub icon: i32,
    pub x: u32,
    pub y: u32,
    pub mask: Handle,
    pub color: Handle,
}
#[repr(C)]
pub struct Dib {
    pub size: u32,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub depth: u16,
    pub rest: [u32; 6],
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> Handle;
    pub fn CreateMutexW(attr: *const c_void, owned: i32, name: *const u16) -> Handle;
    pub fn CreateEventW(
        attr: *const c_void,
        manual_reset: i32,
        initial: i32,
        name: *const u16,
    ) -> Handle;
    pub fn SetEvent(event: Handle) -> i32;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(h: Handle) -> i32;
}
#[link(name = "user32")]
extern "system" {
    pub fn SetProcessDpiAwarenessContext(ctx: Handle) -> i32;
    pub fn GetDpiForWindow(h: Handle) -> u32;
    pub fn GetDpiForSystem() -> u32;
    pub fn RegisterClassW(c: *const Class) -> u16;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        height: i32,
        parent: Handle,
        menu: Handle,
        instance: Handle,
        param: *const c_void,
    ) -> Handle;
    pub fn MsgWaitForMultipleObjectsEx(
        count: u32,
        objects: *const Handle,
        ms: u32,
        mask: u32,
        flags: u32,
    ) -> u32;
    pub fn PeekMessageW(m: *mut Message, h: Handle, min: u32, max: u32, remove: u32) -> i32;
    pub fn SetCursor(icon: Handle) -> Handle;
    pub fn LoadCursorW(instance: Handle, id: usize) -> Handle;
    pub fn DefWindowProcW(h: Handle, msg: u32, wp: usize, lp: isize) -> isize;
    pub fn DestroyWindow(h: Handle) -> i32;
    pub fn ShowWindow(h: Handle, cmd: i32) -> i32;
    pub fn SetWindowPos(
        h: Handle,
        after: Handle,
        x: i32,
        y: i32,
        w: i32,
        height: i32,
        flags: u32,
    ) -> i32;
    pub fn GetWindowRect(h: Handle, r: *mut Rect) -> i32;
    pub fn GetForegroundWindow() -> Handle;
    pub fn GetWindow(h: Handle, cmd: u32) -> Handle;
    pub fn FindWindowExW(
        parent: Handle,
        after: Handle,
        class: *const u16,
        name: *const u16,
    ) -> Handle;
    pub fn GetShellWindow() -> Handle;
    pub fn GetDesktopWindow() -> Handle;
    pub fn SetForegroundWindow(h: Handle) -> i32;
    pub fn PostMessageW(h: Handle, msg: u32, wp: usize, lp: isize) -> i32;
    pub fn GetMessageW(m: *mut Message, h: Handle, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(m: *const Message) -> i32;
    pub fn DispatchMessageW(m: *const Message) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn GetCursorPos(pt: *mut Point) -> i32;
    pub fn GetAsyncKeyState(key: i32) -> i16;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn SetTimer(h: Handle, id: usize, ms: u32, cb: usize) -> usize;
    pub fn KillTimer(h: Handle, id: usize) -> i32;
    pub fn MonitorFromPoint(p: Point, flags: u32) -> Handle;
    pub fn GetMonitorInfoW(h: Handle, info: *mut Monitor) -> i32;
    pub fn CreateIconIndirect(info: *const Icon) -> Handle;
    pub fn DestroyIcon(icon: Handle) -> i32;
    pub fn CreatePopupMenu() -> Handle;
    pub fn AppendMenuW(menu: Handle, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        h: Handle,
        r: *const Rect,
    ) -> u32;
    pub fn DestroyMenu(menu: Handle) -> i32;
    pub fn MessageBoxW(owner: Handle, body: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn UpdateLayeredWindow(
        h: Handle,
        dest: Handle,
        at: *const Point,
        size: *const Point,
        source: Handle,
        origin: *const Point,
        key: u32,
        blend: *const [u8; 4],
        flags: u32,
    ) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub fn CreateDIBSection(
        dc: Handle,
        header: *const Dib,
        usage: u32,
        bits: *mut *mut u32,
        section: Handle,
        offset: u32,
    ) -> Handle;
    pub fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> Handle;
    pub fn SelectObject(dc: Handle, obj: Handle) -> Handle;
    pub fn DeleteObject(obj: Handle) -> i32;
    pub fn DeleteDC(dc: Handle) -> i32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(action: u32, data: *mut Notify) -> i32;
}

#[test]
fn layouts_match_win64() {
    use std::mem::size_of;
    assert_eq!(size_of::<Message>(), 48);
    assert_eq!(size_of::<Class>(), 72);
    assert_eq!(size_of::<Notify>(), 976);
    assert_eq!(size_of::<Dib>(), 40);
    assert_eq!(size_of::<Monitor>(), 40);
    assert_eq!(size_of::<Icon>(), 32);
}
