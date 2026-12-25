//! An independent bottom-layer window. Raising the pet for a timer must
//! never bring the scenery in front of the user's work.
use super::*;
use crate::save::{path, run};
use meadow::{H, W};
const TIMER: usize = 1;
const MOVE: usize = 2;
#[derive(Clone, Copy, Default)]
struct Widget {
    h: Handle,
    frame: u32,
    bounds: Option<Rect>,
    drag: Option<Point>,
    hits: meadow::Hits,
    revision: u64,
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
        let _ = run::<1>(
            &p,
            &format!(
                "INSERT OR REPLACE INTO meadow VALUES(1,{},{},{});",
                open as u8, r.left as u32, r.top as u32
            ),
        );
    }
}
unsafe fn place(h: Handle, want: Point) {
    let work = monitor(want).work;
    let dpi = GetDpiForWindow(h).max(96);
    let (w, b) = (scale(334, dpi), scale(282, dpi));
    let x = want.x.clamp(work.left, (work.right - w).max(work.left));
    let y = want.y.clamp(work.top, (work.bottom - b).max(work.top));
    let r = Rect {
        left: x,
        top: y,
        right: x + w,
        bottom: y + b,
    };
    if bounds() != Some(r) {
        change(|s| {
            s.bounds = Some(r);
            s.revision = s.revision.wrapping_add(1)
        });
        SetWindowPos(h, 0, x, y, w, b, 0x14);
    }
}
unsafe fn paint(h: Handle) {
    if let (Some(p), Some(r)) = (state().profile, bounds()) {
        let t = progress::local_time();
        let mut scene = meadow::landscape(t[1], t[4], get().frame);
        scene.residents(p, get().frame);
        change(|s| s.hits = scene.hits);
        panel::landscape(h, r, &scene, p);
    }
}
unsafe fn finish(h: Handle) {
    KillTimer(h, MOVE);
    change(|s| s.drag = None);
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
unsafe fn switch(k: Species) {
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
    paint(get().h);
}
unsafe fn press(h: Handle, p: Point) {
    let Some(r) = bounds() else {
        return;
    };
    let x = p.x * W / (r.right - r.left);
    let y = p.y * H / (r.bottom - r.top);
    if y < 27 && x > 196 {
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
            switch(k);
            return;
        }
    }
    change(|s| s.drag = Some(p));
    SetTimer(h, MOVE, 16, 0);
}
unsafe extern "system" fn proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x21 => return 3,
        DOWN => press(
            h,
            Point {
                x: lp as i16 as i32,
                y: (lp >> 16) as i16 as i32,
            },
        ),
        UP | 0x1f if get().drag.is_some() => finish(h),
        WM_TIMER if wp == MOVE => {
            if let Some(d) = get().drag {
                let pt = cursor();
                place(
                    h,
                    Point {
                        x: pt.x - d.x,
                        y: pt.y - d.y,
                    },
                );
                let primary = if GetSystemMetrics(23) != 0 { 2 } else { 1 };
                if GetAsyncKeyState(primary) >= 0 {
                    finish(h)
                }
            }
        }
        WM_TIMER if wp == TIMER => {
            let slow = fullscreen(h) || state().paused;
            SetTimer(h, TIMER, if slow { 2000 } else { 140 }, 0);
            if !state().paused {
                change(|s| s.frame = s.frame.wrapping_add(1));
            }
            paint(h);
        }
        RIGHT_UP => command(state().owner, 25),
        0x10 => toggle(),
        0x7e | 0x1a | 0x2e0 if bounds().is_some() => {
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
    paint(h);
    ShowWindow(h, SW_SHOWNOACTIVATE);
    bottom(h);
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
            y: (dragon.top + dragon.bottom) * (r.bottom - r.top) / (2 * H),
        },
    );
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
    let moved = bounds();
    assert_ne!(moved, Some(r));
    close();
    restore();
    assert_eq!(bounds(), moved);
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
