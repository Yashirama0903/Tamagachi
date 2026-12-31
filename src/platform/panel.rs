//! Compact non-activating care panel. Drawing and hit tests share 96 DPI coordinates.
use super::*;
mod cards;
mod glass;
pub(super) mod keyboard;
pub(super) use cards::PRESETS;
use glass::{INK, MINT, MUTED, TILE, WHITE};

thread_local! {
    static HOVER:Cell<u32>=const {Cell::new(0)};
    static GLINT:Cell<i32>=const {Cell::new(0)};
}
fn hover() -> u32 {
    HOVER.with(Cell::get)
}
#[repr(C)]
struct Tracking {
    size: u32,
    flags: u32,
    hwnd: Handle,
    time: u32,
}
#[link(name = "user32")]
extern "system" {
    fn TrackMouseEvent(track: *mut Tracking) -> i32;
}
use std::ffi::c_void;
pub const WIDTH: i32 = 336;
pub const HEIGHT: i32 = 284;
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
struct Paper<'a> {
    dib: &'a DibCache,
    width: usize,
    height: usize,
    dc: Handle,
    dpi: u32,
}
fn rgb(color: u32) -> u32 {
    (color << 8).swap_bytes()
}
impl<'a> Paper<'a> {
    fn from_dib(dib: &'a DibCache, dpi: u32) -> Self {
        Self {
            dc: dib.dc,
            dpi,
            dib,
            width: dib.w as usize,
            height: dib.h as usize,
        }
    }
    // Called only inside the exclusive DIB cache borrow. Finish pending GDI
    // operations before a CPU drawing pass and bound the slice to that pass.
    unsafe fn with_pixels(&self, paint: impl FnOnce(&mut [u32])) {
        GdiFlush();
        paint(std::slice::from_raw_parts_mut(
            self.dib.bits,
            self.width * self.height,
        ));
    }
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
        let chars = wide(msg);
        self.text_wide(x, y, w, size, color, bold, center, &chars);
    }
    unsafe fn text_wide(
        &self,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        color: u32,
        bold: bool,
        center: bool,
        chars: &[u16],
    ) {
        let font = cached_font(self.px(size), bold);
        let old = SelectObject(self.dc, font);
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
            self.text_wide(x, y + 1, w, size - 2, color, bold, center, chars);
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
            chars.as_ptr(),
            (chars.len() - 1) as i32,
            &mut rect,
            0x20 | 4 | 0x800 | 0x8000 | center as u32,
        );
        SelectObject(self.dc, old);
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
    unsafe fn portrait(&self, kind: Species, seed: u32, x: i32, y: i32, mag: i32) {
        let img = crate::sprite::render_styled(Pose::Idle, kind, seed, 0);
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
        let unlocked = s.profile.is_some_and(|p| p.allowed(k));
        let seed = if unlocked {
            s.profile.map_or(0, |p| journal::seed(k, p.seed))
        } else {
            0
        };
        let shiny = unlocked && crate::sprite::is_shiny(seed, k);
        let coat = crate::sprite::pattern(seed, k).label();
        self.lens(16, 53, 304, 101, 23, TILE, false);
        self.portrait(k, seed, 21, 54, 2);
        let title = if shiny {
            format!("{} ★", names::label(k))
        } else {
            names::label(k)
        };
        self.text(127, 63, 182, 19, WHITE, true, false, &title);
        let subtitle = if unlocked && shiny {
            format!("{} · {} · Shiny {}", k.label(), nature.name, coat)
        } else if unlocked {
            format!("{} · {} · {}", k.label(), nature.name, coat)
        } else {
            format!("{}  ·  {}", k.label(), nature.name)
        };
        self.text(
            127,
            93,
            186,
            14,
            if shiny { 0xffd38a } else { MINT },
            true,
            false,
            &subtitle,
        );
        if s.profile.is_none_or(|p| p.allowed(k)) {
            self.lens(126, 120, 145, 26, 13, INK, hover() == 28);
            self.text(
                126,
                121,
                145,
                13,
                MINT,
                true,
                true,
                if s.profile.is_none() {
                    "Name pet (optional)"
                } else {
                    "Edit name"
                },
            );
        } else {
            self.text(127, 119, 180, 13, MUTED, false, false, "Locked");
        }
        self.text(12, 155, 312, 13, WHITE, false, true, nature.description);
        let mut button = String::new();
        if s.save_error {
            self.text(
                12,
                185,
                312,
                13,
                0xffbabb,
                true,
                true,
                "Save unavailable. Please try again.",
            );
            button = "Try again".into();
        } else if let Some(p) = s.profile {
            if let Some(q) = p.quest(k, progress::today()).filter(|q| !q.done()) {
                self.text(12, 182, 312, 13, WHITE, true, true, q.help);
                self.rect(24, 218, 288, 10, 5, TILE);
                if q.count > 0 {
                    self.rect(24, 218, (288 * q.count / q.goal) as i32, 10, 5, MINT);
                }
                self.text(
                    12,
                    232,
                    312,
                    14,
                    MINT,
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
                    let (name, info) = progress::TRAITS[progress::secret(seed, k)];
                    self.text(12, 172, 312, 14, MINT, true, true, name);
                    self.text(12, 190, 312, 13, WHITE, false, true, info);
                } else {
                    self.text(
                        12,
                        183,
                        312,
                        13,
                        MUTED,
                        true,
                        true,
                        if k != s.kind {
                            "Select this pet to see its trait."
                        } else {
                            "Hidden trait revealed at 35 bond."
                        },
                    );
                }
                self.text(
                    12,
                    206,
                    312,
                    12,
                    MINT,
                    true,
                    true,
                    &format!(
                        "{}  ·  {}",
                        routines::memory(k).label(),
                        behavior::temper(k, seed).label()
                    ),
                );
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
                WHITE,
                true,
                true,
                "Your starter species is permanent.",
            );
            self.text(
                10,
                199,
                316,
                13,
                WHITE,
                false,
                true,
                "Feed every pet. Neglect can be permanent.",
            );
            button = format!("Choose {} as my main pet", names::label(k));
        }
        if unlocked {
            self.lens(18, 274, 300, 34, 17, TILE, hover() == 85);
            self.text(
                18,
                278,
                300,
                14,
                WHITE,
                true,
                true,
                "Pet journal & friendships",
            );
            self.text(16, 310, 304, 13, MUTED, false, true, journal::reason(k));
        }
        if !button.is_empty() {
            self.lens(18, 227, 300, 38, 19, MINT, hover() == 26);
            self.text(18, 232, 300, 15, INK, true, true, &button);
        }
    }
    unsafe fn button(&self, x: i32, y: i32, w: i32, label: &str, primary: bool) {
        self.lens(
            x,
            y,
            w,
            36,
            18,
            if primary { MINT } else { TILE },
            if primary {
                matches!(hover(), 10 | 12 | 13)
            } else {
                hover() == 20
            },
        );
        self.text(
            x,
            y + 5,
            w,
            15,
            if primary { INK } else { WHITE },
            true,
            true,
            label,
        )
    }
    unsafe fn special(&self, s: State) {
        self.lens(288, 12, 34, 34, 17, TILE, hover() == 20);
        self.text(288, 12, 34, 22, WHITE, false, true, "×");
        match s.page {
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
                self.text(18, 12, 266, 18, MINT, true, false, title);
                self.button(16, 55, 178, label, true);
                self.button(202, 55, 118, "Later", false);
            }
            _ => {}
        }
    }
    unsafe fn paint(&self, s: State) {
        if cards::height(s).is_some() {
            self.cards(s);
            return;
        }
        self.backdrop();
        if s.page != Page::Care {
            self.special(s);
            return;
        }
        if s.game.is_some() {
            self.text(16, 4, 262, 16, MINT, true, false, "Grab the red ball");
            self.text(
                16,
                27,
                265,
                13,
                WHITE,
                false,
                false,
                "Drag to place it or flick to throw farther.",
            );
            self.lens(288, 12, 34, 34, 17, TILE, hover() == 20);
            self.text(288, 12, 34, 22, WHITE, false, true, "×");
            return;
        }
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
                WHITE,
                true,
                false,
                title,
            );
            if !first || s.detail.is_some() {
                self.lens(198, 13, 76, 31, 16, TILE, hover() == 25);
                self.text(198, 16, 76, 14, MINT, true, true, "Back");
            }
        }
        self.lens(288, 12, 34, 34, 17, TILE, hover() == 20);
        self.text(288, 12, 34, 22, WHITE, false, true, "×");
        if s.picker {
            if let Some(k) = s.detail {
                self.detail(s, k);
                return;
            }
            let caption = if let Some(p) = s.profile {
                format!("Complete quests with {}.", names::label(p.main))
            } else {
                "Preview a pet before you choose.".into()
            };
            self.text(18, 44, 303, 13, MUTED, false, false, &caption);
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
                self.lens(
                    x,
                    y,
                    96,
                    93,
                    22,
                    if active {
                        0x12655e
                    } else if locked {
                        INK
                    } else {
                        TILE
                    },
                    hover() == 30 + i as u32,
                );
                let tile_seed = if !locked {
                    s.profile.map_or(0, |p| journal::seed(k, p.seed))
                } else {
                    0
                };
                self.portrait(k, tile_seed, x + 24, y + 3, 1);
                if locked {
                    self.rect(x + 77, y + 9, 10, 12, 5, 0xc9c9ea);
                    self.rect(x + 79, y + 11, 6, 8, 3, INK);
                    self.rect(x + 75, y + 15, 14, 10, 3, 0xc9c9ea);
                    self.rect(x + 81, y + 18, 2, 4, 1, INK);
                } else if crate::sprite::is_shiny(tile_seed, k) {
                    self.text(x + 74, y + 5, 16, 14, 0xffd38a, true, true, "★");
                }
                self.text(x, y + 48, 96, 14, WHITE, true, true, k.label());
                self.text(
                    x,
                    y + 67,
                    96,
                    12,
                    if locked { MUTED } else { MINT },
                    true,
                    true,
                    &caption,
                );
            }
            return;
        }
    }
}
fn page_height(s: State) -> i32 {
    if s.picker
        && s.detail
            .is_some_and(|k| s.profile.is_some_and(|p| p.allowed(k)))
    {
        return 342;
    }
    cards::height(s).unwrap_or(match s.page {
        Page::Ask(_) => 109,
        Page::Care if s.game.is_some() => 62,
        _ => HEIGHT,
    })
}
pub fn hit(x: i32, y: i32) -> u32 {
    let s = state();
    if cards::height(s).is_some() {
        return cards::hit(s, x, y);
    }
    if (284..327).contains(&x) && (8..50).contains(&y) {
        return 20;
    }
    match s.page {
        Page::Ask(id) => {
            return match (x, y) {
                (16..=194, 55..=91) => id,
                (202..=320, 55..=91) => 20,
                _ => 0,
            }
        }
        _ => {}
    }
    if state().game.is_some() {
        return 0;
    }
    if (10..50).contains(&y)
        && (190..278).contains(&x)
        && (s.profile.is_some() || s.detail.is_some())
    {
        return 25;
    }
    if let Some(k) = s.detail {
        if (18..318).contains(&x)
            && (274..308).contains(&y)
            && s.profile.is_some_and(|p| p.allowed(k))
        {
            return 85;
        }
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
    0
}
struct DibCache {
    w: i32,
    h: i32,
    dc: Handle,
    bmp: Handle,
    old: Handle,
    bits: *mut u32,
}
impl Drop for DibCache {
    fn drop(&mut self) {
        if self.dc != 0 {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
            }
        }
    }
}
impl DibCache {
    const fn empty() -> Self {
        Self {
            w: 0,
            h: 0,
            dc: 0,
            bmp: 0,
            old: 0,
            bits: std::ptr::null_mut(),
        }
    }
    unsafe fn ensure(&mut self, w: i32, h: i32) -> bool {
        if self.w == w && self.h == h && self.dc != 0 && !self.bits.is_null() {
            return true;
        }
        if self.dc != 0 {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
            *self = Self::empty();
        }
        let dc = CreateCompatibleDC(0);
        if dc == 0 {
            return false;
        }
        let header = Dib {
            size: 40,
            width: w,
            height: -h,
            planes: 1,
            depth: 32,
            rest: [0; 6],
        };
        let mut bits = std::ptr::null_mut::<u32>();
        let bmp = CreateDIBSection(dc, &header, 0, &mut bits, 0, 0);
        if bmp == 0 || bits.is_null() {
            DeleteObject(bmp);
            DeleteDC(dc);
            return false;
        }
        let old = SelectObject(dc, bmp);
        SelectObject(dc, GetStockObject(18));
        SelectObject(dc, GetStockObject(8));
        SetBkMode(dc, 1);
        self.w = w;
        self.h = h;
        self.dc = dc;
        self.bmp = bmp;
        self.old = old;
        self.bits = bits;
        true
    }
}

