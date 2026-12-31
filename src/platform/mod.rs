//! One UI thread owns the window. State is copied across callbacks so a nested
//! Win32 message never holds a mutable borrow through a call into user32.
mod behavior;
mod cues;
use cues::Event;
mod biome;
mod desktop;
mod focus;
mod friends;
mod journal;
mod ledge;
mod life;
mod settings;
use friends::social;
const SOCIAL: usize = 10;
mod meadow;
mod routines;
const CLOCK: usize = 8;
const HABITS: usize = 9;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
enum Page {
    #[default]
    Care,
    Timer,
    Alarm,
    Ask(u32),
}
mod drawing;
mod fetch;
mod names;
mod panel;
mod route;
use crate::care::{now, Action, Care};
const PLAY: usize = 4;
const END_FETCH: usize = 6;
const DISMISS: usize = 7;
const REFRESH: usize = 5;
mod ffi;
use crate::progress::{self, PoseKind, Profile};
use crate::sprite::{Pose, Species, Trick};
use ffi::*;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::null,
};

const CLASS: &str = "Tamagachi.Pip.Overlay.v4";
const NAME: &str = "Tamagachi";
const TRAY: u32 = 0x8001;
const REVEAL: u32 = 0x8002;
const KEEP_ABOVE: u32 = 15;
const PET_LAYER: u32 = 62;
const ANIMATE: usize = 1;
const DRAG: usize = 2;
const RECONNECT: usize = 3;
const WM_TIMER: u32 = 0x113;
const DOWN: u32 = 0x201;
const UP: u32 = 0x202;
const RIGHT_UP: u32 = 0x205;
const SW_SHOWNOACTIVATE: i32 = 4;
const WS_EX_LAYERED: u32 = 0x80000;
const WS_EX_TOPMOST: u32 = 8;
const WS_EX_TOOLWINDOW: u32 = 0x80;
const WS_EX_NOACTIVATE: u32 = 0x08000000;
const MOVE_ONLY: u32 = 0x0001 | 0x0004 | 0x0010;
const SIZES: [i32; 3] = [64, 96, 144];

