use super::*;
#[link(name = "user32")]
extern "system" {
    fn UnregisterClassW(class: *const u16, instance: Handle) -> i32;
    fn GetMenuStringW(menu: Handle, item: u32, text: *mut u16, size: i32, flags: u32) -> i32;
    fn GetMenuState(menu: Handle, id: u32, flags: u32) -> u32;
    fn WindowFromPoint(p: Point) -> Handle;
    fn GetWindowLongW(h: Handle, index: i32) -> i32;
    fn IsWindowVisible(h: Handle) -> i32;
    fn IsWindow(h: Handle) -> i32;
}
#[test]
fn layer_menu_tracks_current_visibility() {
    unsafe {
        for (on_top, hidden, expected) in [
            (false, false, "Bring pets to front"),
            (true, false, "Send pets to back"),
            (true, true, "Bring pets to front"),
        ] {
            let s = State {
                on_top,
                hidden,
                profile: Some(Profile::new(Species::Dog, Care::default())),
                ..State::default()
            };
            let popup = build_menu(s);
            let mut label = [0u16; 64];
            let len = GetMenuStringW(popup, 0, label.as_mut_ptr(), 64, 0x400);
            assert_eq!(
                String::from_utf16_lossy(&label[..len as usize]).replace('&', ""),
                expected
            );
            assert_eq!(GetMenuState(popup, PET_LAYER, 0), 0);
            assert_eq!(
                GetMenuState(popup, KEEP_ABOVE, 0),
                if on_top { 8 } else { 0 }
            );
            for command in [85, 86, 87, 90, 91, 92, 93, 110, 111, 112, 113] {
                assert_ne!(GetMenuState(popup, command, 0), u32::MAX);
            }
            DestroyMenu(popup);
        }
    }
}

unsafe fn check_layer(h: Handle, above: bool) {
    let styles = GetWindowLongW(h, -20) as u32;
    assert_eq!(styles & WS_EX_TOPMOST != 0, above);
    assert_ne!(styles & WS_EX_NOACTIVATE, 0);
    assert_ne!(IsWindowVisible(h), 0);
}

