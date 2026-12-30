//! Read only screen rectangles from Explorer. No file names, file access,
//! injected code or writes to the shell. Accessibility runs off the UI thread.
use super::*;
use std::sync::{Mutex, Once};
use std::time::Duration;

#[link(name = "user32")]
extern "system" {
    fn IsWindowVisible(h: Handle) -> i32;
}
pub(super) unsafe fn host() -> Handle {
    let view = wide("SHELLDLL_DefView");
    let shell = GetShellWindow();
    if shell != 0 && FindWindowExW(shell, 0, view.as_ptr(), null()) != 0 {
        return shell;
    }
    let mut w = 0;
    let worker = wide("WorkerW");
    for _ in 0..64 {
        w = FindWindowExW(0, w, worker.as_ptr(), null());
        if w == 0 || FindWindowExW(w, 0, view.as_ptr(), null()) != 0 {
            return w;
        }
    }
    0
}
fn exclude(work: &mut Rect, screen: Rect, bar: Rect) {
    let left = bar.left.max(screen.left);
    let right = bar.right.min(screen.right);
    let top = bar.top.max(screen.top);
    let bottom = bar.bottom.min(screen.bottom);
    if left >= right || top >= bottom {
        return;
    }
    if right - left >= (screen.right - screen.left) / 2
        && bottom - top < (screen.bottom - screen.top) / 3
    {
        if top - screen.top < screen.bottom - bottom {
            work.top = work.top.max(bottom)
        } else {
            work.bottom = work.bottom.min(top)
        }
    } else if bottom - top >= (screen.bottom - screen.top) / 2
        && right - left < (screen.right - screen.left) / 3
    {
        if left - screen.left < screen.right - right {
            work.left = work.left.max(right)
        } else {
            work.right = work.right.min(left)
        }
    }
}
fn padded(mut r: Rect, screen: Rect, dpi: u32) -> Rect {
    let gap = scale(9, dpi);
    // An auto-hidden taskbar may report only a 1-2 pixel strip. Leave
    // sufficient space for the expanded Windows 11 taskbar on its edge.
    let reserve = scale(52, dpi);
    let mut found = false;
    for (edge, bound, sign) in [
        (&mut r.left, screen.left, 1),
        (&mut r.right, screen.right, -1),
        (&mut r.top, screen.top, 1),
        (&mut r.bottom, screen.bottom, -1),
    ] {
        let taken = (*edge - bound) * sign;
        if taken > 0 {
            found = true;
            if taken < reserve {
                *edge = bound + sign * reserve
            }
        }
        *edge += sign * gap;
    }
    if !found {
        r.bottom -= reserve
    }
    r
}
pub(super) unsafe fn work(m: &Monitor, dpi: u32) -> Rect {
    let mut r = m.work;
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let name = wide(class);
        let mut bar = 0;
        for _ in 0..32 {
            bar = FindWindowExW(0, bar, name.as_ptr(), null());
            if bar == 0 {
                break;
            }
            let mut t = Rect::default();
            if GetWindowRect(bar, &mut t) != 0 {
                exclude(&mut r, m.bounds, t)
            }
        }
    }
    padded(r, m.bounds, dpi)
}

