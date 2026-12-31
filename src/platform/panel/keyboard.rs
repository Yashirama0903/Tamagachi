//! Explicit keyboard mode. No hooks and no activation for spontaneous alerts.
//! The focus order comes from enabled controls, including disabled timer limits.
use super::*;
#[link(name = "user32")]
extern "system" {
    fn SetFocus(h: Handle) -> Handle;
}
thread_local! {static TARGET:Cell<Option<Button>>=const{Cell::new(None)};}
use cards::Button;
fn buttons(s: State) -> Vec<Button> {
    if cards::height(s).is_some() {
        return cards::buttons(s);
    }
    let mut list = Vec::new();
    if let Page::Ask(id) = s.page {
        list.extend([Button(id, 16, 55, 178, 36), Button(20, 202, 55, 118, 36)]);
    } else if s.picker {
        if let Some(k) = s.detail {
            if s.profile.is_none_or(|p| p.allowed(k)) {
                list.extend([Button(28, 126, 120, 145, 26), Button(26, 18, 227, 300, 38)]);
                if s.profile.is_some() {
                    list.push(Button(85, 18, 274, 300, 34))
                }
            }
        } else {
            for i in 0..6 {
                list.push(Button(
                    30 + i as u32,
                    16 + i % 3 * 104,
                    72 + i / 3 * 99,
                    96,
                    93,
                ));
            }
        }
        if s.profile.is_some() || s.detail.is_some() {
            list.push(Button(25, 198, 13, 76, 31));
        }
    }
    list.push(Button(20, 288, 12, 34, 34));
    list
}
pub(in crate::platform) unsafe fn begin(h: Handle) {
    if !state().panel_open {
        command(h, 24);
    }
    let s = state();
    if s.panel_open {
        KillTimer(h, DISMISS);
        TARGET.with(|t| t.set(buttons(s).first().copied()));
        SetForegroundWindow(s.panel);
        SetFocus(s.panel);
        paint(h);
    }
}
pub(super) fn reset() {
    TARGET.with(|v| v.set(None));
}
pub(super) unsafe fn ring(p: &Paper<'_>) {
    if let Some(Button(_, x, y, w, h)) = TARGET.with(Cell::get) {
        for (l, t, width, height) in [
            (x - 2, y - 2, w + 4, 2),
            (x - 2, y + h, w + 4, 2),
            (x - 2, y - 2, 2, h + 4),
            (x + w, y - 2, 2, h + 4),
        ] {
            p.rect(l, t, width, height, 1, 0xffeb81);
        }
    }
}
pub(in crate::platform) unsafe fn key(key: usize) {
    let s = state();
    if !s.panel_open {
        return;
    }
    if key == 27 {
        reset();
        command(s.owner, 20);
        return;
    }
    let list = buttons(s);
    let current = TARGET
        .with(Cell::get)
        .and_then(|b| list.iter().position(|&a| a == b));
    match key {
        9 | 37..=40 => {
            let reverse = matches!(key, 37 | 38) || (key == 9 && GetAsyncKeyState(16) < 0);
            let step = if reverse { list.len() - 1 } else { 1 };
            let next = current.map_or(0, |i| (i + step) % list.len());
            TARGET.with(|v| v.set(Some(list[next])));
        }
        13 | 32 => {
            let Some(i) = current else { return };
            let previous = list[i];
            reset();
            command(s.owner, previous.0);
            if !state().panel_open {
                return;
            }
            let next = buttons(state());
            TARGET.with(|v| {
                v.set(
                    next.iter()
                        .find(|b| b.0 == previous.0)
                        .or(next.first())
                        .copied(),
                )
            });
            SetFocus(state().panel);
        }
        _ => return,
    }
    KillTimer(s.owner, DISMISS);
    paint(s.owner);
}
#[test]
fn tab_stops_agree_with_actual_hit_targets() {
    let saved = state();
    let mut s = State::default();
    for i in 0..9 {
        match i {
            1 => s.page = Page::Timer,
            2 => s.clock.paused = 12,
            3 => s.page = Page::Alarm,
            4 => s.page = Page::Ask(10),
            5 => {
                s.page = Page::Care;
                s.picker = true;
            }
            6 => s.detail = Some(Species::Cat),
            7 => s.profile = Some(Profile::new(Species::Cat, Care::default())),
            8 => s.detail = Some(Species::Dog),
            _ => {}
        }
        edit(|st| *st = s);
        let stops = buttons(s);
        assert!(!stops.is_empty());
        for Button(id, x, y, w, h) in stops {
            assert_eq!(hit(x + w / 2, y + h / 2), id, "screen {i}")
        }
    }
    edit(|st| *st = saved)
}