// Called by the native overlay test while all six real windows are present.
pub(super) unsafe fn check_group(handles: &[Handle]) {
    let owner = state().owner;
    assert_eq!(handles.len(), 6);
    assert!(!state().on_top);
    let locations = handles.iter().map(|&h| pos(h)).collect::<Vec<_>>();
    let fg = GetForegroundWindow();
    let original = state().care;
    // Exercise the same event wait as a second launch without signaling a
    // running player's copy. Drain any already queued messages first.
    let signal = CreateEventW(null(), 0, 0, null());
    assert_ne!(signal, 0);
    assert_ne!(SetEvent(signal), 0);
    let mut event = signal;
    let mut m: Message = zeroed();
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        assert!(std::time::Instant::now() < limit);
        assert!(next_message(owner, &mut event, &mut m));
        DispatchMessageW(&m);
        if m.msg == REVEAL && m.window == owner {
            break;
        }
    }
    CloseHandle(signal);
    assert!(state().panel_open);
    let dpi = GetDpiForWindow(owner);
    let click_layer = || {
        panel::proc(
            state().panel,
            UP,
            0,
            ((scale(335, dpi) << 16) | scale(176, dpi)) as isize,
        );
    };
    click_layer();
    assert!(state().on_top && state().panel_open);
    for &h in handles {
        check_layer(h, true);
    }
    assert_eq!(GetForegroundWindow(), fg);
    click_layer();
    assert!(!state().on_top && !state().panel_open);
    for (i, &h) in handles.iter().enumerate() {
        check_layer(h, false);
        assert_eq!(pos(h), locations[i]);
    }
    assert_eq!(state().care, original);
    // Simulate a working tray for hide, even on restricted desktops.
    let tray = state().tray;
    edit(|s| s.tray = true);
    show(owner, false);
    edit(|s| s.tray = tray);
    for &h in handles {
        assert_eq!(IsWindowVisible(h), 0);
    }
    command(owner, PET_LAYER);
    for &h in handles {
        check_layer(h, true);
    }
    command(owner, KEEP_ABOVE);
    for &h in handles {
        check_layer(h, false);
    }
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
        let database = crate::save::path().unwrap();
        assert!(!database.exists());
        let before = GetForegroundWindow();
        let h = open().unwrap();
        assert_ne!(GetForegroundWindow(), h);
        assert_ne!(GetForegroundWindow(), state().panel);
        println!(
            "Focus unchanged at startup: {}",
            before == GetForegroundWindow()
        );
        assert!(state().profile.is_none() && state().picker);
        assert_ne!(IsWindowVisible(state().panel), 0);
        assert_eq!(IsWindowVisible(h), 0);
        let click = |x, y| {
            let dpi = GetDpiForWindow(h);
            panel::proc(
                state().panel,
                UP,
                0,
                ((scale(y, dpi) << 16) | scale(x, dpi)) as isize,
            );
        };
        command(h, 10);
        assert_eq!(state().care.full, 45);
        click(162, 104);
        assert_eq!(state().detail, Some(Species::Dragon));
        click(224, 30);
        assert!(state().profile.is_none());
        click(51, 103);
        click(175, 130);
        assert_eq!(names::label(Species::RedPanda), "Scout");
        click(180, 246);
        assert_eq!(state().profile.unwrap().main, Species::RedPanda);
        click(304, 23);
        let popup = build_menu(state());
        for id in [10, 11, 12, 13, 24, 25, 80, 81, 82, 83, 84] {
            assert_eq!(GetMenuState(popup, id, 0), 0);
        }
        assert_eq!(GetMenuState(popup, 70, 0), u32::MAX);
        assert_eq!(GetMenuState(popup, 86, 0), 0);
        DestroyMenu(popup);
        let home = pos(h);
        // Move the hit test away from the notification corner. Windows
        // system popups can cover even topmost application windows there.
        let work = monitor(home).work;
        let initial = route::safe(
            Point {
                x: work.left + (work.right - work.left) * 2 / 3,
                y: work.top + (work.bottom - work.top) / 2,
            },
            work,
            state().side,
        );
        SetWindowPos(h, 0, initial.x, initial.y, 0, 0, MOVE_ONLY);
        let front = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            wide("BUTTON").as_ptr(),
            wide("Tamagachi layer test").as_ptr(),
            0x80000000,
            initial.x,
            initial.y,
            state().side,
            state().side,
            0,
            0,
            GetModuleHandleW(null()),
            null(),
        );
        assert_ne!(front, 0);
        ShowWindow(front, SW_SHOWNOACTIVATE);
        layer(h);
        let mut below = front;
        for _ in 0..4096 {
            below = GetWindow(below, 2);
            if below == h || below == 0 {
                break;
            }
        }
        let top = WindowFromPoint(center(initial, state().side));
        println!("Test window {front}, hit {top}, pet {h}, lower neighbour {below}");
        assert_ne!(top, h);
        assert_eq!(below, h, "pet stays behind the test app");
        let fg = GetForegroundWindow();
        command(h, PET_LAYER);
        assert_eq!(WindowFromPoint(center(initial, state().side)), h);
        assert_eq!(GetForegroundWindow(), fg);
        command(h, PET_LAYER);
        assert_ne!(WindowFromPoint(center(initial, state().side)), h);
        DestroyWindow(front);
        let styles = GetWindowLongW(h, -20) as u32;
        assert_eq!(styles & 0x08080088, 0x08080080);
        assert_eq!(SIZES, [64, 96, 144]);
        command(h, 15);
        assert_ne!(GetWindowLongW(h, -20) & 8, 0);
        if before != 0 {
            assert_ne!(GetForegroundWindow(), h, "pet did not retain dialog focus");
        }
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
        click(50, 266);
        assert_eq!(state().care.full, 79);
        assert_eq!(state().pose, Pose::Eat(0, false));
        for _ in 0..9 {
            animate(h)
        }
        click(125, 266);
        assert_eq!(state().care.full, 91);
        assert_eq!(state().pose, Pose::Eat(0, true));
        click(211, 266);
        assert!(state().game.is_some());
        assert_ne!(state().ball, 0);
        command(h, PET_LAYER);
        assert!(state().game.is_some());
        check_layer(h, true);
        command(h, PET_LAYER);
        fetch::simulate(h);
        assert_eq!(state().care.energy, 77);
        assert!(!state().panel_open);
        command(h, 24);
        assert!(state().game.is_none());
        click(282, 266);
        assert_eq!(state().pose, Pose::Nap(0));
        assert_eq!(state().care.energy, 100);
        click(121, 79);
        assert!(state().picker);
        click(162, 104);
        click(149, 244);
        command(h, 26);
        assert_eq!(state().kind, Species::RedPanda);
        assert!(state().picker);
        click(224, 30);
        click(224, 30);
        for _ in 0..4 {
            act(h, Action::Fetch);
        }
        let pip = state().care;
        assert_eq!(crate::save::profile(&database).unwrap(), state().profile);
        click(121, 79);
        click(160, 108);
        click(150, 245);
        assert_eq!(state().kind, Species::Dragon);
        assert_eq!(state().profile.unwrap().main, Species::RedPanda);
        assert_eq!(state().care.full, 45);
        click(50, 266);
        click(121, 79);
        click(64, 110);
        click(156, 245);
        click(46, 79);
        assert_eq!(state().detail, Some(Species::RedPanda));
        click(156, 245);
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
        assert_eq!(state().care.bond, bond + 4);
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
        assert_eq!(pos(h), home);
        edit(|s| {
            s.rest_until = None;
            s.walk = 0;
        });
        if state().paused {
            command(h, 2);
        }
        let start = pos(h);
        command(h, 24);
        click(63, 335);
        assert!(matches!(state().pose, Pose::Trot(..)));
        animate(h);
        if (cursor().x - center(start, state().side).x).abs() > state().side {
            assert!(pos(h).x < start.x);
        }
        command(h, 15);
        assert_eq!(GetWindowLongW(h, -20) & 8, 0);
        command(h, 24);
        click(74, 380);
        assert_eq!(state().page, Page::Timer);
        click(254, 236);
        assert_eq!(state().clock.study, 50);
        click(163, 236);
        click(292, 279);
        assert_eq!(state().clock.study, 26);
        click(98, 376);
        assert!(matches!(state().pose, Pose::Clock(1559..=1560, false)));
        assert_eq!(GetWindowLongW(h, -20) & 8, 0);
        command(h, 40);
        click(78, 375);
        assert!(state().clock.paused > 0);
        click(296, 282);
        assert_eq!(state().clock.duration, 26 * 60);
        click(29, 28);
        assert_eq!(state().page, Page::Care);
        click(72, 380);
        click(78, 375);
        assert!(state().clock.deadline > now());
        let home = pos(h);
        let fg = GetForegroundWindow();
        edit(|s| s.clock.deadline = now() - 1);
        focus::tick(h);
        assert_eq!(state().page, Page::Alarm);
        assert_eq!(state().pose, Pose::Climb(0));
        assert!(!state().panel_open);
        let start = pos(h);
        for i in 1..=32 {
            let last = pos(h);
            animate(h);
            assert_eq!(state().pose, Pose::Climb(i));
            assert!(pos(h).y <= last.y);
            assert!(!state().panel_open);
        }
        assert!(pos(h).y < start.y);
        animate(h);
        assert!(state().panel_open);
        assert_eq!(state().pose, Pose::Clock(0, false));
        command(h, PET_LAYER);
        command(h, PET_LAYER);
        assert_eq!(state().page, Page::Alarm);
        assert!(state().panel_open);
        assert_ne!(GetWindowLongW(h, -20) & 8, 0);
        assert_eq!(GetForegroundWindow(), fg);
        click(65, 102);
        assert!(state().clock.relax);
        assert_eq!(pos(h), home);
        assert_eq!(GetWindowLongW(h, -20) & 8, 0);
        command(h, 40);
        click(260, 376);
        assert!(!state().clock.active());
        let food = state().care.full;
        edit(|s| s.care.full = 16);
        routines::check(h);
        assert_eq!(state().page, Page::Ask(10));
        assert_eq!(GetWindowLongW(h, -20) & 8, 0);
        click(270, 67);
        edit(|s| s.care.full = food);
        command(h, 24);
        click(244, 382);
        biome::exercise();
        assert_eq!(state().kind, Species::RedPanda);
        command(h, PET_LAYER);
        assert!(state().on_top);
        let last = state();
        command(h, 7);
        assert_eq!(IsWindow(h), 0);
        assert_ne!(
            UnregisterClassW(wide(CLASS).as_ptr(), GetModuleHandleW(null())),
            0
        );
        edit(|s| *s = State::default());
        let again = open().unwrap();
        assert_eq!(names::label(Species::RedPanda), "Scout");
        assert!(friends::any(), "companion restored with the save");
        assert!(state().on_top);
        check_layer(again, true);
        for friend in friends::test_handles() {
            check_layer(friend, true);
        }
        command(again, 61);
        assert!(!friends::any());
        friends::restore();
        assert!(!friends::any(), "returned companions stay in the biome");
        command(again, 24);
        command(again, 28);
        assert_eq!(names::label(state().kind), "Scout");
        panel::close();
        assert_eq!(state().profile, last.profile);
        assert_eq!(state().care, last.care);
        assert!(!state().picker && !state().panel_open);
        assert_eq!(state().profile.unwrap().main, Species::RedPanda);
        assert!(state().profile.unwrap().allowed(Species::Dragon));
        if std::env::var_os("TAMAGACHI_PREVIEW").is_some() {
            // Render a representative care card and default clock from the same UI.
            let original = state();
            edit(|s| {
                s.kind = Species::Panda;
                s.on_top = false;
                s.care.full = 91;
                s.care.energy = 55;
                s.care.bond = 59;
                s.care.mood = 100;
                s.care.health = 100;
                s.clock = focus::Clock::default();
            });
            panel::open(again);
            edit(|s| s.page = Page::Timer);
            panel::paint(again);
            panel::close();
            edit(|s| *s = original);
        }
        command(again, 7);
        if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
            crate::save::run::<1>(&database, "UPDATE meadow SET visible=1 WHERE id=1").unwrap();
            std::fs::copy(
                &database,
                std::path::Path::new(&folder).join("test-care.sqlite3"),
            )
            .unwrap();
        }
        std::fs::remove_file(database).unwrap();
    }
}

