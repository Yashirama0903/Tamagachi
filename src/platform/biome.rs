//! An independent bottom-layer window. Raising the pet for a timer must
//! never bring the scenery in front of the user's work.
use super::*;
use crate::save::{path, run};
use meadow::W;
const TIMER: usize = 1;
const MOVE: usize = 2;
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const TOP: u8 = 4;
const BOTTOM: u8 = 8;
pub const FOOT: i32 = 36;
#[derive(Clone, Copy)]
struct Drag {
    initial: Rect,
    anchor: Point,
    edges: u8,
}
fn edge(r: Rect, p: Point, dpi: u32) -> u8 {
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    let band = scale(8, dpi);
    let grip = scale(19, dpi);
    let x = p.x.min(w - 1 - p.x);
    let y = p.y.min(h - 1 - p.y);
    if x < 0 || y < 0 {
        return 0;
    }
    let corner = x < grip && y < grip && (x < band || y < band || p.x > w - grip && p.y > h - grip);
    let mut mask = 0;
    if x < band || corner {
        mask |= if p.x < w / 2 { LEFT } else { RIGHT };
    }
    if y < band || corner {
        mask |= if p.y < h / 2 { TOP } else { BOTTOM };
    }
    mask
}
fn pointer(mask: u8) -> usize {
    match mask {
        LEFT | RIGHT => 32644,
        TOP | BOTTOM => 32645,
        5 | 10 => 32642,
        6 | 9 => 32643,
        _ => 32649,
    }
}
fn resize(d: Drag, p: Point, area: Rect, dpi: u32) -> Rect {
    let mut r = d.initial;
    let dx = p.x - d.anchor.x;
    let dy = p.y - d.anchor.y;
    let minw = scale(238, dpi).min(r.right - r.left);
    let minh = scale(190, dpi).min(r.bottom - r.top);
    if d.edges & LEFT != 0 {
        r.left = (r.left + dx).clamp(area.left.min(r.right - minw), r.right - minw);
    }
    if d.edges & RIGHT != 0 {
        r.right = (r.right + dx).clamp(r.left + minw, area.right.max(r.left + minw));
    }
    if d.edges & TOP != 0 {
        r.top = (r.top + dy).clamp(area.top.min(r.bottom - minh), r.bottom - minh);
    }
    if d.edges & BOTTOM != 0 {
        r.bottom = (r.bottom + dy).clamp(r.top + minh, area.bottom.max(r.top + minh));
    }
    r
}
fn saved_size(dpi: u32) -> (i32, i32) {
    let [w, h, old] = path()
        .and_then(|p| {
            run::<3>(&p, "SELECT width,height,dpi FROM meadow_size WHERE id=1")
                .ok()
                .flatten()
        })
        .unwrap_or([334, 282, 96]);
    let convert =
        |n: u64| ((n.min(65535) * dpi as u64 + old.min(768) / 2) / old.clamp(96, 768)) as i32;
    (convert(w), convert(h))
}

