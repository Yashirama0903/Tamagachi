//! One UI thread owns the window. State is copied across callbacks so a nested
//! Win32 message never holds a mutable borrow through a call into user32.
mod drawing;
mod panel;
use crate::care::{now, Action, Care, Fetch};
const PLAY: usize = 4;
const WELCOME: usize = 6;
const REFRESH: usize = 5;
mod ffi;
use crate::sprite::{Pose, Species};
use ffi::*;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::null,
};

const CLASS: &str = "Tamagachi.Pip.Overlay.v2";
const NAME: &str = "Tamagachi";
const TRAY: u32 = 0x8001;
const REVEAL: u32 = 0x8002;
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
const SIZES: [i32; 3] = [96, 144, 192];

#[derive(Clone, Copy, Default)]
struct Grab {
    start: Point,
    offset: Point,
    moved: bool,
}
#[derive(Clone, Copy, Default)]
struct State {
    owner: Handle,
    panel: Handle,
    panel_open: bool,
    picker: bool,
    kind: Species,
    sessions: [Option<Care>; 6],
    care: Care,
    save_error: bool,
    game: Option<Fetch>,
    note: &'static str,
    cycle: u32,
    stay: bool,
    forward: bool,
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
unsafe fn fullscreen(h: Handle) -> bool {
    let fg = GetForegroundWindow();
    if fg == 0 || fg == h || fg == GetDesktopWindow() || fg == GetShellWindow() {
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
    if s.paused || s.hidden || s.grab.is_some() {
        return;
    }
    let delay = match s.pose {
        Pose::Blink => 145,
        Pose::Happy => 850,
        Pose::Eat(..) => 170,
        Pose::Nap(_) => 420,
        Pose::Trot(..) => 60,
        Pose::Wag(_) => {
            if s.kind == Species::Dog {
                86
            } else {
                132
            }
        }
        Pose::Bounce(_) => 86,
        Pose::Hungry(_) => 320,
        Pose::Fetch(..) => 93,
        Pose::Rub(_) => 141,
        _ => [1800, 1420, 1200, 2400, 1650, 1320][s.kind as usize],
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
    draw(h, clamp(p, r, side), side, s.pose);
    panel::paint(h);
}
unsafe fn grab(h: Handle, p: Point) {
    let here = pos(h);
    let offset = Point {
        x: p.x - here.x,
        y: p.y - here.y,
    };
    edit(|s| {
        s.grab = Some(Grab {
            start: p,
            offset,
            moved: false,
        })
    });
    if !state().paused {
        pose(h, Pose::Picked)
    }
    // A no-activate window can't rely on foreground capture outside its bounds.
    // Poll only while held, never while idle.
    SetTimer(h, DRAG, 16, 0);
}
unsafe fn drag_to(h: Handle, p: Point) {
    let Some(mut g) = state().grab else { return };
    if !g.moved && (p.x - g.start.x).abs() < 4 && (p.y - g.start.y).abs() < 4 {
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
    edit(|s| s.grab = None);
    let p = pos(h);
    let side = state().side;
    let at = clamp(p, monitor(center(p, side)).work, side);
    SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
    pose(
        h,
        if g.moved || state().paused {
            Pose::Idle
        } else {
            Pose::Happy
        },
    );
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
    if cfg!(test) {
        return (Care::default(), false);
    }
    let result = crate::save::path()
        .ok_or(())
        .and_then(|p| crate::save::access(&p, slot, None));
    let failed = result.is_err();
    let mut care = result.ok().flatten().unwrap_or_default();
    care.advance(now());
    (care, failed)
}
fn store_care() {
    if cfg!(test) {
        return;
    }
    let s = state();
    let failed = crate::save::path()
        .ok_or(())
        .and_then(|p| crate::save::access(&p, s.kind as u8, Some(s.care)))
        .is_err();
    edit(|s| s.save_error = failed)
}
fn last_pet() -> Species {
    if cfg!(test) {
        return Species::default();
    }
    crate::save::path()
        .and_then(|p| std::fs::read(p.with_file_name("active.pet")).ok())
        .and_then(|b| Species::ALL.get(*b.first()? as usize).copied())
        .unwrap_or_default()
}
unsafe fn choose(h: Handle, kind: Species) {
    let old = state();
    edit(|s| s.sessions[s.kind as usize] = Some(s.care));
    let (mut care, error) = state().sessions[kind as usize]
        .map(|c| (c, false))
        .unwrap_or_else(|| read_care(kind as u8));
    care.advance(now());
    edit(|s| {
        s.care = care;
        s.save_error = error;
        s.kind = kind;
        s.picker = false;
        s.note = "";
        s.cycle = 0;
        s.stroke = None;
        s.distance = 0;
    });
    if !error && !cfg!(test) {
        store_care();
        if !state().save_error
            && crate::save::path().is_none_or(|p| {
                std::fs::write(p.with_file_name("active.pet"), [kind as u8]).is_err()
            })
        {
            edit(|s| s.save_error = true)
        }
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
    panel::paint(h);
}
unsafe fn act(h: Handle, action: Action) {
    if state().hidden {
        show(h, true)
    }
    let mut care = state().care;
    care.advance(now());
    let skip = matches!(action, Action::Meal | Action::Treat) && care.full == 100;
    let msg = care.apply(action);
    edit(|s| {
        s.care = care;
        s.note = msg;
    });
    store_care();
    let p = if skip || state().paused {
        Pose::Idle
    } else {
        match action {
            Action::Meal => Pose::Eat(0, false),
            Action::Treat => Pose::Eat(0, true),
            Action::Rest => Pose::Nap(0),
            Action::Rub => Pose::Rub(0),
            Action::Throw(hit) => Pose::Fetch(0, hit),
        }
    };
    pose(h, p);
    panel::paint(h);
}
unsafe fn play(h: Handle) {
    if state().hidden {
        show(h, true)
    }
    panel::open(h);
    edit(|s| {
        s.picker = false;
        s.game = Some(Fetch::default());
        s.note = "Ready? Three throws!";
    });
    panel::paint(h);
    SetTimer(h, PLAY, 40, 0);
}
unsafe fn toss(h: Handle) {
    let Some(mut f) = state().game else { return };
    if f.cooldown > 0 {
        return;
    }
    if f.throws >= 3 {
        play(h);
        return;
    }
    if let Some(hit) = f.toss() {
        edit(|s| s.game = Some(f));
        act(h, Action::Throw(hit));
    }
}
unsafe fn rub(h: Handle, lp: isize) {
    let s = state();
    if s.picker
        || s.grab.is_some()
        || s.game.is_some()
        || matches!(s.pose, Pose::Eat(..) | Pose::Fetch(..) | Pose::Rub(..))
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
unsafe fn animate(h: Handle) {
    let s = state();
    let next = match s.pose {
        Pose::Eat(i, t) if i < 7 => Pose::Eat(i + 1, t),
        Pose::Eat(..) => Pose::Happy,
        Pose::Rub(i) if i < 6 => Pose::Rub(i + 1),
        Pose::Fetch(i, t) if i < 9 => Pose::Fetch(i + 1, t),
        Pose::Fetch(_, true) => Pose::Happy,
        Pose::Nap(i) if i < 7 => Pose::Nap(i + 1),
        Pose::Wag(i) if i < 7 => Pose::Wag(i + 1),
        Pose::Hungry(i) if i < 4 => Pose::Hungry(i + 1),
        Pose::Bounce(i) if i < 9 => Pose::Bounce(i + 1),
        Pose::Trot(i, right) if i < 17 && !s.panel_open && !s.stay => {
            let at = pos(h);
            let r = monitor(center(at, s.side)).work;
            let pt = cursor();
            if (pt.x - at.x).abs() < s.side + 30 && (pt.y - at.y).abs() < s.side + 30 {
                Pose::Idle
            } else {
                let x = at.x + (if right { 1 } else { -1 }) * (s.side / 22).max(2);
                let p = clamp(Point { x, y: at.y }, r, s.side);
                SetWindowPos(h, 0, p.x, p.y, 0, 0, MOVE_ONLY);
                Pose::Trot(i + 1, right)
            }
        }
        Pose::Idle => {
            if fullscreen(h) {
                SetTimer(h, ANIMATE, 10000, 0);
                return;
            }
            edit(|s| {
                s.care.advance(now());
                s.cycle = s.cycle.wrapping_add(1)
            });
            let step = s.cycle % 9;
            if s.care.full < 24 && step % 3 == 0 {
                Pose::Hungry(0)
            } else if s.care.energy < 20 && step % 4 == 0 {
                Pose::Nap(0)
            } else {
                match step {
                    1 | 5 if !s.stay && !s.panel_open => {
                        let at = pos(h);
                        let r = monitor(center(at, s.side)).work;
                        let right =
                            at.x - s.side < r.left || (at.x + s.side * 2 < r.right && s.forward);
                        edit(|s| {
                            s.forward = !(right && at.x + s.side * 3 >= r.right)
                                && (right || at.x - s.side * 2 < r.left)
                        });
                        Pose::Trot(0, right)
                    }
                    2 | 7 => Pose::Bounce(0),
                    3 | 6 => Pose::Blink,
                    _ => Pose::Wag(0),
                }
            }
        }
        _ => Pose::Idle,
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
        "Tamagachi | {} the {} | Right-click for options",
        state().kind.name(),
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
    if !visible && !state().tray {
        return;
    }
    drop_pet(h);
    if !visible {
        panel::close()
    }
    edit(|s| s.hidden = !visible);
    if visible {
        reposition(h, false, GetDpiForWindow(h));
        ShowWindow(h, SW_SHOWNOACTIVATE);
    } else {
        ShowWindow(h, 0);
    }
    pose(h, Pose::Idle)
}
unsafe fn command(h: Handle, id: u32) {
    match id {
        25 => {
            if state().hidden {
                show(h, true)
            }
            KillTimer(h, PLAY);
            edit(|s| {
                s.picker = !s.picker;
                s.game = None;
                s.note = "";
            });
            panel::open(h);
        }
        30..=35 => choose(h, Species::ALL[(id - 30) as usize]),
        10 | 11 | 13 => {
            if state().hidden {
                show(h, true)
            }
            panel::open(h);
            command(h, 21);
            act(
                h,
                match id {
                    10 => Action::Meal,
                    11 => Action::Treat,
                    _ => Action::Rest,
                },
            )
        }
        12 => play(h),
        14 => edit(|s| s.stay = !s.stay),
        20 => panel::close(),
        21 => {
            KillTimer(h, PLAY);
            edit(|s| {
                s.picker = false;
                s.game = None;
                s.note = ""
            });
            panel::paint(h);
        }
        22 => toss(h),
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
}
unsafe fn menu(h: Handle) {
    let s = state();
    let popup = CreatePopupMenu();
    if popup == 0 {
        return;
    }
    let item = |id, flags, label: &str| {
        AppendMenuW(popup, flags, id, wide(label).as_ptr());
    };
    item(24, 0, "&Care and stats");
    item(10, 0, "Feed a &meal");
    item(11, 0, "Give a &treat");
    item(12, 0, "Play &fetch");
    item(13, 0, "Take a &nap");
    item(25, 0, "Choose &pet…");
    item(14, if s.stay { 8 } else { 0 }, "Stay in place");
    item(23, 0, "Check tray icon");
    item(0, 0x800, "");
    item(
        1,
        if s.tray { 0 } else { 3 },
        if s.hidden { "&Show pet" } else { "&Hide pet" },
    );
    item(2, if s.paused { 8 } else { 0 }, "&Pause motion");
    item(3, 0, "&Reset position");
    item(0, 0x800, "");
    for (i, label) in ["S&mall", "&Regular", "&Large"].iter().enumerate() {
        item(i + 4, if i == s.size { 8 } else { 0 }, label)
    }
    item(0, 0x800, "");
    item(7, 0, "E&xit Tamagachi");
    let p = cursor();
    // Only an explicit context menu requests foreground for keyboard dismissal.
    SetForegroundWindow(h);
    let choice = TrackPopupMenu(popup, 0x100 | 2, p.x, p.y, 0, h, null());
    DestroyMenu(popup);
    PostMessageW(h, 0, 0, 0);
    command(h, choice)
}
unsafe extern "system" fn window(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    let s = state();
    if !s.ready {
        return DefWindowProcW(h, msg, wp, lp);
    }
    match msg {
        0x21 => return 3, // WM_MOUSEACTIVATE -> MA_NOACTIVATE
        0x200 => rub(h, lp),
        DOWN => grab(h, cursor()),
        UP => {
            drag_to(h, cursor());
            drop_pet(h)
        }
        RIGHT_UP => menu(h),
        REVEAL => command(h, 3),
        TRAY => match lp as u32 {
            UP => command(h, 1),
            RIGHT_UP | 0x7b => menu(h),
            _ => {}
        },
        WM_TIMER => match wp {
            WELCOME => {
                KillTimer(h, WELCOME);
                if s.panel_open && !s.picker && s.game.is_none() && s.note.is_empty() {
                    let mut r = Rect::default();
                    let p = cursor();
                    if GetWindowRect(s.panel, &mut r) != 0
                        && (p.x < r.left || p.x >= r.right || p.y < r.top || p.y >= r.bottom)
                    {
                        panel::close()
                    }
                }
            }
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
            PLAY if s.panel_open && s.game.is_some() => {
                let mut f = s.game.unwrap();
                f.tick();
                edit(|s| s.game = Some(f));
                if f.throws >= 3 && f.cooldown == 0 {
                    KillTimer(h, PLAY);
                }
                panel::paint(h)
            }
            REFRESH if s.panel_open => {
                edit(|s| s.care.advance(now()));
                panel::paint(h)
            }
            ANIMATE if !s.paused && !s.hidden && s.grab.is_none() => animate(h),
            RECONNECT => connect(h),
            _ => {}
        },
        0x1f => drop_pet(h), // WM_CANCELMODE
        0x2e0 => {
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
                clamp(p, monitor(center(p, side)).work, side)
            };
            draw(h, at, side, s.pose);
        }
        0x7e | 0x1a => reposition(h, false, GetDpiForWindow(h)),
        0x10 => {
            DestroyWindow(h);
        }
        2 => {
            // WM_DESTROY
            edit(|st| st.ready = false);
            notify(h, 2);
            if s.class_icon != s.icon {
                DestroyIcon(s.icon);
            }
            DestroyIcon(s.class_icon);
            PostQuitMessage(0);
        }
        _ if msg == s.restore_msg && msg != 0 => connect(h),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe fn open() -> Result<Handle, &'static str> {
    let instance = GetModuleHandleW(null());
    let name = wide(CLASS);
    let kind = last_pet();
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
    let side = scale(SIZES[1], GetDpiForSystem());
    let work = monitor(Point::default()).work;
    let at = clamp(
        Point {
            x: work.right - side - 32,
            y: work.bottom - side - 10,
        },
        work,
        side,
    );
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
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
    let (care, save_error) = read_care(kind as u8);
    let restore_msg = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
    edit(|s| {
        *s = State {
            icon,
            restore_msg,
            kind,
            class_icon: icon,
            owner: h,
            care,
            save_error,
            side,
            size: 1,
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
    ShowWindow(h, SW_SHOWNOACTIVATE);
    arm(h);
    if !cfg!(test) {
        if !save_error {
            store_care();
        }
        panel::open(h);
        SetTimer(h, WELCOME, 14000, 0);
    }
    Ok(h)
}
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let lock = CreateMutexW(null(), 0, wide(r"Local\Tamagachi.Pip.v2").as_ptr());
        if lock != 0 && GetLastError() == 183 {
            let existing = FindWindowW(wide(CLASS).as_ptr(), null());
            if existing != 0 {
                PostMessageW(existing, REVEAL, 0, 0);
            }
            CloseHandle(lock);
            return;
        }
        match open() {
            Ok(_) => {
                let mut m: Message = zeroed();
                while GetMessageW(&mut m, 0, 0, 0) > 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            Err(reason) => {
                MessageBoxW(0, wide(reason).as_ptr(), wide(NAME).as_ptr(), 0x10);
            }
        }
        if lock != 0 {
            CloseHandle(lock);
        }
    }
}
#[cfg(test)]
mod tests;
