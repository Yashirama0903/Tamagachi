//! Secondary pets are desktop windows, not additional profiles. Only the
//! selected pet owns the care panel, fetch route, timer and quest actions.
pub(super) mod social;
use super::*;
use crate::save::{path, run};

#[derive(Clone, Copy, Default)]
struct Friend {
    h: Handle,
    kind: Species,
    pose: Pose,
    side: i32,
    sparkle: u8,
    turn: u32,
    hold: Option<Grab>,
    step: Point,
    visit: Option<behavior::Visit>,
}

thread_local! {
    static PETS:Cell<[Option<Friend>;6]>=const { Cell::new([None;6]) };
}
fn all() -> [Option<Friend>; 6] {
    PETS.with(Cell::get)
}
fn get(k: Species) -> Option<Friend> {
    all()[k as usize]
}
fn put(k: Species, v: Option<Friend>) {
    let mut pets = all();
    pets[k as usize] = v;
    PETS.with(|c| c.set(pets));
}
#[cfg(test)]
pub(super) fn test_handles() -> Vec<Handle> {
    all().into_iter().flatten().map(|f| f.h).collect()
}
#[cfg(test)]
pub(super) fn count_friends() -> usize {
    all().iter().flatten().count()
}
pub(super) fn any() -> bool {
    all().iter().any(Option::is_some)
}
fn save(k: Species, at: Option<Point>) {
    let id = k as usize;
    let sql = match at {
        Some(p) => format!(
            "INSERT OR REPLACE INTO desktop_friends VALUES({id},{},{})",
            p.x as u32, p.y as u32
        ),
        None => format!("DELETE FROM desktop_friends WHERE slot={id}"),
    };
    if path().and_then(|p| run::<1>(&p, &sql).ok()).is_none() {
        edit(|s| s.save_error = true)
    }
}
fn saved(k: Species) -> Option<Point> {
    let [x, y] = run::<2>(
        &path()?,
        &format!("SELECT x,y FROM desktop_friends WHERE slot={}", k as usize),
    )
    .ok()??;
    Some(Point {
        x: x as i32,
        y: y as i32,
    })
}
pub(super) fn inside(p: Point) -> bool {
    biome::bounds()
        .is_some_and(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom)
}
fn origin(p: Point, side: i32) -> Point {
    Point {
        x: p.x - side / 2,
        y: p.y - side / 2,
    }
}
unsafe fn create(at: Point) -> Handle {
    let instance = GetModuleHandleW(null());
    let name = wide("Tamagachi.Companion");
    let class = Class {
        style: 0,
        proc,
        class_extra: 0,
        window_extra: 0,
        instance,
        icon: 0,
        cursor: LoadCursorW(0, 32649),
        background: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    RegisterClassW(&class);
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        name.as_ptr(),
        wide("Tamagachi companion").as_ptr(),
        0x80000000,
        at.x,
        at.y,
        1,
        1,
        0,
        0,
        instance,
        null(),
    )
}
pub(super) unsafe fn preview(kind: Species, point: Point) -> Handle {
    let h = create(point);
    if h != 0 {
        let side = state().side;
        drawing::present_as(h, side, Pose::Picked, origin(point, side), kind, 0);
        SetWindowPos(h, -1, 0, 0, 0, 0, 0x53);
    }
    h
}
pub(super) unsafe fn follow(h: Handle, point: Point) {
    let at = origin(point, state().side);
    SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
}
unsafe fn layer_friend(h: Handle) {
    if state().on_top {
        SetWindowPos(h, -1, 0, 0, 0, 0, 0x13);
    } else {
        bottom(h)
    }
}
pub(super) unsafe fn separated(at: Point, side: i32, except: Handle) -> bool {
    let clear = |h, sz: i32| {
        let p = pos(h);
        let margin = side.min(sz) / 5;
        at.x + side - margin <= p.x
            || p.x + sz - margin <= at.x
            || at.y + side - margin <= p.y
            || p.y + sz - margin <= at.y
    };
    (state().owner == except || clear(state().owner, state().side))
        && all()
            .iter()
            .flatten()
            .all(|f| f.h == except || clear(f.h, f.side))
}
unsafe fn settle(mut f: Friend, at: Point, write: bool) {
    social::cancel();
    let work = monitor(at).work;
    f.side = scale(SIZES[state().size], GetDpiForWindow(f.h).max(96));
    let mut place = route::safe(origin(at, f.side), work, f.side);
    if !separated(place, f.side, f.h) {
        'find: for r in 1..=3 {
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ] {
                let q = route::safe(
                    Point {
                        x: place.x + dx * f.side * r,
                        y: place.y + dy * f.side * r,
                    },
                    work,
                    f.side,
                );
                if separated(q, f.side, f.h) {
                    place = q;
                    break 'find;
                }
            }
        }
    }
    f.visit = None;
    f.pose = Pose::Idle;
    f.hold = None;
    put(f.kind, Some(f));
    drawing::present_as(f.h, f.side, f.pose, place, f.kind, f.sparkle);
    if !state().hidden {
        ShowWindow(f.h, SW_SHOWNOACTIVATE);
    }
    layer_friend(f.h);
    if state().paused || state().hidden {
        KillTimer(f.h, ANIMATE);
    } else {
        SetTimer(f.h, ANIMATE, 1200 + f.kind as u32 * 170, 0);
    }
    if write {
        save(f.kind, Some(center(place, f.side)))
    }
    social::changed();
}
unsafe fn place(k: Species, point: Point, write: bool) {
    let s = state();
    if s.profile.is_none_or(|p| !p.allowed(k)) || s.modal || s.page == Page::Alarm {
        return;
    }
    if k == s.kind {
        if s.game.is_some() || s.grab.is_some() {
            return;
        }
        panel::close();
        let p = route::safe(origin(point, s.side), monitor(point).work, s.side);
        SetWindowPos(s.owner, 0, p.x, p.y, 0, 0, MOVE_ONLY);
        edit(|st| {
            st.rest_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(6))
        });
        pose(s.owner, Pose::Idle);
        focus::tick(s.owner);
        layer(s.owner);
        return;
    }
    let f = get(k).unwrap_or_else(|| Friend {
        h: create(point),
        kind: k,
        ..Friend::default()
    });
    if f.h != 0 {
        settle(f, point, write)
    }
}
pub(super) unsafe fn pull(k: Species, point: Point) {
    social::cancel();
    if state().hidden {
        show(state().owner, true)
    }
    place(k, point, true)
}
// Keep one pet out. If the selected pet is dropped home, promote a friend.
pub(super) unsafe fn return_selected() -> bool {
    let old = state().kind;
    let Some(other) = all().into_iter().flatten().next() else {
        return false;
    };
    biome::switch(other.kind);
    if state().kind == old {
        return false;
    }
    remove(old, true);
    true
}
pub(super) unsafe fn restore() {
    let s = state();
    for k in Species::ALL {
        if let Some(p) = saved(k) {
            if k != s.kind && s.profile.is_some_and(|profile| profile.allowed(k)) {
                place(k, p, false)
            } else {
                save(k, None)
            }
        }
    }
}
unsafe fn remove(k: Species, forget: bool) {
    social::cancel();
    if let Some(f) = get(k) {
        put(k, None);
        if forget {
            save(k, None)
        }
        DestroyWindow(f.h);
        social::changed();
    }
}
pub(super) unsafe fn clear(forget: bool) {
    for k in Species::ALL {
        remove(k, forget)
    }
}
// Only change the stacking order. Repositioning would interrupt a walk
// or a paired animation and could displace pets at the edges of the screen.
pub(super) unsafe fn update_layers() {
    for f in all().into_iter().flatten() {
        if f.hold.is_none() {
            layer_friend(f.h);
        }
    }
}
pub(super) unsafe fn sync() {
    social::cancel();
    for f in all().into_iter().flatten() {
        if state().hidden {
            KillTimer(f.h, ANIMATE);
            KillTimer(f.h, DRAG);
            ShowWindow(f.h, 0);
        } else {
            settle(f, center(pos(f.h), f.side), false)
        }
    }
    social::changed();
}
// Selecting a friend trades the two windows' roles, keeping both pets present.
pub(super) unsafe fn selected(previous: Species, kind: Species) {
    social::cancel();
    let Some(mut f) = get(kind) else { return };
    let owner = state().owner;
    let here = center(pos(owner), state().side);
    let there = center(pos(f.h), f.side);
    put(kind, None);
    save(kind, None);
    KillTimer(f.h, DRAG);
    f.kind = previous;
    f.turn = 0;
    let to = route::safe(
        origin(there, state().side),
        monitor(there).work,
        state().side,
    );
    SetWindowPos(owner, 0, to.x, to.y, 0, 0, MOVE_ONLY);
    settle(f, here, true);
    edit(|s| s.rest_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(4)));
}
unsafe fn tick(mut f: Friend) {
    let s = state();
    if s.hidden || s.paused || f.hold.is_some() {
        return;
    }
    if s.clock.active() || fullscreen(f.h) {
        SetTimer(f.h, ANIMATE, 1800, 0);
        return;
    }
    let cur = pos(f.h);
    let mid = center(cur, f.side);
    let work = monitor(mid).work;
    let mut at = route::safe(cur, work, f.side);
    let (next, delay) = match f.pose {
        Pose::Act(a, i, r) if i < 15 => (Pose::Act(a, i + 1, r), a.delay()),
        Pose::Hungry(i) if i < 4 => (Pose::Hungry(i + 1), 320),
        Pose::Nap(i) if i < 7 => (Pose::Nap(i + 1), 420),
        Pose::Wag(i) if i < 7 => (Pose::Wag(i + 1), 128),
        Pose::Bounce(i) if i < 9 => (Pose::Bounce(i + 1), 86),
        Pose::Trot(i, _) if !social::playing() && !s.stay && f.visit.is_some() => {
            let (p, gait) = f.visit.unwrap().step(at, f.side, work, cursor(), i, f.h);
            at = p;
            (
                gait,
                match gait {
                    Pose::Act(a, ..) => a.delay(),
                    _ => 92,
                },
            )
        }
        Pose::Groom(g, i) if i < 15 => (Pose::Groom(g, i + 1), 130),
        Pose::Trot(i, _)
            if !social::playing()
                && !s.stay
                && i < 20
                && route::distance(mid, cursor()) > f.side as f64 * 0.65 =>
        {
            // Swept moves leave the main pet's own A* or fetch route intact.
            let target = Point {
                x: at.x + f.step.x,
                y: at.y + f.step.y,
            };
            let end = route::flight(at, target, work, f.side);
            if end != at && separated(end, f.side, f.h) {
                at = end;
                (Pose::Trot(i + 1, f.step.x > 0), 88)
            } else {
                (Pose::Idle, 1300)
            }
        }
        Pose::Idle => {
            let n = f.turn;
            f.turn = f.turn.wrapping_add(1);
            match behavior::idle(f.kind, n, at, f.side, !s.stay && !s.panel_open) {
                behavior::Choice::Stay(p) => (
                    p,
                    match p {
                        Pose::Act(a, ..) => a.delay(),
                        Pose::Nap(_) => 420,
                        Pose::Hungry(_) => 320,
                        _ => 130,
                    },
                ),
                behavior::Choice::Go(v) => {
                    f.visit = Some(v);
                    (Pose::Trot(0, false), 92)
                }
                behavior::Choice::Walk => {
                    let (dx, dy) = [
                        (2, 1),
                        (-1, -2),
                        (-2, 1),
                        (1, -1),
                        (1, 2),
                        (-2, -1),
                        (2, -1),
                        (-1, 2),
                    ][(n as usize / 4 + f.kind as usize) % 8];
                    let pace = (f.side / 28).max(2);
                    f.step = Point {
                        x: dx * pace,
                        y: dy * pace,
                    };
                    (Pose::Trot(0, dx > 0), 88)
                }
            }
        }
        _ => (Pose::Idle, 1800 + f.kind as u32 * 125),
    };
    if !matches!(next, Pose::Trot(..)) {
        f.visit = None;
    }
    f.pose = next;
    f.sparkle = (f.sparkle + 1) % 6;
    put(f.kind, Some(f));
    drawing::present_as(f.h, f.side, next, at, f.kind, f.sparkle);
    SetTimer(f.h, ANIMATE, delay, 0);
}
unsafe fn release(f: Friend, p: Point) {
    let Some(g) = f.hold else { return };
    KillTimer(f.h, DRAG);
    if g.moved || route::distance(g.start, p) >= 4. {
        if inside(p) {
            remove(f.kind, true)
        } else {
            settle(
                f,
                Point {
                    x: p.x - g.offset.x + f.side / 2,
                    y: p.y - g.offset.y + f.side / 2,
                },
                true,
            )
        }
    } else {
        settle(f, center(pos(f.h), f.side), false);
        if !state().modal && state().page != Page::Alarm {
            biome::switch(f.kind);
            if state().kind == f.kind {
                command(state().owner, 24)
            }
        }
    }
}
unsafe extern "system" fn proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == 0x21 {
        return 3;
    }
    let Some(mut f) = all().into_iter().flatten().find(|f| f.h == h) else {
        return DefWindowProcW(h, msg, wp, lp);
    };
    match msg {
        DOWN => {
            social::cancel();
            f.pose = Pose::Idle;
            f.visit = None;
            let p = cursor();
            let at = pos(h);
            f.hold = Some(Grab {
                start: p,
                offset: Point {
                    x: p.x - at.x,
                    y: p.y - at.y,
                },
                moved: false,
            });
            put(f.kind, Some(f));
            KillTimer(h, ANIMATE);
            SetWindowPos(h, -1, 0, 0, 0, 0, 0x13);
            SetTimer(h, DRAG, 16, 0);
        }
        WM_TIMER if wp == DRAG => {
            if let Some(mut g) = f.hold {
                let p = cursor();
                if route::distance(g.start, p) >= 4. {
                    g.moved = true
                }
                if g.moved {
                    f.hold = Some(g);
                    put(f.kind, Some(f));
                    SetWindowPos(h, 0, p.x - g.offset.x, p.y - g.offset.y, 0, 0, MOVE_ONLY);
                }
                if GetAsyncKeyState(if GetSystemMetrics(23) != 0 { 2 } else { 1 }) >= 0 {
                    release(f, p)
                }
            }
        }
        UP => release(f, cursor()),
        0x1f => {
            KillTimer(h, DRAG);
            settle(f, center(pos(h), f.side), false)
        }
        WM_TIMER if wp == ANIMATE && !social::paired(h) => tick(f),
        RIGHT_UP | 0x10 => remove(f.kind, true),
        0x7e | 0x1a => settle(f, center(pos(h), f.side), false),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}