#[derive(Clone, Copy, Default)]
struct Pull {
    kind: Species,
    start: Point,
    ghost: Handle,
    moved: bool,
}
#[derive(Clone, Copy, Default)]
struct Widget {
    pull: Option<Pull>,
    h: Handle,
    frame: u32,
    bounds: Option<Rect>,
    drag: Option<Drag>,
    hits: meadow::Hits,
    revision: u64,
    timer_ms: u32,
    last_time_key: u32,
}
thread_local! {static VIEW:Cell<Widget>=Cell::new(Widget::default());}
fn get() -> Widget {
    VIEW.with(Cell::get)
}
fn change(f: impl FnOnce(&mut Widget)) {
    VIEW.with(|c| {
        let mut v = c.get();
        f(&mut v);
        c.set(v);
    })
}
pub fn bounds() -> Option<Rect> {
    get().bounds
}
pub fn revision() -> u64 {
    get().revision
}
fn settings() -> Option<[u64; 3]> {
    path().and_then(|p| {
        run::<3>(&p, "SELECT visible,x,y FROM meadow WHERE id=1")
            .ok()
            .flatten()
    })
}
fn persist(open: bool) {
    if let (Some(p), Some(r)) = (path(), bounds()) {
        let dpi = unsafe { GetDpiForWindow(get().h) }.max(96);
        let _ = run::<1>(
            &p,
            &format!(
                "BEGIN;INSERT OR REPLACE INTO meadow VALUES(1,{},{},{});INSERT OR REPLACE INTO meadow_size VALUES(1,{},{},{dpi});COMMIT;",
                open as u8, r.left as u32, r.top as u32,r.right-r.left,r.bottom-r.top
            ),
        );
    }
}
unsafe fn place(h: Handle, want: Point) {
    let work = monitor(want).work;
    let dpi = GetDpiForWindow(h).max(96);
    let (w, b) = bounds()
        .map(|r| (r.right - r.left, r.bottom - r.top))
        .unwrap_or_else(|| saved_size(dpi));
    let w = w.max(scale(238, dpi)).min(work.right - work.left);
    let b = b.max(scale(190, dpi)).min(work.bottom - work.top);
    let x = want.x.clamp(work.left, (work.right - w).max(work.left));
    let y = want.y.clamp(work.top, (work.bottom - b).max(work.top));
    let r = Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + b,
    };
    update(h, r);
}
unsafe fn update(h: Handle, r: Rect) {
    let previous = bounds();
    if previous != Some(r) {
        change(|s| {
            s.bounds = Some(r);
            s.revision = s.revision.wrapping_add(1)
        });
        if previous.is_some_and(|q| {
            q.right - q.left == r.right - r.left && q.bottom - q.top == r.bottom - r.top
        }) {
            SetWindowPos(h, 0, r.left, r.top, 0, 0, MOVE_ONLY);
        } else {
            // UpdateLayeredWindow applies both dimensions and position together.
            paint(h);
        }
    }
}
unsafe fn paint(h: Handle) {
    if let (Some(p), Some(r)) = (state().profile, bounds()) {
        let t = progress::local_time();
        let key = ((t[1] as u32) << 8) | (t[4] as u32);
        let art_h = (r.bottom - r.top - scale(FOOT, GetDpiForWindow(h))).max(1);
        let mut scene = meadow::landscape_fit(t[1], t[4], get().frame, r.right - r.left, art_h);
        scene.fit_residents(p, get().frame, r.right - r.left, art_h);
        change(|s| {
            s.hits = scene.hits;
            s.last_time_key = key;
        });
        panel::landscape(h, r, &scene, p);
    }
}
unsafe fn finish(h: Handle) {
    KillTimer(h, MOVE);
    change(|s| s.drag = None);
    SetCursor(LoadCursorW(0, 32649));
    persist(true);
    settle();
}
unsafe fn settle() {
    let s = state();
    if !s.panel_open && s.game.is_none() && s.grab.is_none() {
        let at = pos(s.owner);
        let p = route::safe(at, monitor(center(at, s.side)).work, s.side);
        SetWindowPos(s.owner, 0, p.x, p.y, 0, 0, MOVE_ONLY);
        layer(s.owner);
    }
}
pub(super) unsafe fn switch(k: Species) {
    let s = state();
    if s.page == Page::Alarm || s.modal || s.profile.is_none_or(|p| !p.allowed(k)) {
        return;
    }
    fetch::stop();
    panel::close();
    if s.hidden {
        show(s.owner, true)
    }
    choose(s.owner, k);
    settle();
    if get().h != 0 {
        paint(get().h);
    }
}
unsafe fn press(h: Handle, p: Point) {
    let Some(r) = bounds() else {
        return;
    };
    let dpi = GetDpiForWindow(h).max(96);
    let edges = edge(r, p, dpi);
    if edges != 0 {
        begin(h, r, p, edges);
        return;
    }
    let art = (r.bottom - r.top - scale(FOOT, dpi)).max(1);
    let x = p.x * W / (r.right - r.left);
    let y = p.y * 164 / art;
    if p.y < scale(42, dpi) && p.x > r.right - r.left - scale(43, dpi) {
        toggle();
        return;
    }
    if y >= 164 {
        command(state().owner, 25);
        return;
    }
    for k in Species::ALL {
        if get().hits[k as usize]
            .is_some_and(|a| x >= a.left && x < a.right && y >= a.top && y < a.bottom)
        {
            if state().modal || state().page == Page::Alarm {
                return;
            }
            let start = Point {
                x: r.left + p.x,
                y: r.top + p.y,
            };
            change(|v| {
                v.pull = Some(Pull {
                    kind: k,
                    start,
                    ..Pull::default()
                })
            });
            SetTimer(h, MOVE, 16, 0);
            return;
        }
    }
    begin(h, r, p, 0);
}
// Poll just during the gesture, as the widget is a non-activating window.
unsafe fn pull_to(pt: Point) {
    let Some(mut d) = get().pull else { return };
    if !d.moved && route::distance(pt, d.start) >= scale(5, GetDpiForWindow(get().h)) as f64 {
        d.moved = true;
        d.ghost = friends::preview(d.kind, pt);
        change(|s| s.pull = Some(d));
    }
    if d.ghost != 0 {
        friends::follow(d.ghost, pt)
    }
}
unsafe fn end_pull(pt: Option<Point>) {
    if let Some(p) = pt {
        pull_to(p)
    }
    let Some(d) = get().pull else { return };
    KillTimer(get().h, MOVE);
    change(|v| v.pull = None);
    if d.ghost != 0 {
        DestroyWindow(d.ghost);
    }
    if let Some(p) = pt {
        if !d.moved {
            switch(d.kind)
        } else if !friends::inside(p) {
            friends::pull(d.kind, p)
        }
    }
}
unsafe fn begin(h: Handle, r: Rect, p: Point, edges: u8) {
    social::cancel();
    let anchor = Point {
        x: r.left + p.x,
        y: r.top + p.y,
    };
    change(|s| {
        s.drag = Some(Drag {
            initial: r,
            anchor,
            edges,
        })
    });
    SetCursor(LoadCursorW(0, pointer(edges)));
    SetTimer(h, MOVE, 16, 0);
}
unsafe fn drag(h: Handle, pt: Point) {
    let Some(d) = get().drag else {
        return;
    };
    let r = d.initial;
    if d.edges == 0 {
        place(
            h,
            Point {
                x: r.left + pt.x - d.anchor.x,
                y: r.top + pt.y - d.anchor.y,
            },
        );
    } else {
        let area = monitor(d.anchor).work;
        update(h, resize(d, pt, area, GetDpiForWindow(h).max(96)));
    }
}
unsafe fn update_cursor(h: Handle) {
    if let Some(r) = bounds() {
        let q = cursor();
        let p = Point {
            x: q.x - r.left,
            y: q.y - r.top,
        };
        let mask = get()
            .drag
            .map_or_else(|| edge(r, p, GetDpiForWindow(h)), |d| d.edges);
        SetCursor(LoadCursorW(0, pointer(mask)));
    }
}
unsafe extern "system" fn proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x21 => return 3,
        0x20 if bounds().is_some() => {
            update_cursor(h);
            return 1;
        }
        DOWN => press(
            h,
            Point {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            },
        ),
        UP if get().pull.is_some() => end_pull(Some(cursor())),
        0x1f | RIGHT_UP if get().pull.is_some() => end_pull(None),
        WM_TIMER if wp == MOVE && get().pull.is_some() => {
            let p = cursor();
            if GetAsyncKeyState(if GetSystemMetrics(23) != 0 { 2 } else { 1 }) >= 0 {
                end_pull(Some(p))
            } else {
                pull_to(p)
            }
        }
        UP if get().drag.is_some() => {
            drag(h, cursor());
            finish(h);
        }
        0x1f if get().drag.is_some() => finish(h),
        WM_TIMER if wp == MOVE => {
            if get().drag.is_some() {
                drag(h, cursor());
                let primary = if GetSystemMetrics(23) != 0 { 2 } else { 1 };
                if GetAsyncKeyState(primary) >= 0 {
                    finish(h)
                }
            }
        }
        WM_TIMER if wp == TIMER => {
            let s = state();
            let full = fullscreen(h);
            let slow = full || s.paused || s.settings.reduced();
            let want_ms = if slow { 2000 } else { 140 };
            if get().timer_ms != want_ms {
                change(|v| v.timer_ms = want_ms);
                SetTimer(h, TIMER, want_ms, 0);
            }
            if full {
                return 0;
            }
            if !s.paused && !s.settings.reduced() {
                change(|v| v.frame = v.frame.wrapping_add(1));
                paint(h);
            } else {
                let t = progress::local_time();
                let key = ((t[1] as u32) << 8) | (t[4] as u32);
                if get().last_time_key != key {
                    change(|v| v.last_time_key = key);
                    paint(h);
                }
            }
        }
        RIGHT_UP => command(state().owner, 25),
        0x10 => toggle(),
        0x7e | 0x1a | 0x2e0 if bounds().is_some() => {
            if get().drag.is_some() {
                finish(h);
            }
            place(h, pos(h));
            paint(h);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
pub unsafe fn restore() {
    if settings().is_some_and(|v| v[0] == 1) {
        toggle()
    }
}
pub unsafe fn close() {
    end_pull(None);
    let old = get();
    if old.h != 0 {
        change(|s| {
            *s = Widget {
                revision: old.revision.wrapping_add(1),
                ..Widget::default()
            }
        });
        DestroyWindow(old.h);
    }
}
pub unsafe fn toggle() {
    if get().h != 0 {
        persist(false);
        close();
        return;
    }
    let name = wide("Tamagachi.Meadow");
    let instance = GetModuleHandleW(null());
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
    let area = monitor(center(pos(state().owner), state().side)).work;
    let at = settings()
        .map(|v| Point {
            x: v[1] as i32,
            y: v[2] as i32,
        })
        .unwrap_or(Point {
            x: area.right - scale(354, GetDpiForSystem()),
            y: area.top + 20,
        });
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        name.as_ptr(),
        wide("Tamagachi · Meadow").as_ptr(),
        0x80000000,
        at.x,
        at.y,
        1,
        1,
        0,
        0,
        instance,
        null(),
    );
    if h == 0 {
        return;
    }
    change(|s| s.h = h);
    place(h, at);
    ShowWindow(h, SW_SHOWNOACTIVATE);
    bottom(h);
    change(|s| s.timer_ms = 140);
    SetTimer(h, TIMER, 140, 0);
    persist(true);
    settle();
}
#[cfg(test)]
pub(super) unsafe fn exercise() {
    let v = get();
    assert_ne!(v.h, 0);
    let r = v.bounds.unwrap();
    let dragon = v.hits[Species::Dragon as usize].unwrap();
    assert!(v.hits[Species::Panda as usize].is_none());
    press(
        v.h,
        Point {
            x: (dragon.left + dragon.right) * (r.right - r.left) / (2 * W),
            y: (dragon.top + dragon.bottom)
                * (r.bottom - r.top - scale(FOOT, GetDpiForWindow(v.h)))
                / 328,
        },
    );
    end_pull(Some(get().pull.unwrap().start));
    assert_eq!(state().kind, Species::Dragon);
    switch(Species::Panda);
    assert_eq!(state().kind, Species::Dragon);
    switch(Species::RedPanda);
    place(
        v.h,
        Point {
            x: r.left - 140,
            y: r.top + 102,
        },
    );
    finish(v.h);
    let before = bounds().unwrap();
    let corner = Point {
        x: before.right - before.left - 9,
        y: before.bottom - before.top - 9,
    };
    press(v.h, corner);
    let d = get().drag.unwrap();
    assert_eq!(d.edges, RIGHT | BOTTOM);
    drag(
        v.h,
        Point {
            x: d.anchor.x + 100,
            y: d.anchor.y + 50,
        },
    );
    finish(v.h);
    let big = bounds().unwrap();
    assert_eq!(big.left, before.left);
    assert_eq!(big.top, before.top);
    assert_eq!(
        (big.right - big.left, big.bottom - big.top),
        (
            before.right - before.left + 100,
            before.bottom - before.top + 50
        )
    );
    let mut actual = Rect::default();
    GetWindowRect(v.h, &mut actual);
    assert_eq!(big, actual);
    let target = get().hits[Species::Dragon as usize].unwrap();
    press(
        v.h,
        Point {
            x: (target.left + target.right) * (big.right - big.left) / (2 * W),
            y: (target.top + target.bottom)
                * (big.bottom - big.top - scale(FOOT, GetDpiForWindow(v.h)))
                / 328,
        },
    );
    let drop_at = Point {
        x: big.left - 90,
        y: big.top + 100,
    };
    pull_to(drop_at);
    assert_ne!(get().pull.unwrap().ghost, 0);
    end_pull(Some(drop_at));
    assert_eq!(state().kind, Species::RedPanda);
    friends::exercise(drop_at);
    let moved = bounds();
    assert_ne!(moved, Some(r));
    close();
    restore();
    assert_eq!(bounds(), moved);
    let mut actual = Rect::default();
    GetWindowRect(get().h, &mut actual);
    assert_eq!(Some(actual), moved);
    toggle();
    assert!(bounds().is_none());
    if std::env::var("TAMAGACHI_PREVIEW").is_ok() {
        let mut p = state().profile.unwrap();
        p.best = 7;
        p.meals = 10;
        p.strokes = 12;
        p.catches = 5;
        p.bond = 90;
        if let Ok(dest) = std::env::var("TAMAGACHI_FRAMES") {
            let folder = std::env::var("TAMAGACHI_PREVIEW").unwrap();
            for i in 0..72 {
                let mut s = meadow::landscape(1, 1, i);
                s.residents(p, i);
                panel::landscape(state().panel, r, &s, p);
                std::fs::copy(
                    format!(
                        "{folder}/Winter-{}x{}.raw",
                        r.right - r.left,
                        r.bottom - r.top
                    ),
                    format!("{dest}/meadow{i:03}.raw"),
                )
                .unwrap();
            }
        }
        for (m, hour) in [(1, 1), (4, 8), (7, 15), (10, 18)] {
            let mut s = meadow::landscape(m, hour, 90);
            s.residents(p, 90);
            assert!(s.hits.iter().all(Option::is_some));
            panel::landscape(state().panel, r, &s, p);
        }
    }
}
#[test]
fn all_resize_grips_anchor_the_opposite_side() {
    let area = Rect {
        left: -1920,
        top: -200,
        right: 0,
        bottom: 880,
    };
    let r = Rect {
        left: -1200,
        top: 100,
        right: -700,
        bottom: 500,
    };
    for dpi in [96, 120, 144, 192] {
        for (x, y, mask) in [
            (4, 150, 1),
            (495, 150, 2),
            (250, 4, 4),
            (250, 395, 8),
            (6, 6, 5),
            (493, 6, 6),
            (6, 393, 9),
            (493, 393, 10),
        ] {
            let point = Point { x, y };
            assert_eq!(edge(r, point, dpi), mask);
            let d = Drag {
                initial: r,
                anchor: point,
                edges: mask,
            };
            let big = resize(
                d,
                Point {
                    x: x + if mask & LEFT != 0 { -40 } else { 40 },
                    y: y + if mask & TOP != 0 { -60 } else { 60 },
                },
                area,
                dpi,
            );
            assert_eq!(big.left, r.left - if mask & LEFT != 0 { 40 } else { 0 });
            assert_eq!(big.right, r.right + if mask & RIGHT != 0 { 40 } else { 0 });
            assert_eq!(big.top, r.top - if mask & TOP != 0 { 60 } else { 0 });
            assert_eq!(
                big.bottom,
                r.bottom + if mask & BOTTOM != 0 { 60 } else { 0 }
            );
            for extreme in [-9999, 9999] {
                let q = resize(
                    d,
                    Point {
                        x: extreme,
                        y: extreme,
                    },
                    area,
                    dpi,
                );
                assert!(
                    q.left >= area.left
                        && q.top >= area.top
                        && q.right <= area.right
                        && q.bottom <= area.bottom
                );
                assert!(q.right - q.left >= scale(238, dpi) && q.bottom - q.top >= scale(190, dpi));
            }
        }
        assert_eq!(edge(r, Point { x: 200, y: 40 }, dpi), 0);
    }
}
