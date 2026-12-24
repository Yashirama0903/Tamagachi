use super::*;
#[link(name = "user32")]
extern "system" {
    fn WindowFromPoint(p: Point) -> Handle;
    fn GetWindowLongW(h: Handle, index: i32) -> i32;
    fn IsWindowVisible(h: Handle) -> i32;
    fn IsWindow(h: Handle) -> i32;
}
#[test]
fn negative_coordinates_and_small_work_area() {
    let r = Rect {
        left: -1920,
        top: -300,
        right: 0,
        bottom: 740,
    };
    assert_eq!(
        clamp(Point { x: 30, y: -700 }, r, 144),
        Point { x: -144, y: -300 }
    );
    assert_eq!(
        clamp(Point { x: -700, y: 800 }, r, 144),
        Point { x: -700, y: 596 }
    );
    assert_eq!(
        clamp(Point::default(), r, 2000),
        Point { x: -1920, y: -300 }
    );
    assert_eq!(scale(144, 144), 216);
}
#[test]
#[ignore = "needs an interactive Windows desktop"]
fn live_overlay() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let before = GetForegroundWindow();
        let h = open().unwrap();
        let styles = GetWindowLongW(h, -20) as u32;
        assert_eq!(styles & 0x08080088, 0x08080088);
        assert_ne!(GetForegroundWindow(), h);
        println!(
            "Focus unchanged at startup: {}",
            before == GetForegroundWindow()
        );
        let shell = GetShellWindow() != 0;
        println!(
            "Desktop shell present: {shell}, tray registered: {}",
            state().tray
        );
        let p = pos(h);
        let face = center(p, state().side);
        assert_eq!(WindowFromPoint(face), h, "visible face");
        assert_ne!(WindowFromPoint(p), h, "clear corner");
        assert_ne!(
            WindowFromPoint(Point {
                x: p.x + state().side - 1,
                y: p.y + 1
            }),
            h
        );
        grab(h, face);
        assert_eq!(state().pose, Pose::Picked);
        drag_to(
            h,
            Point {
                x: face.x - 61,
                y: face.y - 40,
            },
        );
        drop_pet(h);
        assert_eq!(
            pos(h),
            Point {
                x: p.x - 61,
                y: p.y - 40
            }
        );
        assert_eq!(state().pose, Pose::Idle);
        grab(h, face);
        drop_pet(h);
        assert_eq!(state().pose, Pose::Happy);
        window(h, WM_TIMER, ANIMATE, 0);
        assert_eq!(state().pose, Pose::Idle);
        command(h, 2);
        assert!(state().paused);
        command(h, 1);
        if state().tray {
            assert_eq!(IsWindowVisible(h), 0);
        } else {
            assert_ne!(
                IsWindowVisible(h),
                0,
                "keep visible when tray is unavailable"
            );
        }
        command(h, 1);
        assert_ne!(IsWindowVisible(h), 0);
        for id in 4..=6 {
            command(h, id);
            assert_eq!(
                state().side,
                scale(SIZES[(id - 4) as usize], GetDpiForWindow(h))
            )
        }
        command(h, 5);
        command(h, 3);
        assert_eq!(pos(h), p);
        command(h, 7);
        assert_eq!(IsWindow(h), 0);
    }
}

// Run separately because Windows can deny notification area access in a sandbox.
#[test]
#[ignore = "requires permission to add an Explorer notification icon"]
fn desktop_tray() {
    unsafe {
        let h = open().unwrap();
        let registered = state().tray;
        if registered {
            window(h, TRAY, 1, UP as isize);
            assert_eq!(IsWindowVisible(h), 0);
            window(h, TRAY, 1, UP as isize);
            assert_ne!(IsWindowVisible(h), 0);
        }
        command(h, 7);
        assert!(registered, "Shell did not accept tray icon");
    }
}