// MSAA IAccessible, OBJID_CLIENT on the desktop's actual list view.
// Win64 VARIANT contains the 8-byte type header and a 16-byte union.
#[repr(C)]
struct Child {
    tag: u64,
    value: i64,
    extra: u64,
}
#[repr(C)]
struct Accessible {
    methods: *const Methods,
}
#[repr(C)]
struct Methods {
    unknown: [usize; 2],
    release: unsafe extern "system" fn(*mut Accessible) -> u32,
    dispatch_and_parent: [usize; 5],
    count: unsafe extern "system" fn(*mut Accessible, *mut i32) -> i32,
    properties: [usize; 13],
    location: unsafe extern "system" fn(
        *mut Accessible,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut i32,
        Child,
    ) -> i32,
}
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(name: *const u16, file: isize, flags: u32) -> isize;
    fn GetProcAddress(lib: isize, name: *const std::ffi::c_char) -> *const std::ffi::c_void;
}
type FromWindow = unsafe extern "system" fn(Handle, u32, *const u32, *mut *mut Accessible) -> i32;
unsafe fn oleacc() -> Option<FromWindow> {
    static ENTRY: std::sync::OnceLock<Option<FromWindow>> = std::sync::OnceLock::new();
    *ENTRY.get_or_init(|| {
        let lib = LoadLibraryExW(wide("oleacc.dll").as_ptr(), 0, 0x800);
        if lib == 0 {
            return None;
        }
        let p = GetProcAddress(lib, c"AccessibleObjectFromWindow".as_ptr());
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*const std::ffi::c_void, FromWindow>(
                p,
            ))
        }
    })
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: usize, mode: u32) -> i32;
    fn CoUninitialize();
}
unsafe fn scan() -> Option<Vec<Rect>> {
    let root = host();
    #[cfg(test)]
    println!("Icon host available {}", root != 0);
    if root == 0 {
        return None;
    }
    let view = FindWindowExW(root, 0, wide("SHELLDLL_DefView").as_ptr(), null());
    if view == 0 {
        return None;
    }
    let list = FindWindowExW(view, 0, wide("SysListView32").as_ptr(), null());
    #[cfg(test)]
    println!("Desktop list present {}", list != 0);
    if list == 0 {
        return None;
    }
    if IsWindowVisible(list) == 0 {
        return Some(Vec::new());
    }
    rectangles(list)
}
unsafe fn rectangles(list: Handle) -> Option<Vec<Rect>> {
    // {618736E0-3C3D-11CF-810C-00AA00389B71}
    let iid = [0x618736e0u32, 0x11cf3c3d, 0xaa000c81, 0x719b3800];
    let mut a = std::ptr::null_mut();
    let hr = oleacc()?(list, 0xfffffffc, iid.as_ptr(), &mut a);
    #[cfg(test)]
    println!("MSAA result {hr:x}");
    if hr != 0 || a.is_null() {
        return None;
    }
    let v = &*(*a).methods;
    let mut n = 0;
    let result = if (v.count)(a, &mut n) == 0 {
        collect_icons(n, |id| {
            let (mut x, mut y, mut w, mut h) = (0, 0, 0, 0);
            let child = Child {
                tag: 3,
                value: id as i64,
                extra: 0,
            };
            ((v.location)(a, &mut x, &mut y, &mut w, &mut h, child) == 0).then_some((x, y, w, h))
        })
    } else {
        None
    };
    #[cfg(test)]
    println!("Count {n} accessible {:?}", result.as_ref().map(Vec::len));
    (v.release)(a);
    result
}

// Explorer can expose virtual children or lose one item during a scan.
// Keep usable geometry, but do not mistake a failed scan for an empty desktop.
fn collect_icons(
    n: i32,
    mut locate: impl FnMut(i32) -> Option<(i32, i32, i32, i32)>,
) -> Option<Vec<Rect>> {
    if !(0..=10000).contains(&n) {
        return None;
    }
    let mut result = Vec::with_capacity(n as usize);
    for id in 1..=n {
        let Some((x, y, w, h)) = locate(id) else {
            continue;
        };
        if !(1..=4096).contains(&w)
            || !(1..=4096).contains(&h)
            || x.unsigned_abs() > 1_000_000
            || y.unsigned_abs() > 1_000_000
        {
            continue;
        }
        result.push(Rect {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        });
    }
    (n == 0 || !result.is_empty()).then_some(result)
}

#[test]
fn mixed_accessibility_results_preserve_valid_icons() {
    let icons = collect_icons(5, |i| match i {
        1 => Some((-130, 0, 50, 60)),
        2 => None,
        3 => Some((20, 20, 0, 30)),
        4 => Some((i32::MAX, 0, 100, 100)),
        _ => Some((80, 40, 60, 60)),
    })
    .unwrap();
    assert_eq!(icons.len(), 2);
    assert_eq!((icons[0].right, icons[1].bottom), (-80, 100));
    assert_eq!(collect_icons(0, |_| None), Some(vec![]));
    assert_eq!(collect_icons(3, |_| None), None);
    assert_eq!(collect_icons(10001, |_| unreachable!()), None);
}