// Run separately because Windows can deny notification area access in a sandbox.
#[test]
#[ignore = "requires permission to add an Explorer notification icon"]
fn desktop_tray() {
    unsafe {
        let h = open().unwrap();
        command(h, 30);
        command(h, 26);
        panel::close();
        let registered = state().tray;
        if registered {
            command(h, 1);
            assert_eq!(IsWindowVisible(h), 0);
            command(h, 1);
            assert_ne!(IsWindowVisible(h), 0);
        }
        command(h, 7);
        std::fs::remove_file(crate::save::path().unwrap()).unwrap();
        assert!(registered, "Shell did not accept tray icon");
    }
}

#[test]
#[ignore = "micro-benchmark"]
fn perf_bench() {
    use std::time::Instant;
    // 1. Sprite render + scale (144x144, 2000 frames across trot/idle/wag)
    let mut out = vec![0u32; 144 * 144];
    let t0 = Instant::now();
    let mut sink = 0u64;
    for i in 0..2000u32 {
        let pose = match i % 10 {
            0 => Pose::Idle,
            1 => Pose::Blink,
            _ => Pose::Trot((i % 24) as u8, i % 2 == 0),
        };
        let kind = Species::ALL[(i % 6) as usize];
        crate::sprite::scaled_pet(pose, 144, &mut out, kind);
        sink = sink.wrapping_add(out[72 * 144 + 72] as u64);
    }
    let sprite_ms = t0.elapsed().as_secs_f64() * 1000.0;

    // 2. Meadow landscape + 6 residents (500 animated frames)
    let mut p = Profile::new(Species::RedPanda, Care::default());
    p.catches = 5;
    p.strokes = 12;
    p.bond = 90;
    p.meals = 10;
    p.best = 7;
    let t1 = Instant::now();
    for frame in 0..500u32 {
        let mut s = meadow::landscape_fit(1, 1, frame, 334, 246);
        s.fit_residents(p, frame, 334, 246);
        sink = sink.wrapping_add(s.pixels[1000] as u64);
    }
    let meadow_ms = t1.elapsed().as_secs_f64() * 1000.0;

    // 3. Route pathfinding & swept collision (36 desktop icons, 100 detours + 2000 swept checks)
    let area = Rect {
        left: 11,
        top: 11,
        right: 1909,
        bottom: 1004,
    };
    let mut icons = Vec::new();
    for x in 0..4 {
        for y in 0..9 {
            icons.push(Rect {
                left: x * 95 + 1,
                top: y * 117 + 4,
                right: x * 95 + 93,
                bottom: y * 117 + 109,
            });
        }
    }
    let t2 = Instant::now();
    for i in 0..100i32 {
        let from = Point {
            x: 120 + (i % 5) * 20,
            y: 200 + (i % 7) * 50,
        };
        let to = Point {
            x: 1500 - (i % 5) * 60,
            y: 740 - (i % 6) * 40,
        };
        let (s, e) = route::bench_path(area, 120, &icons, from, to);
        sink = sink.wrapping_add((s.x + e.x) as u64);
    }
    let route_ms = t2.elapsed().as_secs_f64() * 1000.0;

    let t3 = Instant::now();
    for i in 0..2000i32 {
        let a = Point {
            x: 450,
            y: 150 + (i % 600),
        };
        let b = Point {
            x: 20,
            y: 300 + (i % 400),
        };
        let hit = route::bench_swept(area, 45, &icons, a, b);
        sink = sink.wrapping_add((hit.x + hit.y) as u64);
    }
    let swept_ms = t3.elapsed().as_secs_f64() * 1000.0;

    // 4. SQLite read throughput (100 reads)
    let db = std::env::temp_dir().join(format!("tamagachi-bench-{}.sqlite3", std::process::id()));
    let _ = std::fs::remove_file(&db);
    crate::save::store(&db, p, Care::default()).unwrap();
    let t4 = Instant::now();
    for _ in 0..100 {
        let c = crate::save::access(&db, 0).unwrap().unwrap();
        let pr = crate::save::profile(&db).unwrap().unwrap();
        sink = sink.wrapping_add(c.full as u64 + pr.bond as u64);
    }
    let sqlite_ms = t4.elapsed().as_secs_f64() * 1000.0;
    let _ = std::fs::remove_file(&db);

    println!("BENCH sprite_2000_ms={sprite_ms:.2}");
    println!("BENCH meadow_500_ms={meadow_ms:.2}");
    println!("BENCH route_100_ms={route_ms:.2}");
    println!("BENCH swept_2000_ms={swept_ms:.2}");
    println!("BENCH sqlite_200_ms={sqlite_ms:.2}");
    println!("BENCH sink={sink}");
}

