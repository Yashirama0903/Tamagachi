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
        assert_eq!(styles & 0x08080088, 0x08080080);
        assert_eq!(SIZES, [64, 96, 144]);
        command(h, 15);
        assert_ne!(GetWindowLongW(h, -20) & 8, 0);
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
        assert!(state().panel_open);
        let card = state().panel;
        let pt = pos(card);
        assert_ne!(card, 0);
        assert_eq!(
            WindowFromPoint(Point {
                x: pt.x + 28,
                y: pt.y + 30
            }),
            card
        );
        let click = |x, y| {
            let dpi = GetDpiForWindow(h);
            panel::proc(
                card,
                UP,
                0,
                ((scale(y, dpi) << 16) | scale(x, dpi)) as isize,
            );
        };
        click(50, 220);
        assert_eq!(state().care.full, 79);
        assert_eq!(state().pose, Pose::Eat(0, false));
        for _ in 0..9 {
            animate(h)
        }
        click(125, 220);
        assert_eq!(state().care.full, 91);
        assert_eq!(state().pose, Pose::Eat(0, true));
        click(211, 220);
        assert!(state().game.is_some());
        assert_ne!(state().ball, 0);
        fetch::simulate(h);
        assert_eq!(state().care.energy, 77);
        assert!(!state().panel_open);
        command(h, 24);
        assert!(state().game.is_none());
        click(282, 220);
        assert_eq!(state().pose, Pose::Nap(0));
        assert_eq!(state().care.energy, 100);
        let pip = state().care;
        click(214, 30);
        assert!(state().picker);
        for i in 1..6 {
            click(64 + (i % 3) * 104, 110 + (i / 3) * 98);
            assert_eq!(state().kind, Species::ALL[i as usize]);
            assert_eq!(state().care.full, 45);
            click(50, 220);
            assert_eq!(state().care.full, 79);
            click(214, 30);
        }
        click(64, 110);
        assert_eq!(state().kind, Species::RedPanda);
        assert_eq!(state().care, pip);
        click(300, 30);
        assert!(!state().panel_open);
        let bond = state().care.bond;
        for n in 0..8 {
            rub(
                h,
                if n % 2 == 0 {
                    20
                } else {
                    state().side as isize / 2
                },
            );
        }
        assert_eq!(state().care.bond, bond + 2);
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
        edit(|s| {
            s.rest_until = None;
            s.forward = false;
        });
        if state().paused {
            command(h, 2);
        }
        let start = pos(h);
        pose(h, Pose::Trot(0, false));
        animate(h);
        if (cursor().x - center(start, state().side).x).abs() > state().side {
            assert!(pos(h).x < start.x);
        }
        command(h, 15);
        assert_eq!(GetWindowLongW(h, -20) & 8, 0);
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
            command(h, 1);
            assert_eq!(IsWindowVisible(h), 0);
            command(h, 1);
            assert_ne!(IsWindowVisible(h), 0);
        }
        command(h, 7);
        assert!(registered, "Shell did not accept tray icon");
    }
}
