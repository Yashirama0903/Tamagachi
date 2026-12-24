//! Compact non-activating care panel. Drawing and hit tests share 96 DPI coordinates.
use super::*;
use std::ffi::c_void;
pub const WIDTH: i32 = 336;
pub const HEIGHT: i32 = 284;
const INK: u32 = 0x30253c;
const PAPER: u32 = 0xfffaf0;
const GREEN: u32 = 0x087262;
#[link(name = "gdi32")]
extern "system" {
    fn SetBkMode(dc: Handle, mode: i32) -> i32;
    fn GetStockObject(n: i32) -> Handle;
    fn SetDCBrushColor(dc: Handle, c: u32) -> u32;
    fn SetTextColor(dc: Handle, c: u32) -> u32;
    fn RoundRect(dc: Handle, l: i32, t: i32, r: i32, b: i32, rx: i32, ry: i32) -> i32;
    fn CreateFontW(
        height: i32,
        w: i32,
        e: i32,
        o: i32,
        weight: i32,
        i: u32,
        u: u32,
        s: u32,
        cs: u32,
        prec: u32,
        clip: u32,
        q: u32,
        family: u32,
        face: *const u16,
    ) -> Handle;
    fn GdiFlush() -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn DrawTextW(dc: Handle, text: *const u16, n: i32, rect: *mut Rect, flags: u32) -> i32;
}
struct Paper {
    dc: Handle,
    dpi: u32,
}
fn rgb(color: u32) -> u32 {
    (color << 8).swap_bytes()
}
impl Paper {
    fn px(&self, v: i32) -> i32 {
        scale(v, self.dpi)
    }
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, color: u32) {
        SetDCBrushColor(self.dc, rgb(color));
        RoundRect(
            self.dc,
            self.px(x),
            self.px(y),
            self.px(x + w) + 1,
            self.px(y + h) + 1,
            self.px(r * 2),
            self.px(r * 2),
        );
    }
    unsafe fn text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        color: u32,
        bold: bool,
        center: bool,
        msg: &str,
    ) {
        let font = CreateFontW(
            -self.px(size),
            0,
            0,
            0,
            if bold { 700 } else { 500 },
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let old = SelectObject(self.dc, font);
        SetTextColor(self.dc, rgb(color));
        let mut rect = Rect {
            left: self.px(x),
            top: self.px(y),
            right: self.px(x + w),
            bottom: self.px(y + size + 9),
        };
        DrawTextW(
            self.dc,
            wide(msg).as_ptr(),
            -1,
            &mut rect,
            0x20 | 4 | 0x800 | center as u32,
        );
        SelectObject(self.dc, old);
        DeleteObject(font);
    }
    unsafe fn icon(&self, x: i32, y: i32, index: usize) {
        let img = crate::sprite::symbol(index);
        for (j, row) in img.iter().enumerate() {
            for (i, &c) in row.iter().enumerate() {
                if c != 0 {
                    self.rect(
                        x + (i as i32 - 24) * 2,
                        y + (j as i32 - 24) * 2,
                        2,
                        2,
                        0,
                        c & 0xffffff,
                    )
                }
            }
        }
    }
    unsafe fn paint(&self, s: State) {
        self.rect(0, 0, WIDTH, HEIGHT, 21, INK);
        self.rect(2, 2, WIDTH - 4, HEIGHT - 6, 19, PAPER);
        self.text(
            19,
            9,
            150,
            22,
            INK,
            true,
            false,
            if s.picker {
                "Pick a pet"
            } else {
                s.kind.name()
            },
        );
        self.rect(152, 15, 122, 29, 14, 0xd4f1e2);
        let label = format!("{}  ▾", s.kind.label());
        self.text(
            152,
            17,
            122,
            14,
            GREEN,
            true,
            true,
            if s.picker { "Back" } else { &label },
        );
        self.rect(288, 12, 34, 34, 17, 0xeee7dc);
        self.text(288, 12, 34, 22, INK, false, true, "×");
        if s.picker {
            self.text(
                19,
                45,
                301,
                14,
                0x66556a,
                false,
                false,
                "Each friend keeps their own stats.",
            );
            for (i, kind) in Species::ALL.into_iter().enumerate() {
                let x = 16 + i as i32 % 3 * 104;
                let y = 76 + i as i32 / 3 * 98;
                let active = kind == s.kind;
                self.rect(x, y, 96, 90, 12, if active { GREEN } else { 0xe6ded5 });
                self.rect(
                    x + 2,
                    y + 2,
                    92,
                    86,
                    10,
                    if active { 0xd4f1e2 } else { 0xfff4de },
                );
                let img = crate::sprite::render(Pose::Idle, kind);
                for (j, row) in img.iter().enumerate() {
                    let mut start = 0;
                    while start < 48 {
                        let c = row[start];
                        let mut end = start + 1;
                        while end < 48 && row[end] == c {
                            end += 1
                        }
                        if c != 0 {
                            self.rect(
                                x + 24 + start as i32,
                                y + 8 + j as i32,
                                (end - start) as i32,
                                1,
                                0,
                                c & 0xffffff,
                            )
                        }
                        start = end;
                    }
                }
                self.text(
                    x,
                    y + 57,
                    96,
                    14,
                    if active { GREEN } else { INK },
                    true,
                    true,
                    kind.label(),
                );
            }
            return;
        }
        let hint = if s.save_error {
            "Save unavailable · session only"
        } else if s.note.is_empty() {
            s.care.hint()
        } else {
            s.note
        };
        self.text(20, 45, 300, 14, 0x66556a, false, false, hint);
        if let Some(f) = s.game {
            self.text(
                19,
                79,
                298,
                17,
                INK,
                true,
                true,
                &format!(
                    "Fetch    ·    {} / 3 throws    ·    {} caught",
                    f.throws, f.hits
                ),
            );
            self.text(
                14,
                109,
                308,
                14,
                INK,
                false,
                true,
                if f.throws == 3 && f.cooldown == 0 {
                    "Round complete!"
                } else if f.cooldown > 0 {
                    if (f.marker() - f.goal()).abs() <= 15 {
                        "Great timing!"
                    } else {
                        "Aim for the green next time."
                    }
                } else {
                    "Tap Throw when the ball is in the green."
                },
            );
            self.rect(20, 153, 296, 22, 11, 0xe9e1d9);
            self.rect(34 + (f.goal() - 15) * 268 / 100, 153, 80, 22, 11, 0x58c89f);
            self.icon(34 + f.marker() * 268 / 100, 164, 2);
            self.rect(18, 204, 87, 55, 14, 0xeee7dc);
            self.text(18, 217, 87, 16, INK, true, true, "Back");
            self.rect(
                113,
                204,
                205,
                55,
                14,
                if f.cooldown > 0 { 0x677577 } else { GREEN },
            );
            self.text(
                113,
                217,
                205,
                17,
                0xffffff,
                true,
                true,
                if f.cooldown > 0 {
                    "Fetching…"
                } else if f.throws == 3 {
                    "Play again"
                } else {
                    "Throw!"
                },
            );
            return;
        }
        let c = s.care;
        for (i, (label, num, color)) in [
            ("Fullness", c.full, 0xf18b36),
            ("Mood", c.mood, 0xe65378),
            ("Energy", c.energy, 0x9570d7),
            ("Health", c.health, 0x25a28e),
            ("Bond", c.bond, 0x5984cb),
        ]
        .iter()
        .enumerate()
        {
            let y = 72 + 23 * i as i32;
            self.text(20, y, 73, 14, INK, true, false, label);
            self.rect(96, y + 7, 179, 10, 5, 0xeae2d9);
            if *num != 0 {
                self.rect(96, y + 7, (179 * (*num as i32) / 100).max(3), 10, 5, *color)
            }
            self.text(279, y, 40, 14, INK, true, true, &num.to_string());
        }
        for (i, (label, color)) in [
            ("Meal", 0xffffdfaa),
            ("Treat", 0xffffd5db),
            ("Play", 0xffc3f0df),
            ("Nap", 0xffeee6ff),
        ]
        .iter()
        .enumerate()
        {
            let x = 16 + i as i32 * 78;
            self.rect(x, 197, 70, 68, 13, color & 0xffffff);
            self.icon(x + 35, 218, i);
            self.text(x, 234, 70, 15, INK, true, true, label);
        }
    }
}
pub fn hit(x: i32, y: i32, game: bool) -> u32 {
    if (284..327).contains(&x) && (8..50).contains(&y) {
        return 20;
    }
    if (148..278).contains(&x) && (10..50).contains(&y) {
        return 25;
    }
    if state().picker {
        if (16..320).contains(&x)
            && (76..264).contains(&y)
            && (x - 16) % 104 < 96
            && (y - 76) % 98 < 90
        {
            return 30 + ((x - 16) / 104 + (y - 76) / 98 * 3) as u32;
        }
        return 0;
    }
    if game && (204..259).contains(&y) {
        return match x {
            18..=104 => 21,
            113..=317 => 22,
            _ => 0,
        };
    }
    if !game && (197..265).contains(&y) && (16..320).contains(&x) && (x - 16) % 78 < 70 {
        return 10 + ((x - 16) / 78) as u32;
    }
    0
}
pub unsafe fn paint(h: Handle) {
    let s = state();
    if !s.panel_open || s.panel == 0 {
        return;
    }
    let dpi = GetDpiForWindow(h);
    let w = scale(WIDTH, dpi);
    let height = scale(HEIGHT, dpi);
    let p = pos(h);
    let r = monitor(center(p, s.side)).work;
    let x = (p.x + s.side / 2 - w / 2).clamp(r.left, (r.right - w).max(r.left));
    let y = if p.y - height - 6 >= r.top {
        p.y - height - 6
    } else {
        (p.y + s.side + 6).min(r.bottom - height).max(r.top)
    };
    let dc = CreateCompatibleDC(0);
    if dc == 0 {
        return;
    }
    let header = Dib {
        size: 40,
        width: w,
        height: -height,
        planes: 1,
        depth: 32,
        rest: [0; 6],
    };
    let mut bits = std::ptr::null_mut::<u32>();
    let bmp = CreateDIBSection(dc, &header, 0, &mut bits, 0, 0);
    if bmp == 0 {
        DeleteDC(dc);
        return;
    }
    let old = SelectObject(dc, bmp);
    SelectObject(dc, GetStockObject(18));
    SelectObject(dc, GetStockObject(8));
    SetBkMode(dc, 1);
    std::ptr::write_bytes(bits, 0, (w * height) as usize);
    Paper { dc, dpi }.paint(s);
    GdiFlush();
    for c in std::slice::from_raw_parts_mut(bits, (w * height) as usize) {
        if *c != 0 {
            *c |= 0xff000000
        }
    }
    #[cfg(test)]
    if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
        let name = if s.picker {
            "pets"
        } else if s.game.is_some() {
            "game"
        } else {
            "care"
        };
        let bytes = std::slice::from_raw_parts(bits.cast::<u8>(), (w * height * 4) as usize);
        std::fs::write(format!("{folder}/{name}-{w}x{height}.raw"), bytes).unwrap();
    }
    UpdateLayeredWindow(
        s.panel,
        0,
        &Point { x, y },
        &Point { x: w, y: height },
        dc,
        &Point::default(),
        0,
        &[0, 0, 255, 1],
        2,
    );
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
}
pub unsafe extern "system" fn proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x21 => 3,
        UP => {
            let s = state();
            let dpi = GetDpiForWindow(s.owner).max(96) as i32;
            let x = (lp as i16 as i32) * 96 / dpi;
            let y = ((lp >> 16) as i16 as i32) * 96 / dpi;
            command(s.owner, hit(x, y, s.game.is_some()));
            0
        }
        0x10 | RIGHT_UP => {
            close();
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}
pub unsafe fn create(owner: Handle) -> Handle {
    let name = wide("Tamagachi.Care");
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
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        name.as_ptr(),
        wide("Pet care").as_ptr(),
        0x80000000,
        0,
        0,
        1,
        1,
        owner,
        0,
        instance,
        null::<c_void>(),
    )
}
pub unsafe fn open(h: Handle) {
    KillTimer(h, WELCOME);
    if state().panel == 0 {
        let panel = create(h);
        if panel == 0 {
            return;
        }
        edit(|s| s.panel = panel)
    }
    edit(|s| {
        s.panel_open = true;
        s.care.advance(now())
    });
    paint(h);
    ShowWindow(state().panel, SW_SHOWNOACTIVATE);
    SetTimer(h, REFRESH, 30000, 0);
}
pub unsafe fn close() {
    let s = state();
    if !s.panel_open {
        return;
    }
    KillTimer(s.owner, PLAY);
    KillTimer(s.owner, WELCOME);
    KillTimer(s.owner, REFRESH);
    ShowWindow(s.panel, 0);
    edit(|s| {
        s.picker = false;
        s.panel_open = false;
        s.game = None;
        s.note = ""
    });
}
#[test]
fn controls() {
    assert_eq!(hit(50, 214, false), 10);
    assert_eq!(hit(132, 224, false), 11);
    assert_eq!(hit(209, 220, false), 12);
    assert_eq!(hit(287, 232, false), 13);
    assert_eq!(hit(204, 240, true), 22);
    assert_eq!(hit(306, 24, true), 20);
    assert_eq!(hit(89, 240, false), 0)
}