#[derive(Clone, Copy, Default)]
struct Grab {
    start: Point,
    offset: Point,
    moved: bool,
}
#[derive(Clone, Copy, Default)]
struct State {
    owner: Handle,
    settings: settings::Settings,
    clock: focus::Clock,
    arrival: Option<focus::Arrival>,
    modal: bool,
    page: Page,
    panel: Handle,
    panel_open: bool,
    picker: bool,
    detail: Option<Species>,
    profile: Option<Profile>,
    kind: Species,
    sessions: [Option<Care>; 6],
    care: Care,
    save_error: bool,
    game: Option<fetch::Game>,
    ball: Handle,
    on_top: bool,
    rest_until: Option<std::time::Instant>,
    note: &'static str,
    visit: Option<behavior::Visit>,
    stay: bool,
    walk: u32,
    stroke: Option<(Point, std::time::Instant)>,
    distance: i32,
    last_rub: Option<std::time::Instant>,
    ready: bool,
    hidden: bool,
    paused: bool,
    tray: bool,
    icon: Handle,
    class_icon: Handle,
    restore_msg: u32,
    size: usize,
    side: i32,
    pose: Pose,
    sparkle: u8,
    sparkle_tick: u8,
    grab: Option<Grab>,
}
thread_local! {static STATE:Cell<State>=Cell::new(State::default());}
fn state() -> State {
    STATE.with(Cell::get)
}
fn edit(action: impl FnOnce(&mut State)) {
    STATE.with(|cell| {
        let mut s = cell.get();
        action(&mut s);
        cell.set(s)
    })
}
fn clamp(p: Point, r: Rect, side: i32) -> Point {
    Point {
        x: p.x.clamp(r.left, (r.right - side).max(r.left)),
        y: p.y.clamp(r.top, (r.bottom - side).max(r.top)),
    }
}
fn scale(dip: i32, dpi: u32) -> i32 {
    (dip * dpi.clamp(96, 768) as i32 + 48) / 96
}
unsafe fn monitor(pt: Point) -> Monitor {
    let mut m: Monitor = zeroed();
    m.size = size_of::<Monitor>() as u32;
    if GetMonitorInfoW(MonitorFromPoint(pt, 2), &mut m) == 0 {
        m.work = Rect {
            left: 0,
            top: 0,
            right: GetSystemMetrics(0),
            bottom: GetSystemMetrics(1),
        };
        m.bounds = m.work;
    }
    m.work = desktop::work(&m, GetDpiForSystem());
    m
}
unsafe fn cursor() -> Point {
    let mut p = Point::default();
    GetCursorPos(&mut p);
    p
}
unsafe fn pos(h: Handle) -> Point {
    let mut r = Rect::default();
    GetWindowRect(h, &mut r);
    Point {
        x: r.left,
        y: r.top,
    }
}
fn center(p: Point, side: i32) -> Point {
    Point {
        x: p.x + side / 2,
        y: p.y + side / 2,
    }
}
// Keep the ordinary popup immediately above the desktop icon host. No
// reparenting Explorer windows or changing other applications' settings.
unsafe fn layer(h: Handle) {
    let s = state();
    let flags = 0x13; // no move, no resize, no activation
    if s.on_top
        || s.page == Page::Alarm
        || (s.panel_open && !matches!(s.page, Page::Ask(_)))
        || s.game.is_some()
        || s.grab.is_some()
    {
        SetWindowPos(h, -1, 0, 0, 0, 0, flags);
        return;
    }
    bottom(h);
}
unsafe fn bottom(h: Handle) {
    let flags = 0x13;
    SetWindowPos(h, 1, 0, 0, 0, 0, flags); // HWND_BOTTOM also clears topmost
    let host = desktop::host();
    if host != 0 {
        let above = GetWindow(host, 3); // GW_HWNDPREV
        if above != h {
            SetWindowPos(h, above, 0, 0, 0, 0, flags);
        }
    }
}
unsafe fn fullscreen(h: Handle) -> bool {
    #[cfg(test)]
    if tests::SIMULATE_DESKTOP.with(Cell::get) {
        return false;
    }
    let fg = GetForegroundWindow();
    if fg == 0
        || fg == h
        || fg == GetDesktopWindow()
        || fg == GetShellWindow()
        || FindWindowExW(fg, 0, wide("SHELLDLL_DefView").as_ptr(), null()) != 0
    {
        return false;
    }
    let mut r = Rect::default();
    if GetWindowRect(fg, &mut r) == 0 {
        return false;
    }
    let m = monitor(center(pos(h), state().side)).bounds;
    r.left <= m.left && r.right >= m.right && r.top <= m.top && r.bottom >= m.bottom
}
unsafe fn arm(h: Handle) {
    KillTimer(h, ANIMATE);
    let s = state();
    if s.profile.is_none() || s.paused || s.hidden || s.grab.is_some() || s.game.is_some() {
        return;
    }
    if s.clock.active() && s.page != Page::Alarm {
        return;
    }
    let delay = match s.pose {
        Pose::Act(a, ..) => a.delay(),
        Pose::Climb(_) => 45,
        Pose::Blink => 145,
        Pose::Happy => 850,
        Pose::Eat(..) => 170,
        Pose::Nap(_) => 420,
        Pose::Trot(..) => 66,
        Pose::Wag(_) => {
            if s.kind == Species::Dog {
                86
            } else {
                132
            }
        }
        Pose::Bounce(_) => 86,
        Pose::Hungry(_) => 320,
        Pose::Rub(_) => 141,
        Pose::Groom(..) => 130,
        _ => {
            let shiny = s
                .profile
                .is_some_and(|p| crate::sprite::is_shiny(journal::seed(s.kind, p.seed), s.kind));
            if shiny {
                480
            } else {
                [1800, 1420, 1200, 2400, 1650, 1320][s.kind as usize]
            }
        }
    };
    let delay = if s.settings.quiet() && s.pose == Pose::Idle {
        delay * 3
    } else {
        delay
    };
    SetTimer(h, ANIMATE, delay, 0);
}
unsafe fn draw(h: Handle, p: Point, side: i32, pose: Pose) -> bool {
    if drawing::present(h, side, pose, p) {
        edit(|s| {
            s.pose = pose;
            s.side = side
        });
        true
    } else {
        false
    }
}
unsafe fn pose(h: Handle, pose: Pose) {
    let s = state();
    if !matches!(pose, Pose::Trot(..)) && s.visit.is_some() {
        edit(|st| st.visit = None);
    }
    if pose != s.pose {
        draw(h, pos(h), s.side, pose);
    }
    arm(h)
}
unsafe fn reposition(h: Handle, reset: bool, dpi: u32) {
    let s = state();
    let side = scale(SIZES[s.size], dpi);
    let middle = center(pos(h), s.side);
    let r = monitor(if reset { Point::default() } else { middle }).work;
    let p = if reset {
        Point {
            x: r.right - side - 32,
            y: r.bottom - side - 10,
        }
    } else {
        Point {
            x: middle.x - side / 2,
            y: middle.y - side / 2,
        }
    };
    draw(h, route::safe(p, r, side), side, s.pose);
    panel::paint(h);
}
unsafe fn grab(h: Handle, p: Point) {
    cues::clear(state().kind);
    social::cancel();
    if state().page == Page::Alarm {
        if !state().panel_open {
            focus::reveal(h);
        } else {
            focus::control(h, 46);
        }
        return;
    }
    fetch::stop();
    let here = pos(h);
    let offset = Point {
        x: p.x - here.x,
        y: p.y - here.y,
    };
    edit(|s| {
        s.distance = 0;
        s.stroke = None;
        s.grab = Some(Grab {
            start: p,
            offset,
            moved: false,
        })
    });
    layer(h);
    KillTimer(h, DISMISS);
    if !state().paused {
        pose(h, Pose::Picked)
    }
    // A no-activate window can't rely on foreground capture outside its bounds.
    // Poll only while held, never while idle.
    SetTimer(h, DRAG, 16, 0);
}
unsafe fn drag_to(h: Handle, p: Point) {
    let Some(mut g) = state().grab else { return };
    if !g.moved && (p.x - g.start.x).abs() < 3 && (p.y - g.start.y).abs() < 3 {
        return;
    }
    if !g.moved {
        panel::close()
    }
    g.moved = true;
    edit(|s| s.grab = Some(g));
    let at = Point {
        x: p.x - g.offset.x,
        y: p.y - g.offset.y,
    };
    if pos(h) != at {
        SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
    }
}
unsafe fn drop_pet(h: Handle) {
    KillTimer(h, DRAG);
    let Some(g) = state().grab else { return };
    edit(|s| {
        s.grab = None;
        if g.moved {
            s.rest_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(6));
        }
    });
    if g.moved && friends::inside(cursor()) && friends::return_selected() {
        return;
    }
    let p = pos(h);
    let side = state().side;
    let at = route::safe(p, monitor(center(p, side)).work, side);
    SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
    pose(
        h,
        if g.moved || state().paused {
            Pose::Idle
        } else {
            Pose::Happy
        },
    );
    layer(h);
    if !g.moved {
        if state().panel_open {
            panel::close()
        } else {
            edit(|s| s.note = "");
            panel::open(h);
        }
    }
}
fn read_care(slot: u8) -> (Care, bool) {
    let result = crate::save::path()
        .ok_or(())
        .and_then(|p| crate::save::access(&p, slot));
    let failed = result.is_err();
    let mut care = result.ok().flatten().unwrap_or_default();
    care.advance(now());
    (care, failed)
}
fn store_care() {
    let s = state();
    let Some(mut profile) = s.profile else { return };
    profile.above = s.on_top;
    profile.stay = s.stay;
    profile.size = s.size;
    edit(|s| s.profile = Some(profile));
    let failed = crate::save::path()
        .ok_or(())
        .and_then(|p| crate::save::store(&p, profile, s.care))
        .is_err();
    edit(|s| s.save_error = failed)
}
unsafe fn choose(h: Handle, kind: Species) {
    social::cancel();
    let old = state();
    if old.profile.is_some_and(|p| !p.allowed(kind)) {
        return;
    }
    let (mut care, error) = if old.profile.is_some() && old.kind == kind {
        (old.care, false)
    } else {
        old.sessions[kind as usize]
            .map(|c| (c, false))
            .unwrap_or_else(|| read_care(kind as u8))
    };
    if error {
        edit(|s| s.save_error = true);
        panel::paint(h);
        return;
    }
    care.advance(now());
    let mut p = old.profile.unwrap_or_else(|| Profile::new(kind, care));
    if !p.switch(kind) {
        return;
    }
    edit(|s| {
        if s.profile.is_some() {
            s.sessions[s.kind as usize] = Some(s.care);
        }
        s.profile = Some(p);
        s.kind = kind;
        s.care = care;
        s.picker = false;
        s.detail = None;
        s.note = "";
        s.visit = None;
        s.distance = 0;
        s.stroke = None;
        s.last_rub = None;
    });
    store_care();
    if state().save_error {
        edit(|s| {
            *s = old;
            s.save_error = true;
        });
        panel::paint(h);
        return;
    }
    if old.profile.is_none()
        && crate::save::path().is_none_or(|db| journal::load(&db, p.seed).is_err())
    {
        edit(|s| s.save_error = true);
    }
    friends::selected(old.kind, kind);
    if old.profile.is_none() {
        ShowWindow(h, SW_SHOWNOACTIVATE);
        SetTimer(h, DISMISS, 10000, 0);
    }
    let icon = drawing::tray_icon();
    if icon != 0 {
        edit(|s| s.icon = icon);
        if state().tray {
            notify(h, 1);
        }
        if old.icon != old.class_icon {
            DestroyIcon(old.icon);
        }
    }
    draw(
        h,
        pos(h),
        state().side,
        if state().paused {
            Pose::Idle
        } else {
            Pose::Happy
        },
    );
    arm(h);
    focus::tick(h);
    panel::paint(h);
}
unsafe fn act(h: Handle, action: Action) {
    apply_care(h, action, None)
}
unsafe fn apply_care(h: Handle, action: Action, flavor: Option<&str>) {
    social::cancel();
    if life::expired(state().kind) {
        life::check(h);
        return;
    }
    if state().hidden {
        show(h, true)
    }
    let mut care = state().care;
    care.advance(now());
    let skip = matches!(action, Action::Meal | Action::Treat) && care.full == 100;
    let Some(mut p) = state().profile else { return };
    let before = care.bond;
    let mut msg = care.apply(action);
    let g = journal::genes(p.active, journal::seed(p.active, p.seed));
    let snack = flavor.unwrap_or_else(|| crate::genome::TREATS[(now() / 60 % 4) as usize]);
    if action == Action::Treat && !skip {
        if snack == g.treats().0 {
            care.mood = care.mood.saturating_add(5).min(100);
            msg = "My favorite treat!";
        } else if snack == g.treats().1 {
            care.mood = care.mood.saturating_sub(3);
            msg = "A little odd, but thanks!"
        }
    }
    if !skip {
        routines::record(action);
        progress::reward(&mut care, p.active, journal::seed(p.active, p.seed), action);
        if p.record(action, care, progress::today()) {
            msg = "New pet unlocked! Open Pets.";
        } else if before < progress::REVEAL_BOND && care.bond >= progress::REVEAL_BOND {
            msg = "Trait revealed! Open Traits.";
        }
    }
    edit(|s| s.profile = Some(p));
    edit(|s| {
        s.care = care;
        s.note = msg;
    });
    store_care();
    let event = if skip {
        Event::Full
    } else {
        match action {
            Action::Meal => Event::Meal,
            Action::Treat if snack == g.treats().0 => Event::Delight,
            Action::Treat => Event::Treat,
            Action::Rub => Event::Rub,
            Action::Fetch => Event::Catch,
            Action::Rest => Event::Nap,
        }
    };
    cues::emit(p.active, event);
    let p = if state().paused {
        Pose::Idle
    } else if skip {
        Pose::Blink
    } else {
        match action {
            Action::Meal => Pose::Eat(0, false),
            Action::Treat => Pose::Eat(0, true),
            Action::Rest => Pose::Nap(0),
            Action::Rub => Pose::Rub(0),
            Action::Fetch => Pose::Happy,
        }
    };
    pose(h, p);
    panel::paint(h);
}
unsafe fn rub(h: Handle, lp: isize) {
    let s = state();
    if s.picker
        || s.clock.active()
        || matches!(s.page, Page::Ask(_))
        || s.grab.is_some()
        || s.game.is_some()
        || matches!(s.pose, Pose::Eat(..) | Pose::Rub(..))
    {
        return;
    }
    let time = std::time::Instant::now();
    let point = Point {
        x: lp as i16 as i32,
        y: (lp >> 16) as i16 as i32,
    };
    let distance = if let Some((prev, t)) = s.stroke {
        if t.elapsed().as_millis() < 450 {
            s.distance + (point.x - prev.x).abs() + (point.y - prev.y).abs()
        } else {
            0
        }
    } else {
        0
    };
    let reward = distance >= s.side && s.last_rub.is_none_or(|t| t.elapsed().as_secs() >= 2);
    edit(|s| {
        s.stroke = Some((point, time));
        s.distance = if reward { 0 } else { distance };
        if reward {
            s.last_rub = Some(time)
        }
    });
    if reward {
        act(h, Action::Rub)
    }
}
unsafe fn roam(h: Handle) -> Pose {
    edit(|s| s.visit = None);
    let s = state();
    let at = pos(h);
    let area = monitor(center(at, s.side)).work;
    let range_x = (area.right - area.left - s.side).max(0);
    let range_y = (area.bottom - area.top - s.side).max(0);
    let destinations = [
        (22, 35),
        (78, 14),
        (90, 78),
        (34, 86),
        (46, 12),
        (87, 39),
        (17, 61),
        (61, 92),
        (46, 52),
    ];
    for i in 0..destinations.len() {
        let (x, y) = destinations[(s.walk as usize + i) % destinations.len()];
        let goal = Point {
            x: area.left + range_x * x / 100,
            y: area.top + range_y * y / 100,
        };
        let (start, end) = route::plan(at, goal, area, s.side);
        if start != at {
            SetWindowPos(h, 0, start.x, start.y, 0, 0, MOVE_ONLY);
        }
        if route::distance(start, end) > s.side as f64 * 0.65 {
            edit(|s| s.walk = s.walk.wrapping_add(1 + i as u32));
            return Pose::Trot(0, end.x > start.x);
        }
    }
    Pose::Idle
}
unsafe fn animate(h: Handle) {
    let s = state();
    if s.page == Page::Alarm {
        focus::climb(h);
        return;
    }
    if s.clock.active() {
        return;
    }
    let shiny = s
        .profile
        .is_some_and(|p| crate::sprite::is_shiny(journal::seed(s.kind, p.seed), s.kind));
    if shiny {
        edit(|s| s.sparkle = s.sparkle.wrapping_add(1) % 6);
    }
    let next = match s.pose {
        Pose::Trot(i, right) if behavior::may_roam(s) && !fullscreen(h) => {
            let at = pos(h);
            let pt = cursor();
            let mid = center(at, s.side);
            if (pt.x - mid.x).abs() < s.side / 2 + 6 && (pt.y - mid.y).abs() < s.side / 2 + 6 {
                Pose::Idle
            } else if let Some(v) = s.visit {
                let (p, gait) = v.step(at, s.side, monitor(mid).work, pt, i, h);
                draw(h, p, s.side, gait);
                gait
            } else if route::changed() {
                roam(h)
            } else {
                let stride = scale(progress::nature(s.kind).pace + 3, GetDpiForWindow(h));
                let (p, done) = route::next(at, stride as f64, s.side);
                let facing = if at.x == p.x { right } else { p.x > at.x };
                let gait = if !friends::separated(p, s.side, h) {
                    return pose(h, Pose::Idle);
                } else if done {
                    Pose::Idle
                } else {
                    Pose::Trot(i.wrapping_add(1), facing)
                };
                draw(h, p, s.side, gait);
                gait
            }
        }
        Pose::Idle => {
            if fullscreen(h) && !s.panel_open {
                SetTimer(h, ANIMATE, 10000, 0);
                return;
            }
            if shiny {
                let tick = s.sparkle_tick.wrapping_add(1) % 3;
                edit(|s| s.sparkle_tick = tick);
                if tick != 0 {
                    draw(h, pos(h), s.side, Pose::Idle);
                    arm(h);
                    return;
                }
            }
            edit(|s| s.care.advance(now()));
            let mobile = behavior::may_roam(s)
                && s.rest_until.is_none_or(|t| std::time::Instant::now() >= t);
            let at = pos(h);
            match behavior::idle(s.kind, at, s.side, mobile) {
                behavior::Choice::Stay(p) => p,
                behavior::Choice::Go(v) => {
                    edit(|s| s.visit = Some(v));
                    v.start(at)
                }
            }
        }
        other => behavior::next_frame(other).unwrap_or(Pose::Idle),
    };
    pose(h, next)
}