struct FontCache(Vec<((i32, bool), Handle)>);
impl Drop for FontCache {
    fn drop(&mut self) {
        for &(_, h) in &self.0 {
            unsafe {
                DeleteObject(h);
            }
        }
    }
}

struct BiomeChromeCache {
    geom_key: (i32, i32, u32),
    margins: Vec<i32>,
    x_map: Vec<u16>,
    sy_map: Vec<i32>,
    chrome_key: (
        i32,
        i32,
        u32,
        &'static str,
        &'static str,
        Species,
        String,
        bool,
    ),
    chrome_pixels: Vec<(u32, u32)>,
    valid: bool,
}
impl BiomeChromeCache {
    const fn empty() -> Self {
        Self {
            geom_key: (0, 0, 0),
            margins: Vec::new(),
            x_map: Vec::new(),
            sy_map: Vec::new(),
            chrome_key: (0, 0, 0, "", "", Species::RedPanda, String::new(), false),
            chrome_pixels: Vec::new(),
            valid: false,
        }
    }
}

thread_local! {
    static FONTS: std::cell::RefCell<FontCache> = const { std::cell::RefCell::new(FontCache(Vec::new())) };
    static PANEL_DIB: std::cell::RefCell<DibCache> = const { std::cell::RefCell::new(DibCache::empty()) };
    static BIOME_DIB: std::cell::RefCell<DibCache> = const { std::cell::RefCell::new(DibCache::empty()) };
    static BIOME_CHROME: std::cell::RefCell<BiomeChromeCache> = const { std::cell::RefCell::new(BiomeChromeCache::empty()) };
}