#[test]
fn layout_roundtrips_without_touching_the_starter() {
    let k = Species::Cat;
    assert_eq!(saved(k), None);
    let p = Point { x: -1136, y: -40 };
    save(k, Some(p));
    assert_eq!(saved(k), Some(p));
    assert_eq!(saved(Species::Dragon), None);
    save(k, None);
    assert_eq!(saved(k), None);
    std::fs::remove_file(path().unwrap()).unwrap();
}

#[cfg(test)]
pub(super) unsafe fn exercise(at: Point) {
    let owner = state().owner;
    let k = Species::Dragon;
    let friend = get(k).unwrap();
    let care = state().care;
    assert_ne!(owner, friend.h);
    pull(k, at);
    assert_eq!(friend.h, get(k).unwrap().h);
    pull(Species::Panda, at);
    assert!(get(Species::Panda).is_none());
    assert_eq!(all().iter().flatten().count(), 1);
    for _ in 0..45 {
        tick(get(k).unwrap());
    }
    let f = get(k).unwrap();
    release(
        Friend {
            hold: Some(Grab {
                start: at,
                ..Grab::default()
            }),
            ..f
        },
        at,
    );
    assert_eq!(state().kind, k);
    assert!(state().panel_open);
    assert!(get(k).is_none());
    assert!(get(Species::RedPanda).is_some());
    biome::switch(Species::RedPanda);
    assert_eq!(state().care, care);
    let r = biome::bounds().unwrap();
    release(
        Friend {
            hold: Some(Grab {
                moved: true,
                ..Grab::default()
            }),
            ..get(k).unwrap()
        },
        Point {
            x: r.left + 50,
            y: r.top + 50,
        },
    );
    assert!(!any());
    assert_eq!(saved(k), None);
    pull(k, at);
    assert!(saved(k).is_some());
    social::exercise();
    let original = state().profile.unwrap();
    let mut p = original;
    p.best = 7;
    p.meals = 10;
    p.strokes = 12;
    p.catches = 5;
    p.bond = 90;
    edit(|s| s.profile = Some(p));
    for species in Species::ALL {
        if species != state().kind {
            pull(species, at);
        }
    }
    assert_eq!(all().iter().flatten().count(), 5);
    for f in all().into_iter().flatten() {
        assert!(f.h != 0 && f.h != owner);
        assert_eq!(all().iter().flatten().filter(|a| a.h == f.h).count(), 1);
        tick(f);
    }
    let mut pets = test_handles();
    pets.push(owner);
    tests::check_group(&pets);
    clear(true);
    edit(|s| s.profile = Some(original));
    store_care();
    pull(k, at);
    assert!(return_selected());
    assert_eq!(state().kind, k);
    assert!(!any());
    biome::switch(Species::RedPanda);
    pull(k, at);
}
