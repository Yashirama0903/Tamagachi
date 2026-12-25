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
    fn GetTextExtentPoint32W(dc: Handle, text: *const u16, count: i32, size: *mut Point) -> i32;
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
        let chars = wide(msg);
        let mut size_px = Point::default();
        if size > 11
            && GetTextExtentPoint32W(
                self.dc,
                chars.as_ptr(),
                (chars.len() - 1) as i32,
                &mut size_px,
            ) != 0
            && size_px.x > self.px(w)
        {
            SelectObject(self.dc, old);
            DeleteObject(font);
            self.text(x, y + 1, w, size - 2, color, bold, center, msg);
            return;
        }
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
            0x20 | 4 | 0x800 | 0x8000 | center as u32,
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
    unsafe fn portrait(&self, kind: Species, x: i32, y: i32, mag: i32) {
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
                        x + start as i32 * mag,
                        y + j as i32 * mag,
                        (end - start) as i32 * mag,
                        mag,
                        0,
                        c & 0xffffff,
                    );
                }
                start = end;
            }
        }
    }
    unsafe fn detail(&self, s: State, k: Species) {
        let nature = progress::nature(k);
        self.rect(16, 53, 304, 101, 15, 0xffeed0);
        self.portrait(k, 21, 54, 2);
        self.text(127, 63, 182, 19, INK, true, false, &names::label(k));
        self.text(
            127,
            93,
            182,
            14,
            GREEN,
            true,
            false,
            &format!("{}  ·  {}", k.label(), nature.name),
        );
        if s.profile.is_none_or(|p| p.allowed(k)) {
            self.rect(126, 120, 145, 26, 12, 0xfffaf0);
            self.text(
                126,
                121,
                145,
                13,
                GREEN,
                true,
                true,
                if s.profile.is_none() {
                    "Name pet (optional)"
                } else {
                    "Edit name"
                },
            );
        } else {
            self.text(127, 119, 180, 13, 0x755538, false, false, "Locked");
        }
        self.text(12, 155, 312, 13, INK, false, true, nature.description);
        let mut button = String::new();
        if s.save_error {
            self.text(
                12,
                185,
                312,
                13,
                0x963430,
                true,
                true,
                "Save unavailable. Please try again.",
            );
            button = "Try again".into();
        } else if let Some(p) = s.profile {
            if let Some(q) = p.quest(k, progress::today()).filter(|q| !q.done()) {
                self.text(12, 182, 312, 13, INK, true, true, q.help);
                self.rect(24, 218, 288, 10, 5, 0xe6ded5);
                if q.count > 0 {
                    self.rect(24, 218, (288 * q.count / q.goal) as i32, 10, 5, GREEN);
                }
                self.text(
                    12,
                    232,
                    312,
                    14,
                    GREEN,
                    true,
                    true,
                    &format!(
                        "{}  ·  {} / {} {}",
                        names::label(p.main),
                        q.count,
                        q.goal,
                        q.name.to_lowercase()
                    ),
                );
            } else {
                if k == s.kind && s.care.bond >= progress::REVEAL_BOND {
                    let (name, info) = progress::TRAITS[progress::secret(p.seed, k)];
                    self.text(12, 177, 312, 14, GREEN, true, true, name);
                    self.text(12, 197, 312, 13, INK, false, true, info);
                } else {
                    self.text(
                        12,
                        183,
                        312,
                        13,
                        0x67566e,
                        true,
                        true,
                        if k != s.kind {
                            "Select this pet to see its trait."
                        } else {
                            "Hidden trait revealed at 35 bond."
                        },
                    );
                }
                button = if k == s.kind {
                    "Back to care".into()
                } else {
                    format!("Switch to {}", names::label(k))
                };
            }
        } else {
            self.text(
                10,
                180,
                316,
                14,
                INK,
                true,
                true,
                "Your main pet is permanent.",
            );
            self.text(
                10,
                199,
                316,
                13,
                INK,
                false,
                true,
                "Earn the other five by completing quests.",
            );
            button = format!("Choose {} as my main pet", names::label(k));
        }
        if !button.is_empty() {
            self.rect(18, 227, 300, 38, 13, GREEN);
            self.text(18, 232, 300, 15, 0xffffff, true, true, &button);
        }
    }
    unsafe fn button(&self, x: i32, y: i32, w: i32, label: &str, primary: bool) {
        self.rect(x, y, w, 36, 13, if primary { GREEN } else { 0xe6eee9 });
        self.text(
            x,
            y + 5,
            w,
            15,
            if primary { 0xffffff } else { INK },
            true,
            true,
            label,
        )
    }
    unsafe fn special(&self, s: State) {
        let h = page_height(s);
        self.rect(0, 0, WIDTH, h, 20, INK);
        self.rect(2, 2, WIDTH - 4, h - 6, 18, PAPER);
        self.rect(288, 12, 34, 34, 17, 0xeee7dc);
        self.text(288, 12, 34, 22, INK, false, true, "×");
        let c = s.clock;
        match s.page {
            Page::Timer => {
                self.text(18, 10, 230, 20, INK, true, false, "Pomodoro");
                let label = if c.active() {
                    c.label()
                } else {
                    format!("Focus   {:02}:00", c.study)
                };
                self.rect(
                    16,
                    56,
                    304,
                    62,
                    15,
                    if c.relax { 0xffeac4 } else { 0xd4f1e2 },
                );
                self.text(16, 64, 304, 31, GREEN, true, true, &label);
                for (y, name, n) in [(130, "Focus", c.study), (175, "Break", c.rest)] {
                    self.text(22, y + 4, 88, 16, INK, true, false, name);
                    self.button(121, y, 41, "−", false);
                    self.text(162, y + 5, 115, 15, INK, true, true, &format!("{n} min"));
                    self.button(277, y, 41, "+", false);
                }
                self.text(
                    16,
                    216,
                    304,
                    13,
                    0x695870,
                    false,
                    true,
                    if c.active() {
                        "Changes apply to the next session."
                    } else {
                        "I’ll hold the timer on your desktop."
                    },
                );
                self.button(
                    16,
                    249,
                    178,
                    if c.paused > 0 {
                        "Resume"
                    } else if c.active() {
                        "Pause"
                    } else {
                        "Start focus"
                    },
                    true,
                );
                self.button(
                    202,
                    249,
                    118,
                    if c.active() { "Stop" } else { "Start break" },
                    false,
                );
            }
            Page::Alarm => {
                self.text(
                    18,
                    11,
                    264,
                    20,
                    GREEN,
                    true,
                    false,
                    if c.relax {
                        "Break complete!"
                    } else {
                        "Time for a break!"
                    },
                );
                let msg = if c.relax {
                    format!("Ready to focus for {} minutes?", c.study)
                } else {
                    format!("Stretch with me for {} minutes?", c.rest)
                };
                self.text(18, 46, 300, 15, INK, false, false, &msg);
                self.button(
                    14,
                    85,
                    122,
                    if c.relax {
                        "Start focus"
                    } else {
                        "Start break"
                    },
                    true,
                );
                self.button(142, 85, 100, "Snooze 5m", false);
                self.button(248, 85, 75, "Dismiss", false);
            }
            Page::Ask(id) => {
                let (title, label) = match id {
                    10 => (
                        if s.care.full <= 22 {
                            "I’m hungry!"
                        } else {
                            "Our usual mealtime?"
                        },
                        "Feed a meal",
                    ),
                    12 => ("Up for our usual game?", "Play fetch"),
                    _ => ("Time for a little snooze?", "Take a nap"),
                };
                self.text(18, 12, 266, 18, GREEN, true, false, title);
                self.button(16, 55, 178, label, true);
                self.button(202, 55, 118, "Later", false);
            }
            _ => {}
        }
    }
    unsafe fn paint(&self, s: State) {
        if s.page != Page::Care {
            self.special(s);
            return;
        }
        if s.game.is_some() {
            self.rect(0, 0, WIDTH, 62, 18, INK);
            self.rect(2, 2, WIDTH - 4, 56, 16, PAPER);
            self.text(16, 4, 262, 16, GREEN, true, false, "Grab the red ball");
            self.text(
                16,
                27,
                265,
                13,
                INK,
                false,
                false,
                "Drag to place it or flick to throw farther.",
            );
            self.rect(288, 12, 34, 34, 17, 0xeee7dc);
            self.text(288, 12, 34, 22, INK, false, true, "×");
            return;
        }
        let height = page_height(s);
        self.rect(0, 0, WIDTH, height, 21, INK);
        self.rect(2, 2, WIDTH - 4, height - 6, 19, PAPER);
        let first = s.profile.is_none();
        if s.picker {
            let title = if s.detail.is_some() {
                "Pet profile"
            } else if first {
                "Choose your main pet"
            } else {
                "Pets & quests"
            };
            self.text(
                18,
                9,
                if first { 265 } else { 162 },
                20,
                INK,
                true,
                false,
                title,
            );
            if !first || s.detail.is_some() {
                self.rect(198, 13, 76, 31, 15, 0xd4f1e2);
                self.text(198, 16, 76, 14, GREEN, true, true, "Back");
            }
        } else {
            self.text(16, 9, 90, 21, INK, true, false, &names::label(s.kind));
            let clock_label = s.clock.label();
            self.button(
                16,
                319,
                167,
                if s.clock.active() {
                    &clock_label
                } else {
                    "Pomodoro timer"
                },
                false,
            );
            self.button(
                191,
                319,
                129,
                if biome::bounds().is_some() {
                    "Hide biome"
                } else {
                    "Show biome"
                },
                false,
            );
            self.rect(16, 274, 188, 36, 14, GREEN);
            self.text(16, 279, 188, 15, 0xffffff, true, true, "Roam now");
            self.rect(213, 274, 107, 36, 14, 0xeee7dc);
            self.text(213, 279, 107, 15, INK, true, true, "Rename");
            self.rect(111, 13, 72, 31, 15, 0xeee6ff);
            self.text(111, 16, 72, 14, 0x674aa3, true, true, "Traits");
            self.rect(190, 13, 86, 31, 15, 0xd4f1e2);
            self.text(190, 16, 86, 14, GREEN, true, true, "Pets  ▾");
        }
        self.rect(288, 12, 34, 34, 17, 0xeee7dc);
        self.text(288, 12, 34, 22, INK, false, true, "×");
        if s.picker {
            if let Some(k) = s.detail {
                self.detail(s, k);
                return;
            }
            let caption = if let Some(p) = s.profile {
                format!("Earn pets with {} · Main pet", names::label(p.main))
            } else {
                "Preview a pet before you choose.".into()
            };
            self.text(18, 44, 303, 13, 0x66556a, false, false, &caption);
            let day = progress::today();
            for (i, k) in Species::ALL.into_iter().enumerate() {
                let x = 16 + i as i32 % 3 * 104;
                let y = 72 + i as i32 / 3 * 99;
                let active = !first && k == s.kind;
                let locked = s.profile.is_some_and(|p| !p.allowed(k));
                let caption = match s.profile {
                    None => progress::nature(k).name.into(),
                    Some(p) if p.main == k => "Main pet".into(),
                    Some(p) if p.allowed(k) => {
                        if active {
                            "Active".into()
                        } else {
                            "Unlocked".into()
                        }
                    }
                    Some(p) => {
                        let q = p.quest(k, day).unwrap();
                        format!("{} {}/{}", q.name, q.count, q.goal)
                    }
                };
                self.rect(x, y, 96, 93, 12, if active { GREEN } else { 0xe6ded5 });
                self.rect(
                    x + 2,
                    y + 2,
                    92,
                    89,
                    10,
                    if active {
                        0xd4f1e2
                    } else if locked {
                        0xf1edf3
                    } else {
                        0xfff4de
                    },
                );
                self.portrait(k, x + 24, y + 3, 1);
                if locked {
                    self.rect(x + 77, y + 9, 10, 12, 5, 0x776381);
                    self.rect(x + 79, y + 11, 6, 8, 3, 0xf1edf3);
                    self.rect(x + 75, y + 15, 14, 10, 3, 0x776381);
                    self.rect(x + 81, y + 18, 2, 4, 1, PAPER);
                }
                self.text(x, y + 48, 96, 14, INK, true, true, k.label());
                self.text(
                    x,
                    y + 67,
                    96,
                    12,
                    if locked { 0x6a5179 } else { GREEN },
                    true,
                    true,
                    &caption,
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
fn page_height(s: State) -> i32 {
    match s.page {
        Page::Timer => 304,
        Page::Alarm => 139,
        Page::Ask(_) => 109,
        Page::Care if s.game.is_some() => 62,
        Page::Care if s.picker => HEIGHT,
        Page::Care => 374,
    }
}
pub fn hit(x: i32, y: i32) -> u32 {
    if (284..327).contains(&x) && (8..50).contains(&y) {
        return 20;
    }
    let c = state().clock;
    match state().page {
        Page::Timer => {
            return match (x, y) {
                (121..=162, 130..=166) => 41,
                (277..=318, 130..=166) => 42,
                (121..=162, 175..=211) => 43,
                (277..=318, 175..=211) => 44,
                (16..=194, 249..=285) => 45,
                (202..=320, 249..=285) => {
                    if c.active() {
                        46
                    } else {
                        47
                    }
                }
                _ => 0,
            }
        }
        Page::Alarm => {
            return match (x, y) {
                (14..=136, 85..=121) => {
                    if c.relax {
                        49
                    } else {
                        47
                    }
                }
                (142..=242, 85..=121) => 48,
                (248..=323, 85..=121) => 46,
                _ => 0,
            }
        }
        Page::Ask(id) => {
            return match (x, y) {
                (16..=194, 55..=91) => id,
                (202..=320, 55..=91) => 20,
                _ => 0,
            }
        }
        Page::Care => {}
    }
    if state().game.is_some() {
        return 0;
    }
    let s = state();
    if (10..50).contains(&y) {
        if !s.picker && (111..183).contains(&x) {
            return 27;
        }
        if (190..278).contains(&x) && (s.profile.is_some() || s.detail.is_some() || !s.picker) {
            return 25;
        }
    }
    if let Some(k) = s.detail {
        if (123..276).contains(&x)
            && (117..150).contains(&y)
            && s.profile.is_none_or(|p| p.allowed(k))
        {
            return 28;
        }
        if (18..318).contains(&x)
            && (227..266).contains(&y)
            && s.profile.is_none_or(|p| p.allowed(k))
        {
            return 26;
        }
        return 0;
    }
    if state().picker {
        if (16..320).contains(&x)
            && (72..264).contains(&y)
            && (x - 16) % 104 < 96
            && (y - 72) % 99 < 93
        {
            return 30 + ((x - 16) / 104 + (y - 72) / 99 * 3) as u32;
        }
        return 0;
    }
    if (319..355).contains(&y) && (16..320).contains(&x) {
        return if x <= 183 {
            40
        } else if x >= 191 {
            60
        } else {
            0
        };
    }
    if (274..311).contains(&y) {
        return match x {
            16..=204 => 18,
            213..=320 => 28,
            _ => 0,
        };
    }
    if (197..265).contains(&y) && (16..320).contains(&x) && (x - 16) % 78 < 70 {
        return 10 + ((x - 16) / 78) as u32;
    }
    0
}
pub(super) unsafe fn landscape(h: Handle, r: Rect, scene: &meadow::Scene, profile: Profile) {
    use meadow::W;
    let w = r.right - r.left;
    let height = r.bottom - r.top;
    let dpi = GetDpiForWindow(h).max(96);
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
    if bmp == 0 || bits.is_null() {
        DeleteDC(dc);
        return;
    }
    let old = SelectObject(dc, bmp);
    SelectObject(dc, GetStockObject(18));
    SelectObject(dc, GetStockObject(8));
    SetBkMode(dc, 1);
    let radius = scale(17, dpi);
    for y in 0..height {
        let sy = y * 164 / (height - scale(biome::FOOT, dpi)).max(1);
        let dy = (radius - y.min(height - y - 1)).max(0);
        let margin = radius - ((radius * radius - dy * dy) as f64).sqrt() as i32;
        let row = std::slice::from_raw_parts_mut(bits.add((y * w) as usize), w as usize);
        for (i, pixel) in row.iter_mut().enumerate() {
            let x = i as i32;
            let edge = x.min(w - 1 - x);
            *pixel = if edge < margin {
                0
            } else if edge < margin + 2 || y < 2 || y >= height - 2 {
                0x262336
            } else if sy >= 164 {
                0x242439
            } else {
                scene.pixels[(sy * W + x * W / w) as usize]
            };
        }
    }
    let paper = Paper { dc, dpi };
    paper.rect(11, 11, 144, 28, 14, 0x242439);
    for x in [22, 26] {
        for y in [20, 24, 28] {
            paper.rect(x, y, 2, 2, 1, 0xbfb8d4)
        }
    }
    paper.text(
        34,
        13,
        112,
        13,
        0xfff3d7,
        true,
        true,
        &format!("{}  ·  {}", scene.season, scene.light),
    );
    let logical_w = (w * 96 + dpi as i32 / 2) / dpi as i32;
    let footer = (height * 96 + dpi as i32 / 2) / dpi as i32 - biome::FOOT;
    paper.rect(logical_w - 40, 11, 28, 28, 14, 0x242439);
    paper.text(logical_w - 40, 11, 28, 18, 0xfff3d7, false, true, "×");
    paper.rect(14, footer + 14, 8, 8, 4, 0xffcf68);
    paper.text(
        29,
        footer + 6,
        99,
        14,
        0xfff3d7,
        true,
        false,
        &names::label(profile.active),
    );
    let many = scene.hits.iter().flatten().count() > 1;
    let label = match (many, logical_w >= 325) {
        (true, true) => "Tap a pet to switch   ·   Pets ›",
        (false, true) => "Unlock friends   ·   Quests ›",
        (true, false) => "Pets ›",
        (false, false) => "Quests ›",
    };
    paper.text(
        130,
        footer + 7,
        logical_w - 154,
        12,
        0xcbf5e5,
        true,
        true,
        label,
    );
    for j in 0..3 {
        for i in 0..3 - j {
            paper.rect(
                logical_w - 12 - i * 4,
                footer + 24 - j * 4,
                2,
                2,
                1,
                0xada9c3,
            );
        }
    }
    GdiFlush();
    for c in std::slice::from_raw_parts_mut(bits, (w * height) as usize) {
        if *c != 0 {
            *c |= 0xff000000;
        }
    }
    #[cfg(test)]
    if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
        let bytes = std::slice::from_raw_parts(bits.cast::<u8>(), (w * height * 4) as usize);
        std::fs::write(format!("{folder}/{}-{w}x{height}.raw", scene.season), bytes).unwrap();
    }
    UpdateLayeredWindow(
        h,
        0,
        &Point {
            x: r.left,
            y: r.top,
        },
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
pub unsafe fn paint(h: Handle) {
    let s = state();
    if !s.panel_open || s.panel == 0 {
        return;
    }
    let dpi = GetDpiForWindow(h);
    let w = scale(WIDTH, dpi);
    let height = scale(page_height(s), dpi);
    let p = pos(h);
    let r = monitor(center(p, s.side)).work;
    let x = (p.x + s.side / 2 - w / 2).clamp(r.left, (r.right - w).max(r.left));
    let y = if p.y - height - 6 >= r.top {
        p.y - height - 6
    } else {
        (p.y + s.side + 6).min(r.bottom - height).max(r.top)
    };
    let (x, y) = if s.profile.is_none() {
        (
            r.left + (r.right - r.left - w).max(0) / 2,
            r.top + (r.bottom - r.top - height).max(0) / 2,
        )
    } else {
        (x, y)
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
        let name = if s.page == Page::Timer {
            "timer"
        } else if s.page == Page::Alarm {
            "alarm"
        } else if matches!(s.page, Page::Ask(_)) {
            "ask"
        } else if s.detail.is_some() {
            if s.profile.is_none() {
                "confirm"
            } else {
                "traits"
            }
        } else if s.profile.is_none() {
            "starter"
        } else if s.game.is_some() {
            "fetch"
        } else if s.picker {
            "pets"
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
            command(s.owner, hit(x, y));
            0
        }
        0x10 | RIGHT_UP => {
            command(state().owner, 20);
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
    let quiet = matches!(state().page, Page::Ask(_)) && !state().on_top;
    SetWindowPos(state().panel, if quiet { -2 } else { -1 }, 0, 0, 0, 0, 0x13);
    layer(h);
    if quiet {
        let above = GetWindow(h, 3);
        if above != state().panel {
            SetWindowPos(state().panel, above, 0, 0, 0, 0, 0x13);
        }
    }
    paint(h);
    ShowWindow(state().panel, SW_SHOWNOACTIVATE);
    if state().page == Page::Care && !state().picker && state().game.is_none() {
        SetTimer(h, DISMISS, 12000, 0);
    }
    SetTimer(h, REFRESH, 30000, 0);
}
pub unsafe fn close() {
    let s = state();
    if !s.panel_open {
        return;
    }
    KillTimer(s.owner, DISMISS);
    KillTimer(s.owner, REFRESH);
    ShowWindow(s.panel, 0);
    edit(|s| {
        s.picker = false;
        s.detail = None;
        s.panel_open = false;
        s.page = Page::Care;
        s.note = ""
    });
    layer(s.owner);
}
#[test]
fn controls() {
    assert_eq!(hit(50, 290), 18);
    assert_eq!(hit(265, 295), 28);
    assert_eq!(hit(50, 214), 10);
    assert_eq!(hit(132, 224), 11);
    assert_eq!(hit(209, 220), 12);
    assert_eq!(hit(287, 232), 13);
    assert_eq!(hit(306, 24), 20);
    assert_eq!(hit(89, 240), 0)
}