unsafe fn cached_font(px: i32, bold: bool) -> Handle {
    FONTS.with(|cell| {
        let mut cache = cell.borrow_mut();
        if let Some(&(_, h)) = cache.0.iter().find(|&&(k, _)| k == (px, bold)) {
            return h;
        }
        static FACE: [u16; 9] = [
            b'S' as u16,
            b'e' as u16,
            b'g' as u16,
            b'o' as u16,
            b'e' as u16,
            b' ' as u16,
            b'U' as u16,
            b'I' as u16,
            0,
        ];
        let h = CreateFontW(
            -px,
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
            FACE.as_ptr(),
        );
        cache.0.push(((px, bold), h));
        h
    })
}

pub(super) unsafe fn landscape(h: Handle, r: Rect, scene: &meadow::Scene, profile: Profile) {
    use meadow::W;
    let w = r.right - r.left;
    let height = r.bottom - r.top;
    let dpi = GetDpiForWindow(h).max(96);
    let active_name = names::label(profile.active);
    let many = scene.hits.iter().flatten().count() > 1;

    BIOME_DIB.with(|dib_cell| {
        let mut dib = dib_cell.borrow_mut();
        if !dib.ensure(w, height) {
            return;
        }
        BIOME_CHROME.with(|ch_cell| {
            let mut ch = ch_cell.borrow_mut();
            if ch.geom_key != (w, height, dpi) {
                ch.geom_key = (w, height, dpi);
                ch.margins.clear();
                ch.sy_map.clear();
                ch.x_map.clear();
                let radius = scale(17, dpi);
                let art_h = (height - scale(biome::FOOT, dpi)).max(1);
                for y in 0..height {
                    let dy = (radius - y.min(height - y - 1)).max(0);
                    ch.margins
                        .push(radius - ((radius * radius - dy * dy) as f64).sqrt() as i32);
                    ch.sy_map.push(y * 164 / art_h);
                }
                for x in 0..w {
                    ch.x_map.push((x * W / w) as u16);
                }
                ch.valid = false;
            }
            let want_chrome = (
                w,
                height,
                dpi,
                scene.season,
                scene.light,
                profile.active,
                active_name.clone(),
                many,
            );
            if !ch.valid || ch.chrome_key != want_chrome {
                // Render static chrome once into the DIB on a zeroed background and extract non-zero pixels.
                let total = (w * height) as usize;
                std::ptr::write_bytes(dib.bits, 0, total);
                let paper = Paper::from_dib(&dib, dpi);
                paper.lens(11, 11, 144, 28, 14, TILE, false);
                for x in [22, 26] {
                    for y in [20, 24, 28] {
                        paper.rect(x, y, 2, 2, 1, 0xbfb8d4);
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
                paper.lens(logical_w - 40, 11, 28, 28, 14, TILE, false);
                paper.text(logical_w - 40, 11, 28, 18, 0xfff3d7, false, true, "×");
                paper.rect(14, footer + 14, 8, 8, 4, 0xffcf68);
                paper.text(29, footer + 6, 99, 14, 0xfff3d7, true, false, &active_name);
                let label = match (many, logical_w >= 325) {
                    (true, true) => "Drag pets out  ·  Quests ›",
                    (false, true) => "Unlock friends   ·   Quests ›",
                    (true, false) => "Drag pets out",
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
                ch.chrome_pixels.clear();
                let buf = std::slice::from_raw_parts(dib.bits, total);
                for (idx, &px) in buf.iter().enumerate() {
                    if px != 0 {
                        ch.chrome_pixels.push((idx as u32, px | 0xff000000));
                    }
                }
                ch.chrome_key = want_chrome;
                ch.valid = true;
            }

            // Blit scaled landscape directly with opaque alpha; zero GDI calls on steady-state frames!
            let w_u = w as usize;
            let buf = std::slice::from_raw_parts_mut(dib.bits, (w * height) as usize);
            for y in 0..height {
                let yu = y as usize;
                let sy = ch.sy_map[yu];
                let margin = ch.margins[yu];
                let row = &mut buf[yu * w_u..(yu + 1) * w_u];
                let m = (margin.max(0) as usize).min(w_u);
                let m_end = w_u.saturating_sub(m);
                if m > 0 {
                    row[..m].fill(0);
                    row[m_end..].fill(0);
                }
                if y < 2 || y >= height - 2 {
                    row[m..m_end].fill(0xff262336);
                } else {
                    let inner_l = (m + 2).min(m_end);
                    let inner_r = m_end.saturating_sub(2).max(inner_l);
                    row[m..inner_l].fill(0xff262336);
                    row[inner_r..m_end].fill(0xff262336);
                    if sy >= 164 {
                        let shade =
                            glass::mix(0x38496a, 0x191d36, ((sy - 164) as f32 / 22.).min(1.));
                        row[inner_l..inner_r].fill(shade | 0xff000000);
                    } else {
                        let src_row = &scene.pixels[(sy * W) as usize..((sy + 1) * W) as usize];
                        for x in inner_l..inner_r {
                            row[x] = src_row[ch.x_map[x] as usize] | 0xff000000;
                        }
                    }
                }
            }
            for &(idx, px) in &ch.chrome_pixels {
                buf[idx as usize] = px;
            }
            #[cfg(test)]
            if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
                let bytes =
                    std::slice::from_raw_parts(dib.bits.cast::<u8>(), (w * height * 4) as usize);
                std::fs::write(format!("{folder}/{}-{w}x{height}.raw", scene.season), bytes)
                    .unwrap();
            }
            UpdateLayeredWindow(
                h,
                0,
                &Point {
                    x: r.left,
                    y: r.top,
                },
                &Point { x: w, y: height },
                dib.dc,
                &Point::default(),
                0,
                &[0, 0, 255, 1],
                2,
            );
        });
    });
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
    PANEL_DIB.with(|cell| {
        let mut dib = cell.borrow_mut();
        if !dib.ensure(w, height) {
            return;
        }
        let total = (w * height) as usize;
        std::ptr::write_bytes(dib.bits, 0, total);
        let paper = Paper::from_dib(&dib, dpi);
        paper.paint(s);
        keyboard::ring(&paper);
        GdiFlush();
        for c in std::slice::from_raw_parts_mut(dib.bits, total) {
            *c = if s.settings.opaque() && *c != 0 {
                *c | 0xff000000
            } else {
                glass::compose(*c)
            };
        }
        #[cfg(test)]
        if let Ok(folder) = std::env::var("TAMAGACHI_PREVIEW") {
            let name = if s.page == Page::Timer {
                if s.clock.paused > 0 {
                    "paused"
                } else if s.clock.active() {
                    "running"
                } else {
                    "timer"
                }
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
            let bytes =
                std::slice::from_raw_parts(dib.bits.cast::<u8>(), (w * height * 4) as usize);
            std::fs::write(format!("{folder}/{name}-{w}x{height}.raw"), bytes).unwrap();
        }
        UpdateLayeredWindow(
            s.panel,
            0,
            &Point { x, y },
            &Point { x: w, y: height },
            dib.dc,
            &Point::default(),
            0,
            &[0, 0, 255, 1],
            2,
        );
    });
}
pub unsafe extern "system" fn proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x100 => {
            keyboard::key(wp);
            0
        }
        0x21 => 3,
        UP | 0x200 => {
            let s = state();
            let dpi = GetDpiForWindow(s.owner).max(96) as i32;
            let x = (lp as i16 as i32) * 96 / dpi;
            let y = ((lp >> 16) as i16 as i32) * 96 / dpi;
            let id = hit(x, y);
            if msg == UP {
                keyboard::reset();
                HOVER.with(|v| v.set(0));
                command(s.owner, id);
            } else {
                SetCursor(LoadCursorW(0, if id == 0 { 32512 } else { 32649 }));
                // Quantize the highlight to avoid repainting for every pixel.
                let band = x.div_euclid(24);
                let moved = id != 0 && GLINT.with(|v| v.replace(band)) != band;
                if HOVER.with(|v| v.replace(id)) != id || moved {
                    TrackMouseEvent(&mut Tracking {
                        size: size_of::<Tracking>() as u32,
                        flags: 2,
                        hwnd: h,
                        time: 0,
                    });
                    paint(s.owner);
                }
            }
            0
        }
        0x2a3 => {
            if HOVER.with(|v| v.replace(0)) != 0 {
                paint(state().owner);
            }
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
    social::cancel();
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
    keyboard::reset();
    let s = state();
    if !s.panel_open {
        return;
    }
    KillTimer(s.owner, DISMISS);
    KillTimer(s.owner, REFRESH);
    HOVER.with(|v| v.set(0));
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
fn cards_render_with_transparency_at_common_display_scales() {
    unsafe {
        let mut dib = DibCache::empty();
        for dpi in [96, 120, 144, 192] {
            for page in [Page::Care, Page::Timer, Page::Alarm, Page::Ask(10)] {
                let s = State {
                    page,
                    ..State::default()
                };
                let w = scale(WIDTH, dpi);
                let h = scale(page_height(s), dpi);
                assert!(dib.ensure(w, h));
                let paper = Paper::from_dib(&dib, dpi);
                paper.with_pixels(|buf| buf.fill(0));
                paper.paint(s);
                paper.with_pixels(|buf| {
                    assert_eq!(buf.len(), (w * h) as usize);
                    for i in [0, w - 1, w * (h - 1), w * h - 1] {
                        assert_eq!(buf[i as usize], 0);
                    }
                    assert!(buf.iter().any(|&p| glass::compose(p) >> 24 == 239));
                    assert!(buf.iter().any(|&p| glass::compose(p) >> 24 == 255));
                });
            }
        }
    }
}