// Run by itself in release mode. The real message pump includes rendering,
// desktop polling, pet selection and pair timers. Use the test-only save path.
#[test]
#[ignore = "30-second six-pet measurement on an interactive Windows desktop"]
fn six_pet_session() {
    if std::env::var_os("TAMAGACHI_TEST_OCCLUDED").is_some() {
        SIMULATE_DESKTOP.with(|v| v.set(true));
        println!("Simulating a normal foreground for the six-pet test");
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn GetProcessTimes(
            h: Handle,
            created: *mut u64,
            exit: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
        fn K32GetProcessMemoryInfo(h: Handle, info: *mut Counters, size: u32) -> i32;
    }
    #[repr(C)]
    struct Counters {
        size: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        pools_and_pagefile: [usize; 6],
    }
    unsafe fn cpu() -> f64 {
        let (mut a, mut b, mut k, mut u) = (0, 0, 0, 0);
        assert_ne!(
            GetProcessTimes(GetCurrentProcess(), &mut a, &mut b, &mut k, &mut u),
            0
        );
        (k + u) as f64 / 10_000_000.0
    }
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let database = crate::save::path().unwrap();
        assert!(!database.exists());
        let c = Care::default();
        let mut p = Profile::new(Species::RedPanda, c);
        p.best = 7;
        p.catches = 5;
        p.strokes = 12;
        p.meals = 10;
        p.bond = 90;
        crate::save::store(&database, p, c).unwrap();
        desktop::start();
        let h = open().unwrap();
        let r = monitor(pos(h)).work;
        let side = state().side;
        let n = if std::env::var_os("TAMAGACHI_SOLO").is_some() {
            1
        } else {
            6
        };
        let biome_on = std::env::var_os("TAMAGACHI_BIOME").is_some();
        if biome_on {
            biome::toggle();
            assert!(biome::bounds().is_some());
        }
        let duration = if std::env::var_os("TAMAGACHI_LONG").is_some() {
            300000
        } else {
            30000
        };
        println!("Pets {n}, biome {biome_on}, duration {duration} ms");
        for (i, k) in Species::ALL.into_iter().take(n).enumerate() {
            let pt = Point {
                x: r.left + (r.right - r.left) / 3 + (i as i32 % 3) * side * 2,
                y: r.top + side * (1 + i as i32 / 3 * 2),
            };
            if k == p.main {
                SetWindowPos(h, 0, pt.x, pt.y, 0, 0, MOVE_ONLY);
            } else {
                friends::pull(k, pt)
            }
        }
        assert_eq!(friends::count_friends(), n - 1);
        let start = std::time::Instant::now();
        let first = cpu();
        assert_ne!(SetTimer(h, 901, duration, 0), 0);
        let mut m: Message = zeroed();
        let (mut frames, mut together) = (0, 0);
        let signal = CreateEventW(null(), 0, 0, null());
        assert_ne!(signal, 0);
        let mut event = signal;
        while next_message(h, &mut event, &mut m) {
            if m.msg == WM_TIMER {
                if m.wp == 901 {
                    break;
                }
                if m.wp == ANIMATE {
                    frames += 1
                }
                if m.wp == SOCIAL && social::playing() {
                    together += 1
                }
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        assert_eq!(event, signal);
        CloseHandle(signal);
        let quiet = fullscreen(h);
        let seconds = start.elapsed().as_secs_f64();
        let usage = 100. * (cpu() - first) / seconds;
        let mut ram: Counters = zeroed();
        ram.size = std::mem::size_of::<Counters>() as u32;
        assert_ne!(
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut ram, ram.size),
            0
        );
        println!("{seconds:.2}s, {frames} animation ticks, {together} paired ticks. CPU {usage:.2}% of one logical core. Working set {:.2} MiB, peak {:.2} MiB.",ram.working_set as f64/1048576.,ram.peak_working_set as f64/1048576.);
        assert_eq!(friends::count_friends(), n - 1);
        command(h, 7);
        std::fs::remove_file(database).unwrap();
        assert!(seconds >= duration as f64 / 1000. - 0.1 && frames > 0);
        if !quiet && n > 1 {
            assert!(together > 0, "no spontaneous play during the session");
        }
    }
}

#[test]
#[ignore = "native message and drawing test with a simulated normal foreground"]
fn autonomous_desktop() {
    unsafe {
        SIMULATE_DESKTOP.with(|v| v.set(true));
        SetProcessDpiAwarenessContext(-4);
        let db = crate::save::path().unwrap();
        assert!(!db.exists());
        let h = open().unwrap();
        command(h, 30);
        command(h, 26);
        panel::close();
        let mut p = state().profile.unwrap();
        p.catches = 5;
        edit(|s| {
            s.profile = Some(p);
            s.care.full = 86;
            s.care.bond = 41;
        });
        command(h, 24);
        command(h, 25);
        assert!(state().picker);
        panel::keyboard::key(9);
        panel::keyboard::key(13);
        assert!(state().detail.is_some());
        panel::keyboard::key(27);
        command(h, 24);
        command(h, 27);
        assert_eq!(state().detail, Some(state().kind));
        panel::close();
        command(h, 40);
        command(h, 45);
        assert!(state().clock.active());
        command(h, 40);
        command(h, 45);
        assert!(state().clock.paused > 0);
        command(h, 46);
        assert!(!state().clock.active());
        let fg = GetForegroundWindow();
        command(h, PET_LAYER);
        check_layer(h, true);
        command(h, PET_LAYER);
        check_layer(h, false);
        assert_eq!(fg, GetForegroundWindow());
        command(h, 12);
        fetch::simulate(h);
        fetch::stop();
        let before = state().care.full;
        command(h, 110);
        assert!(state().care.full > before);
        panel::close();
        pose(h, Pose::Idle);
        let at = pos(h);
        for _ in 0..180 {
            window(h, WM_TIMER, ANIMATE, 0);
            if pos(h) != at {
                break;
            }
        }
        assert_ne!(pos(h), at, "pet should leave home without a command");
        friends::pull(Species::Dragon, center(at, state().side));
        social::exercise();
        command(h, 7);
        std::fs::remove_file(db).unwrap();
    }
}
thread_local! {pub(super) static SIMULATE_DESKTOP:Cell<bool>=const{Cell::new(false)};}