unsafe fn notify(h: Handle, action: u32) -> bool {
    let mut n: Notify = zeroed();
    n.size = size_of::<Notify>() as u32;
    n.window = h;
    n.id = 1;
    n.flags = 7;
    n.icon = state().icon;
    n.callback = TRAY;
    let tip = wide(&format!(
        "Tamagachi | {} the {} | Click for food and fetch",
        names::label(state().kind),
        state().kind.label()
    ));
    n.tip[..tip.len()].copy_from_slice(&tip);
    let ok = Shell_NotifyIconW(action, &mut n) != 0;
    #[cfg(test)]
    if !ok {
        println!(
            "Tray operation {action}: {}",
            std::io::Error::last_os_error()
        );
    }
    ok
}
unsafe fn connect(h: Handle) {
    KillTimer(h, RECONNECT);
    let ok = notify(h, 0) || notify(h, 1);
    edit(|s| s.tray = ok);
    if !ok {
        if state().hidden {
            show(h, true)
        }
        SetTimer(h, RECONNECT, 10000, 0);
    }
}
unsafe fn show(h: Handle, visible: bool) {
    social::cancel();
    if !visible && !state().tray {
        return;
    }
    fetch::stop();
    drop_pet(h);
    if !visible {
        panel::close()
    }
    edit(|s| s.hidden = !visible);
    friends::sync();
    if visible {
        reposition(h, false, GetDpiForWindow(h));
        ShowWindow(h, SW_SHOWNOACTIVATE);
    } else {
        ShowWindow(h, 0);
    }
    layer(h);
    pose(h, Pose::Idle)
}
// Changing the preferred layer should not stop fetch or dismiss a timer alert.
// A drag, fetch or an alarm can still lift the selected pet temporarily.
unsafe fn set_pet_layer(h: Handle, above: bool) {
    edit(|s| s.on_top = above);
    if above && state().hidden {
        show(h, true);
    } else {
        friends::update_layers();
    }
    store_care();
    let s = state();
    if !above && s.panel_open && s.page == Page::Care && s.game.is_none() && !s.picker {
        // The care panel normally holds its owner on top while open.
        panel::close();
    } else {
        layer(h);
        if s.panel_open {
            panel::paint(h);
        }
    }
}
unsafe fn command(h: Handle, id: u32) {
    if id == 87 {
        panel::keyboard::begin(h);
        return;
    }
    if state().profile.is_none() && !matches!(id, 0 | 7 | 20 | 25 | 26 | 28 | 30..=35) {
        edit(|s| s.picker = true);
        panel::open(h);
        return;
    }
    if id == 0 {
        return;
    }
    if matches!(id, KEEP_ABOVE | PET_LAYER) {
        let s = state();
        set_pet_layer(h, !s.on_top || (id == PET_LAYER && s.hidden));
        return;
    }
    social::cancel();
    if state().page == Page::Alarm && !matches!(id, 47..=49 | 46 | 7) {
        focus::control(h, 46);
        if id == 20 {
            return;
        }
    }
    if state().page != Page::Care && !matches!(id, 40..=53 | 20) {
        panel::close();
    }
    if id != 0 {
        KillTimer(h, DISMISS);
        fetch::stop();
    }
    match id {
        100..=105 => {
            panel::close();
            let s = state();
            let kind = Species::ALL[(id - 100) as usize];
            let at = pos(h);
            friends::pull(
                kind,
                Point {
                    x: at.x + s.side * 2,
                    y: at.y + s.side / 2,
                },
            );
            return;
        }
        90..=93 => {
            let mut prefs = state().settings;
            let saved = prefs.toggle(id);
            edit(|s| {
                s.settings = prefs;
                s.save_error |= !saved;
            });
            if state().game.is_none() && !state().clock.active() {
                pose(h, Pose::Idle);
            }
            friends::sync();
            social::changed();
            panel::paint(h);
            return;
        }
        86 => {
            life::memorial(h);
            return;
        }
        85 => {
            if let Some(p) = state().profile {
                let k = state().detail.filter(|&k| p.allowed(k)).unwrap_or(p.active);
                edit(|s| s.modal = true);
                MessageBoxW(
                    h,
                    wide(&journal::summary(p, k)).as_ptr(),
                    wide("Pet journal   ·   Personality scores out of 15").as_ptr(),
                    0,
                );
                edit(|s| s.modal = false);
            }
            return;
        }
        70..=73 => {
            panel::close();
            if !social::start(Some(social::ACTIVITIES[(id - 70) as usize])) {
                edit(|s| s.note = "Give two pets more room.");
                panel::open(h);
            }
            return;
        }
        80..=84 => {
            panel::close();
            if !state().paused && !state().clock.active() && !state().hidden {
                pose(h, Pose::Act(Trick::SOLO[(id - 80) as usize], 0, false));
            }
            return;
        }
        61 => {
            friends::clear(true);
            return;
        }
        60 => {
            panel::close();
            biome::toggle();
            return;
        }
        40..=53 => {
            focus::control(h, id);
            return;
        }
        25 => {
            if state().hidden {
                show(h, true)
            }
            KillTimer(h, PLAY);
            edit(|s| {
                if s.detail.is_some() {
                    s.picker = true;
                } else {
                    s.picker = s.profile.is_none() || !s.picker;
                }
                s.detail = None;
                s.game = None;
                s.note = "";
            });
            panel::open(h);
        }
        26 => {
            if let Some(kind) = state().detail {
                choose(h, kind);
            }
        }
        27 => {
            edit(|s| {
                s.picker = true;
                s.detail = Some(s.kind)
            });
            panel::open(h);
        }
        28 => {
            if !state().panel_open {
                command(h, 24);
            }
            KillTimer(h, DISMISS);
            edit(|s| s.modal = true);
            names::prompt(h);
            edit(|s| s.modal = false);
        }
        30..=35 => {
            edit(|s| s.detail = Some(Species::ALL[(id - 30) as usize]));
            panel::paint(h);
        }
        10 | 11 | 13 | 110..=113 => {
            if state().hidden {
                show(h, true)
            }
            let quick = !state().panel_open;
            panel::open(h);
            command(h, 21);
            let flavor = id
                .checked_sub(110)
                .map(|i| crate::genome::TREATS[i as usize]);
            let action = match id {
                10 => Action::Meal,
                13 => Action::Rest,
                _ => Action::Treat,
            };
            apply_care(h, action, flavor);
            if quick {
                SetTimer(h, DISMISS, 3600, 0);
            }
        }
        12 => fetch::start(h),
        16 => {
            panel::close();
            show(h, true);
            let s = state();
            let p = cursor();
            // The tray may be on a different monitor.
            let at = route::safe(
                Point {
                    x: p.x - s.side / 2,
                    y: p.y - s.side / 2,
                },
                monitor(p).work,
                s.side,
            );
            SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
            edit(|s| {
                s.rest_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(6))
            });
            layer(h);
        }
        17 => {}
        18 => {
            panel::close();
            if state().hidden {
                show(h, true);
            }
            edit(|s| {
                s.paused = false;
                s.stay = false;
                s.rest_until = None;
            });
            let gait = roam(h);
            pose(h, gait);
        }
        14 => edit(|s| s.stay = !s.stay),
        20 if state().profile.is_none() => {
            DestroyWindow(h);
        }
        20 => panel::close(),
        21 => {
            KillTimer(h, PLAY);
            edit(|s| {
                s.picker = false;
                s.detail = None;
                s.game = None;
                s.note = ""
            });
            panel::paint(h);
        }
        23 => {
            connect(h);
            let body = if state().tray {
                "Windows accepted the tray icon. Check the hidden icons arrow beside the clock."
            } else {
                "Windows blocked the tray icon. Right-click your pet for all controls. Hide is disabled until Windows accepts it."
            };
            MessageBoxW(
                h,
                wide(body).as_ptr(),
                wide("Tamagachi tray").as_ptr(),
                0x40,
            );
        }
        24 => {
            command(h, 21);
            if state().hidden {
                show(h, true)
            }
            panel::open(h);
        }
        1 => show(h, state().hidden),
        2 => {
            edit(|s| s.paused = !s.paused);
            pose(h, Pose::Idle)
        }
        3 => {
            reposition(h, true, GetDpiForSystem());
            show(h, true)
        }
        4..=6 => {
            edit(|s| s.size = (id - 4) as usize);
            reposition(h, false, GetDpiForWindow(h))
        }
        7 => {
            DestroyWindow(h);
        }
        _ => {}
    }
    let s = state();
    if s.ready
        && s.panel_open
        && s.profile.is_some()
        && !s.picker
        && s.game.is_none()
        && !matches!(id, 10 | 11 | 13)
    {
        SetTimer(h, DISMISS, 12000, 0);
    }
    if matches!(id, 2..=6 | 14 | 18) {
        friends::sync();
    }
    if matches!(id, 4..=6 | 14 | 18) {
        store_care();
    }
}
unsafe fn build_menu(s: State) -> Handle {
    let popup = CreatePopupMenu();
    if popup == 0 {
        return 0;
    }
    let item = |id, flags, label: &str| {
        AppendMenuW(popup, flags, id, wide(label).as_ptr());
    };
    if s.profile.is_none() {
        item(24, 0, "Choose main pet");
    } else {
        item(
            PET_LAYER as usize,
            0,
            if s.on_top && !s.hidden {
                "&Send pets to back"
            } else {
                "Bring pets to fr&ont"
            },
        );
        item(0, 0x800, "");
        if s.game.is_some() {
            item(17, 0, "End fetch");
        }
        item(10, 0, "Feed a &meal");
        item(11, 0, "Give a surprise treat");
        item(12, 0, "Play &fetch");
        item(13, 0, "Take a &nap");
        let submenu = |label: &str, base: usize, items: &[&str], enabled: bool| {
            let list = CreatePopupMenu();
            if list != 0 {
                for (i, name) in items.iter().enumerate() {
                    AppendMenuW(list, 0, base + i, wide(name).as_ptr());
                }
                item(list as usize, if enabled { 0x10 } else { 0x13 }, label)
            }
        };
        submenu("Choose a &treat", 110, &crate::genome::TREATS, true);
        submenu(
            "Show a trick",
            80,
            &["Stretch", "Sneeze", "Scratch", "Roll over", "Chase tail"],
            !s.paused && !s.hidden && !s.clock.active() && s.game.is_none(),
        );
        if friends::any() {
            submenu(
                "Play together",
                70,
                &["Chase", "High five", "Cuddle", "Nap together"],
                social::available(s),
            );
        }
        item(40, 0, "&Pomodoro timer");
        item(
            60,
            if biome::bounds().is_some() { 8 } else { 0 },
            "&Biome widget",
        );
        if friends::any() {
            item(61, 0, "Return friends to biome");
        }
        item(50, if !s.clock.quiet { 8 } else { 0 }, "Care reminders");
        item(0, 0x800, "");
        item(24, 0, "&Care and stats");
        item(25, 0, "&Pets and quests");
        item(85, 0, "Pet &journal and friendships");
        let list = CreatePopupMenu();
        if list != 0 {
            for k in Species::ALL {
                if s.profile.is_some_and(|p| p.allowed(k)) {
                    AppendMenuW(
                        list,
                        if s.kind == k { 3 } else { 0 },
                        100 + k as usize,
                        wide(&names::label(k).replace('&', "&&")).as_ptr(),
                    );
                }
            }
            item(list as usize, 0x10, "Bring a friend outside");
        }
        item(86, 0, "Memorial");
        item(28, 0, "Rename pet…");
        item(0, 0x800, "");
        item(18, 0, "&Roam now");
        item(16, 0, "Move pet here");
        let options = CreatePopupMenu();
        if options != 0 {
            let opt = |id, flags, label: &str| {
                AppendMenuW(options, flags, id, wide(label).as_ptr());
            };
            opt(
                KEEP_ABOVE as usize,
                if s.on_top { 8 } else { 0 },
                "Keep above apps",
            );
            opt(14, if s.stay { 8 } else { 0 }, "Stay in place");
            opt(2, if s.paused { 8 } else { 0 }, "Pause motion");
            opt(3, 0, "Reset position");
            for (id, label) in [
                (90, "Quiet play"),
                (91, "Reduce motion"),
                (92, "Opaque high contrast"),
                (93, "Ledge jumps"),
            ] {
                opt(
                    id as usize,
                    if s.settings.enabled(id) { 8 } else { 0 },
                    label,
                );
            }
            opt(0, 0x800, "");
            for (i, name) in ["Small", "Medium", "Large"].iter().enumerate() {
                opt(4 + i, if s.size == i { 8 } else { 0 }, name);
            }
            opt(0, 0x800, "");
            opt(23, 0, "Check tray icon");
            item(options as usize, 0x10, "Size and movement");
        }
        item(
            1,
            if s.tray { 0 } else { 3 },
            if s.hidden { "Show pet" } else { "Hide pet" },
        );
    }
    item(0, 0x800, "");
    item(87, 0, "&Keyboard controls");
    item(7, 0, "E&xit Tamagachi");
    popup
}
unsafe fn menu(h: Handle) {
    social::cancel();
    KillTimer(h, DISMISS);
    let popup = build_menu(state());
    if popup == 0 {
        return;
    }
    let p = cursor();
    // Only an explicit context menu requests foreground for keyboard dismissal.
    SetForegroundWindow(h);
    edit(|s| s.modal = true);
    let choice = TrackPopupMenu(popup, 0x100 | 2, p.x, p.y, 0, h, null());
    edit(|s| s.modal = false);
    DestroyMenu(popup);
    PostMessageW(h, 0, 0, 0);
    command(h, choice);
    if state().ready {
        layer(h);
    }
}
unsafe extern "system" fn window(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    let s = state();
    if !s.ready {
        return DefWindowProcW(h, msg, wp, lp);
    }
    match msg {
        0x100 if s.panel_open => panel::keyboard::key(wp),
        0x21 => return 3, // WM_MOUSEACTIVATE -> MA_NOACTIVATE
        0x200 if s.grab.is_some() => drag_to(h, cursor()),
        0x200 => rub(h, lp),
        DOWN => grab(h, cursor()),
        UP => {
            drag_to(h, cursor());
            drop_pet(h)
        }
        RIGHT_UP => menu(h),
        // Reopening the app provides access to the layer button even when
        // the tray is unavailable and every pet is behind another window.
        REVEAL => {
            if s.page == Page::Alarm {
                focus::reveal(h);
            } else {
                command(h, 24);
            }
        }
        TRAY => match lp as u32 {
            UP | RIGHT_UP | 0x7b => menu(h),
            _ => {}
        },
        WM_TIMER => match wp {
            DISMISS => {
                KillTimer(h, DISMISS);
                if s.panel_open && !s.picker && s.game.is_none() && !s.save_error {
                    let p = cursor();
                    let mut r = Rect::default();
                    if GetWindowRect(s.panel, &mut r) != 0
                        && p.x >= r.left
                        && p.x < r.right
                        && p.y >= r.top
                        && p.y < r.bottom
                    {
                        SetTimer(h, DISMISS, 2600, 0);
                    } else {
                        panel::close();
                    }
                }
            }
            CLOCK => focus::tick(h),
            HABITS => {
                SetTimer(h, HABITS, 180000, 0);
                if !life::check(h) {
                    routines::check(h);
                }
            }
            END_FETCH => fetch::stop(),
            DRAG => {
                let primary = if GetSystemMetrics(23) != 0 { 2 } else { 1 };
                let mut p = Point::default();
                if GetCursorPos(&mut p) == 0 {
                    drop_pet(h)
                } else {
                    drag_to(h, p);
                    if GetAsyncKeyState(primary) >= 0 {
                        drop_pet(h)
                    }
                }
            }
            PLAY if s.game.is_some() => fetch::tick(h),
            REFRESH if s.panel_open => {
                edit(|s| s.care.advance(now()));
                panel::paint(h)
            }
            SOCIAL => social::tick(),
            ANIMATE
                if !social::paired(h)
                    && s.game.is_none()
                    && !s.paused
                    && !s.hidden
                    && s.grab.is_none() =>
            {
                animate(h)
            }
            RECONNECT => connect(h),
            _ => {}
        },
        0x1f => drop_pet(h), // WM_CANCELMODE
        0x2e0 => {
            social::cancel();
            let s = state();
            fetch::stop();
            // WM_DPICHANGED
            let r = *(lp as *const Rect);
            let side = scale(SIZES[s.size], (wp & 0xffff) as u32);
            let at = if let Some(mut g) = s.grab {
                g.offset.x = g.offset.x * side / s.side;
                g.offset.y = g.offset.y * side / s.side;
                edit(|st| st.grab = Some(g));
                let pt = cursor();
                Point {
                    x: pt.x - g.offset.x,
                    y: pt.y - g.offset.y,
                }
            } else {
                let p = Point {
                    x: r.left,
                    y: r.top,
                };
                route::safe(p, monitor(center(p, side)).work, side)
            };
            draw(h, at, side, s.pose);
        }
        0x7e | 0x1a => {
            social::cancel();
            fetch::stop();
            reposition(h, false, GetDpiForWindow(h));
            layer(h);
        }
        0x10 => {
            DestroyWindow(h);
        }
        2 => {
            // WM_DESTROY
            social::cancel();
            biome::close();
            friends::clear(false);
            edit(|st| st.ready = false);
            notify(h, 2);
            if s.class_icon != s.icon {
                DestroyIcon(s.icon);
            }
            DestroyIcon(s.class_icon);
            PostQuitMessage(0);
        }
        _ if msg == s.restore_msg && msg != 0 => {
            connect(h);
            layer(h);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe fn open() -> Result<Handle, &'static str> {
    let instance = GetModuleHandleW(null());
    let name = wide(CLASS);
    let profile = {
        let path = crate::save::path().ok_or("Cannot open the local pet folder.")?;
        names::load(&path);
        crate::save::profile(&path)
            .map_err(|_| "Your pet save could not be read. It has been left in place.")?
    };
    if let Some(p) = profile {
        journal::load(&crate::save::path().ok_or("Missing save folder.")?, p.seed).map_err(
            |_| "Could not verify your pet identities. Your pets have been left in place.",
        )?;
    }
    let kind = profile.map(|p| p.active).unwrap_or_default();
    let size = profile.map(|p| p.size).unwrap_or(1);
    edit(|s| s.kind = kind);
    let icon = drawing::tray_icon();
    if icon == 0 {
        return Err("Could not draw the tray icon.");
    }
    let class = Class {
        style: 0,
        proc: window,
        class_extra: 0,
        window_extra: 0,
        instance,
        icon,
        cursor: LoadCursorW(0, 32649),
        background: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    if RegisterClassW(&class) == 0 {
        DestroyIcon(icon);
        return Err("Could not register the pet window.");
    }
    let side = scale(SIZES[size], GetDpiForSystem());
    let work = monitor(Point::default()).work;
    let at = route::safe(
        Point {
            x: work.right - side - 32,
            y: work.bottom - side - 10,
        },
        work,
        side,
    );
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        name.as_ptr(),
        wide(NAME).as_ptr(),
        0x80000000,
        at.x,
        at.y,
        side,
        side,
        0,
        0,
        instance,
        null(),
    );
    if h == 0 {
        DestroyIcon(icon);
        return Err("Could not create the pet window.");
    }
    let (care, save_error) = if profile.is_some() {
        read_care(kind as u8)
    } else {
        (Care::default(), false)
    };
    if save_error {
        DestroyWindow(h);
        DestroyIcon(icon);
        return Err("Unable to read pet care. Existing progress was preserved.");
    }
    let restore_msg = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
    edit(|s| {
        *s = State {
            icon,
            restore_msg,
            kind,
            class_icon: icon,
            owner: h,
            settings: settings::Settings::load(),
            clock: focus::Clock::load(),
            care,
            save_error,
            side,
            size,
            profile,
            picker: profile.is_none(),
            on_top: profile.is_some_and(|p| p.above),
            stay: profile.is_some_and(|p| p.stay),
            ..State::default()
        }
    });
    if !draw(h, at, side, Pose::Idle) {
        DestroyWindow(h);
        DestroyIcon(icon);
        return Err("Windows could not display your pet.");
    }
    edit(|s| s.ready = true);
    connect(h);
    SetTimer(h, HABITS, 18000, 0);
    if profile.is_none() {
        panel::open(h);
        if state().panel == 0 {
            DestroyWindow(h);
            return Err("Could not display your starter selection.");
        }
    } else {
        ShowWindow(h, SW_SHOWNOACTIVATE);
        layer(h);
        arm(h);
        biome::restore();
        friends::restore();
        if state().clock.active() {
            SetTimer(h, CLOCK, 1000, 0);
            focus::tick(h);
        }
    }
    Ok(h)
}
// A second launch should wake only the instance holding our session lock.
// The auto-reset event also remembers a request made while windows are loading.
unsafe fn next_message(h: Handle, reveal: &mut Handle, m: &mut Message) -> bool {
    const QS_ALLINPUT: u32 = 0x04ff;
    const MWMO_INPUTAVAILABLE: u32 = 4;
    const PM_REMOVE: u32 = 1;
    const WM_QUIT: u32 = 0x12;
    while *reveal != 0 {
        match MsgWaitForMultipleObjectsEx(1, reveal, u32::MAX, QS_ALLINPUT, MWMO_INPUTAVAILABLE) {
            0 => {
                PostMessageW(h, REVEAL, 0, 0);
            }
            1 => {
                // A sent message may wake us without leaving anything queued.
                if PeekMessageW(m, 0, 0, 0, PM_REMOVE) != 0 {
                    return m.msg != WM_QUIT;
                }
            }
            // Fall back to the ordinary message loop if the event wait fails.
            _ => *reveal = 0,
        }
    }
    GetMessageW(m, 0, 0, 0) > 0
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let reveal = CreateEventW(
            null(),
            0,
            0,
            wide(r"Local\Tamagachi.Pip.Reveal.v4").as_ptr(),
        );
        let name = wide(r"Local\Tamagachi.Pip.v4");
        let lock = CreateMutexW(null(), 0, name.as_ptr());
        if lock != 0 && GetLastError() == 183 {
            if reveal != 0 {
                SetEvent(reveal);
            }
        } else {
            desktop::start();
            match open() {
                Ok(h) => {
                    let mut event = reveal;
                    let mut m: Message = zeroed();
                    while next_message(h, &mut event, &mut m) {
                        TranslateMessage(&m);
                        DispatchMessageW(&m);
                    }
                }
                Err(reason) => {
                    MessageBoxW(0, wide(reason).as_ptr(), wide(NAME).as_ptr(), 0x10);
                }
            }
        }
        if lock != 0 {
            CloseHandle(lock);
        }
        if reveal != 0 {
            CloseHandle(reveal);
        }
    }
}
#[cfg(test)]
mod tests;