static ICON_VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static ICONS: Mutex<(u64, Option<Vec<Rect>>)> = Mutex::new((0, None));
pub(super) fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = std::thread::Builder::new()
            .name("Desktop geometry".into())
            .spawn(|| unsafe {
                if CoInitializeEx(0, 2) < 0 {
                    return;
                }
                loop {
                    if let Some(items) = scan() {
                        let Ok(mut cache) = ICONS.lock() else { break };
                        if cache.1.as_ref() != Some(&items) {
                            cache.0 = cache.0.wrapping_add(1);
                            ICON_VERSION.store(cache.0, std::sync::atomic::Ordering::Relaxed);
                            cache.1 = Some(items);
                        }
                    }
                    std::thread::sleep(Duration::from_secs(3));
                }
                CoUninitialize();
            });
    });
}
pub(super) fn snapshot(work: Rect) -> (u64, Vec<Rect>) {
    let (n, mut icons) = icon_snapshot(work);
    if let Some(r) = biome::bounds() {
        icons.push(r);
    }
    (n.wrapping_add(biome::revision()), icons)
}
fn icon_snapshot(work: Rect) -> (u64, Vec<Rect>) {
    if let Ok(cache) = ICONS.lock() {
        if let Some(v) = cache.1.as_ref() {
            return (cache.0, v.clone());
        }
    }
    // On restricted desktops keep the common left-side icon columns clear.
    let width = (work.right - work.left) / 4;
    (
        0,
        vec![Rect {
            right: work.left + width,
            ..work
        }],
    )
}
// Exclude the reserved fallback strip and the biome from things to inspect.
pub(super) fn real_icons() -> Vec<Rect> {
    ICONS
        .lock()
        .ok()
        .and_then(|v| v.1.clone())
        .unwrap_or_default()
}
pub(super) fn version() -> u64 {
    ICON_VERSION
        .load(std::sync::atomic::Ordering::Relaxed)
        .wrapping_add(biome::revision())
}
#[test]
fn taskbar_clearance() {
    let s = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1080,
    };
    for t in [1018, 1078, 1080] {
        let mut r = s;
        exclude(&mut r, s, Rect { top: t, ..s });
        let safe = padded(r, s, 120);
        assert!(safe.bottom < 1018);
        for side in [45, 80, 120, 180] {
            assert!(clamp(Point { x: 1150, y: 1080 }, safe, side).y + side < 1018)
        }
    }
    let mut left = s;
    exclude(&mut left, s, Rect { right: 65, ..s });
    assert!(padded(left, s, 120).left > 65);
}
#[test]
#[ignore = "requires a Windows desktop shell"]
fn inspect_icon_rectangles() {
    unsafe {
        assert!(CoInitializeEx(0, 2) >= 0);
        let result = scan();
        CoUninitialize();
        println!(
            "Accessible desktop rectangles: {:?}",
            result.as_ref().map(Vec::len)
        );
        assert!(result.is_some());
    }
}

#[test]
#[ignore = "requires an interactive desktop"]
fn sample_icons() {
    #[link(name = "comctl32")]
    extern "system" {
        fn InitCommonControls();
    }
    #[link(name = "user32")]
    extern "system" {
        fn SendMessageW(hwnd: Handle, msg: u32, w: usize, l: isize) -> isize;
    }
    unsafe {
        assert!(CoInitializeEx(0, 2) >= 0);
        InitCommonControls();
        let list = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            wide("SysListView32").as_ptr(),
            wide("Pet path test").as_ptr(),
            0x80000000,
            0,
            0,
            500,
            400,
            0,
            0,
            GetModuleHandleW(null()),
            null(),
        );
        assert_ne!(list, 0);
        let label = wide("Example");
        for i in 0..3 {
            let mut item = [0usize; 16];
            item[0] = 1 | (i << 32);
            item[3] = label.as_ptr() as usize;
            assert_eq!(
                SendMessageW(list, 0x104d, 0, item.as_ptr() as isize),
                i as isize
            );
        }
        let areas = rectangles(list);
        DestroyWindow(list);
        CoUninitialize();
        let icons = areas.unwrap();
        assert_eq!(icons.len(), 3);
        let r = *icons.iter().max_by_key(|r| r.right).unwrap();
        let mut at = Point {
            x: r.right + 150,
            y: (r.top + r.bottom) / 2 - 48,
        };
        let area = Rect {
            left: r.left - 500,
            top: r.top - 500,
            bottom: r.bottom + 500,
            right: r.right + 500,
        };
        let version = ICON_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        *ICONS.lock().unwrap() = (version, Some(icons));
        let visit = behavior::nearby_icon(at, 96, area).unwrap();
        let mut peek = false;
        for i in 0..20 {
            let (p, pose) = visit.step(
                at,
                96,
                area,
                Point {
                    x: r.right + 600,
                    y: r.top,
                },
                i,
                0,
            );
            assert!(route::clear(at, p, area, 96));
            assert!(p.x > r.right);
            at = p;
            if pose == Pose::Act(Trick::Peek, 0, false) {
                peek = true;
                break;
            }
        }
        assert!(peek);
        assert_eq!(at.x, r.right + 10);
        // Start level with the top of the icon, leaving room for takeoff.
        at.y = r.top - 106;
        let hop = behavior::jump(at, 96, area, false).unwrap();
        for i in 0..parkour::FRAMES {
            let (p, pose) = hop.step(
                at,
                96,
                area,
                Point {
                    x: area.right,
                    y: area.bottom,
                },
                i,
                0,
            );
            assert!(route::clear(at, p, area, 96));
            if i + 1 == parkour::FRAMES {
                assert_eq!(pose, Pose::Act(Trick::Balance, 0, false));
            }
            at = p;
        }
        assert_eq!(at.y + 96, r.top - 10);
        assert_eq!(at.x, r.left + (r.right - r.left - 96) / 2);
        let version = ICON_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
        *ICONS.lock().unwrap() = (version, None);
    }
}
