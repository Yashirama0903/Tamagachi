//! Night sky panels. Paint and hit testing share the same button bounds.
use super::*;

use super::glass::{mix, INK as BASE, MINT, WHITE as TEXT};
const GOLD: u32 = 0xffd38a;
const TRACK: u32 = 0x19233d;

pub(super) fn height(s: State) -> Option<i32> {
    match s.page {
        Page::Care if s.game.is_none() && !s.picker => Some(414),
        Page::Timer => Some(414),
        Page::Alarm => Some(152),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Button(
    pub(super) u32,
    pub(super) i32,
    pub(super) i32,
    pub(super) i32,
    pub(super) i32,
);
impl Button {
    fn contains(self, x: i32, y: i32) -> bool {
        let Self(_, l, t, w, h) = self;
        (l..l + w).contains(&x) && (t..t + h).contains(&y)
    }
}
const CLOSE: Button = Button(20, 284, 12, 36, 36);
const CARE: [Button; 11] = [
    Button(27, 16, 64, 68, 32),
    Button(25, 92, 64, 74, 32),
    Button(10, 16, 236, 70, 68),
    Button(11, 94, 236, 70, 68),
    Button(12, 172, 236, 70, 68),
    Button(13, 250, 236, 70, 68),
    Button(18, 16, 316, 94, 38),
    Button(28, 242, 316, 78, 38),
    Button(40, 16, 362, 160, 38),
    Button(60, 184, 362, 136, 38),
    Button(PET_LAYER, 118, 316, 116, 38),
];
pub const PRESETS: [(u64, u64); 3] = [(15, 5), (25, 5), (50, 10)];
fn timer(c: focus::Clock) -> [Button; 10] {
    [
        Button(24, 16, 12, 36, 36),
        Button(51, 16, 220, 96, 32),
        Button(52, 120, 220, 96, 32),
        Button(53, 224, 220, 96, 32),
        Button(41, 138, 262, 42, 36),
        Button(42, 278, 262, 42, 36),
        Button(43, 138, 306, 42, 36),
        Button(44, 278, 306, 42, 36),
        Button(45, 16, 356, 176, 44),
        Button(if c.active() { 46 } else { 47 }, 200, 356, 120, 44),
    ]
}
fn alarm(relax: bool) -> [Button; 3] {
    [
        Button(if relax { 49 } else { 47 }, 14, 94, 118, 42),
        Button(48, 139, 94, 100, 42),
        Button(46, 246, 94, 76, 42),
    ]
}
pub(super) fn buttons(s: State) -> Vec<Button> {
    let mut list = match s.page {
        Page::Timer => timer(s.clock).to_vec(),
        Page::Alarm => alarm(s.clock.relax).to_vec(),
        _ => CARE.to_vec(),
    };
    list.retain(|b| hit(s, b.1 + b.3 / 2, b.2 + b.4 / 2) == b.0);
    list.push(CLOSE);
    list
}
pub(super) fn hit(s: State, x: i32, y: i32) -> u32 {
    if CLOSE.contains(x, y) {
        return 20;
    }
    let controls: &[Button] = match s.page {
        Page::Timer => &timer(s.clock),
        Page::Alarm => &alarm(s.clock.relax),
        _ => &CARE,
    };
    controls
        .iter()
        .filter(|b| match b.0 {
            51..=53 => !s.clock.active(),
            41 => s.clock.study > 1,
            42 => s.clock.study < 99,
            43 => s.clock.rest > 1,
            44 => s.clock.rest < 60,
            _ => true,
        })
        .find(|b| b.contains(x, y))
        .map_or(0, |b| b.0)
}
// Draw directly into the layered bitmap before any GDI calls. The clock
// updates once a second, and needs no separate animation timer.
impl Paper<'_> {
    fn sky(&self, pixels: &mut [u32], s: State) {
        let w = self.px(WIDTH) as usize;
        let h = pixels.len() / w;
        let scale = self.dpi as f32 / 96.;
        let tall = s.page == Page::Timer;
        let horizon = if tall {
            208.
        } else if s.page == Page::Alarm {
            85.
        } else {
            106.
        };
        let clock = s.clock;
        let fraction = if clock.active() {
            (clock.remaining(now()) as f32 / clock.duration.max(1) as f32).min(1.)
        } else {
            1.
        };
        let accent = if clock.relax { GOLD } else { MINT };
        // One height sample per pixel-art column, shared across scanlines.
        let ridges: [[f32; 4]; 113] = std::array::from_fn(|i| {
            let u = i as f32;
            let ridge = if tall {
                10. + (u - 56.).abs() * 0.2
            } else {
                6. + u * 0.05
            };
            [
                2. + (u * 0.12).cos(),
                ridge * 0.49 + (u * 0.19).sin() * 1.5,
                ridge * 0.76 + (u * 0.16).cos() * 2.,
                ridge + (u * 0.22).sin() * 2. + (u * 0.57).cos(),
            ]
        });
        for (iy, row) in pixels.chunks_exact_mut(w).enumerate() {
            let y = (iy as f32 + 0.5) / scale;
            let dy = (22. - y.min((h as f32 / scale) - y)).max(0.);
            let t = (y / horizon).min(1.);
            let sky = mix(0x263467, 0xbc8ade, t * t);
            for (ix, out) in row.iter_mut().enumerate() {
                let x = (ix as f32 + 0.5) / scale;
                let dx = (22. - x.min(WIDTH as f32 - x)).max(0.);
                let edge = 22. - (dx * dx + dy * dy).sqrt();
                if edge < 0. {
                    continue;
                }
                let mut color = glass::light(x, y);
                if y < horizon {
                    let [near, low, mid, far] = ridges[(x / 3.) as usize];
                    let v = ((horizon - y) / 3.).floor();
                    color = if v < near {
                        color
                    } else if v < low {
                        0x293352
                    } else if v < mid {
                        0x424876
                    } else if v < far {
                        0x635b91
                    } else {
                        sky
                    };
                    if !tall {
                        color = mix(0x1d2745, color, ((x - 118.) / 95.).clamp(0., 1.));
                    }
                }
                if tall {
                    let (a, b) = (x - 168., y - 129.);
                    let r = (a * a + b * b).sqrt();
                    if r < 64.5 {
                        color = mix(glass::light(x, y), 0x101a32, 0.60);
                        color = mix(color, accent, 0.15 * (r / 64.5).powi(6));
                    } else if r < 73. {
                        let sweep =
                            a.atan2(-b).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
                        let stroke = if sweep <= fraction { accent } else { 0x404e70 };
                        color = mix(color, 0x19233e, (73. - r).clamp(0., 1.));
                        color = mix(color, stroke, (3.5 - (r - 68.).abs()).clamp(0., 1.));
                    }
                }
                *out = glass::edge(color, edge, x, y, scale);
            }
        }
    }
    unsafe fn forest(&self, s: State) {
        let tall = s.page == Page::Timer;
        let floor = match s.page {
            Page::Timer => 204,
            Page::Alarm => 80,
            _ => 102,
        };
        for (x, size) in [
            (186, 2),
            (199, 3),
            (282, 2),
            (298, 3),
            (316, 4),
            (331, 2),
            (13, 4),
            (31, 2),
            (49, 3),
            (70, 2),
        ] {
            if (!tall && x < 180)
                || (tall && (85..280).contains(&x))
                || (s.page == Page::Alarm && x < 280)
            {
                continue;
            }
            for j in 0..13 {
                let half = [0, 1, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5][j];
                self.rect(
                    x - half * size,
                    floor - (13 - j as i32) * size,
                    (2 * half + 1) * size,
                    size,
                    0,
                    BASE,
                );
            }
        }
        for (x, y) in [
            (180, 16),
            (218, 28),
            (201, 48),
            (264, 17),
            (276, 43),
            (85, 35),
            (62, 61),
            (31, 109),
            (78, 145),
            (302, 78),
            (254, 105),
            (276, 128),
            (13, 73),
            (283, 60),
            (53, 127),
            (317, 111),
            (89, 85),
            (29, 47),
        ] {
            if (!tall && (x < 175 || y > 60))
                || (tall && (96..240).contains(&x))
                || s.page == Page::Alarm
            {
                continue;
            }
            self.rect(x, y, 2, 2, 0, 0xfff3ce);
            if x % 3 == 0 {
                self.rect(x - 2, y, 6, 2, 0, 0xfff3ce);
                self.rect(x, y - 2, 2, 6, 0, 0xfff3ce);
            }
        }
        if s.page != Page::Alarm {
            let (x, y) = if tall { (48, 82) } else { (194, 19) };
            for (i, line) in [
                "  ###   ", " ###    ", "###     ", "###     ", "####   #", " #######", "  ##### ",
            ]
            .iter()
            .enumerate()
            {
                for (j, b) in line.bytes().enumerate() {
                    if b == b'#' {
                        self.rect(x + j as i32 * 2, y + i as i32 * 2, 2, 2, 0, GOLD);
                    }
                }
            }
        }
        let seed = s.profile.map_or(0, |p| journal::seed(s.kind, p.seed));
        self.portrait(s.kind, seed, if tall { 245 } else { 222 }, floor - 44, 1);
    }
    unsafe fn chip(&self, b: Button, label: &str, bg: u32, fg: u32, size: i32) {
        let Button(id, x, y, w, h) = b;
        let radius = if w == 70 && h == 68 { 21 } else { h / 2 };
        self.lens(x, y, w, h, radius, bg, hover() == id);
        if label.is_empty() {
            return;
        }
        self.text(
            x + 3,
            y + (h - size - 9) / 2,
            w - 6,
            size,
            fg,
            true,
            true,
            label,
        );
    }
    pub(super) unsafe fn cards(&self, s: State) {
        self.with_pixels(|pixels| self.sky(pixels, s));
        self.forest(s);
        self.chip(CLOSE, "×", TILE, TEXT, 21);
        match s.page {
            Page::Care => self.care_card(s),
            Page::Timer => self.timer_card(s.clock),
            Page::Alarm => {
                let relax = s.clock.relax;
                self.text(
                    16,
                    12,
                    201,
                    20,
                    TEXT,
                    true,
                    false,
                    if relax {
                        "Break complete"
                    } else {
                        "Time for a break"
                    },
                );
                let prompt = if relax {
                    format!("Focus for {} min?", s.clock.study)
                } else {
                    format!("Stretch for {} min?", s.clock.rest)
                };
                self.text(16, 46, 192, 15, MUTED, false, false, &prompt);
                let [start, snooze, dismiss] = alarm(relax);
                self.chip(
                    start,
                    if relax { "Start focus" } else { "Start break" },
                    MINT,
                    BASE,
                    15,
                );
                self.chip(snooze, "Snooze 5m", TILE, TEXT, 14);
                self.chip(dismiss, "Dismiss", TILE, TEXT, 14);
            }
            _ => unreachable!(),
        }
    }
    unsafe fn care_card(&self, s: State) {
        self.text(16, 6, 161, 23, TEXT, true, false, &names::label(s.kind));
        let urgent = if s.care.full == 0 {
            life::countdown(s.kind)
        } else {
            None
        };
        let hint = if let Some(ref msg) = urgent {
            msg.as_str()
        } else if s.save_error {
            "Save unavailable · session only"
        } else if s.note.is_empty() && s.paused {
            "Motion paused"
        } else if s.note.is_empty() && s.stay {
            "Staying in place"
        } else if s.note.is_empty() {
            behavior::hint(s.kind, s.care)
        } else {
            s.note
        };
        self.text(
            16,
            35,
            181,
            14,
            if s.save_error || s.care.full <= 20 {
                GOLD
            } else {
                MUTED
            },
            false,
            false,
            hint,
        );
        self.chip(CARE[0], "Traits", 0x393756, 0xdecfff, 14);
        self.chip(CARE[1], "Pets ›", 0x234654, MINT, 14);
        self.lens(12, 105, 312, 123, 20, BASE, false);
        let c = s.care;
        for (i, (label, n, tint)) in [
            ("Fullness", c.full, GOLD),
            ("Mood", c.mood, 0xff90af),
            ("Energy", c.energy, 0xb79bff),
            ("Health", c.health, MINT),
            ("Bond", c.bond, 0x80baff),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 111 + 23 * i as i32;
            self.text(24, y, 72, 14, TEXT, false, false, label);
            self.rect(96, y + 8, 179, 7, 4, TRACK);
            if n > 0 {
                let filled = (179 * n as i32 / 100).max(3);
                self.rect(96, y + 8, filled, 7, 4, tint);
            }
            self.text(276, y, 40, 14, tint, true, true, &n.to_string());
        }
        for (i, (label, tint)) in [
            ("Meal", GOLD),
            ("Treat", 0xff90af),
            ("Play", MINT),
            ("Nap", 0xb79bff),
        ]
        .into_iter()
        .enumerate()
        {
            let b = CARE[2 + i];
            self.chip(b, "", mix(BASE, tint, 0.30), TEXT, 14);
            self.icon(b.1 + 35, b.2 + 21, i);
            self.text(b.1, b.2 + 38, 70, 14, TEXT, true, true, label);
        }
        self.chip(
            CARE[6],
            if s.paused || s.stay {
                "Resume"
            } else {
                "Roam now"
            },
            MINT,
            BASE,
            14,
        );
        self.chip(
            CARE[10],
            if s.on_top {
                "Send to back"
            } else {
                "Bring to front"
            },
            if s.on_top { 0x234654 } else { 0x393756 },
            if s.on_top { MINT } else { 0xdecfff },
            14,
        );
        self.chip(CARE[7], "Rename", TILE, TEXT, 14);
        let active = s.clock.active();
        let label = if active {
            s.clock.label()
        } else {
            "Pomodoro timer".into()
        };
        self.chip(
            CARE[8],
            &label,
            if active { 0x234654 } else { TILE },
            if active { MINT } else { TEXT },
            14,
        );
        self.chip(
            CARE[9],
            if biome::bounds().is_some() {
                "Hide biome"
            } else {
                "Show biome"
            },
            TILE,
            TEXT,
            14,
        );
    }
    unsafe fn timer_card(&self, c: focus::Clock) {
        let controls = timer(c);
        self.chip(controls[0], "‹", TILE, TEXT, 24);
        self.text(58, 15, 220, 19, TEXT, true, true, "Pomodoro");
        let n = if c.active() {
            c.remaining(now())
        } else {
            c.study * 60
        };
        let mode = if c.relax { "Break" } else { "Focus" };
        let tint = if c.relax { GOLD } else { MINT };
        self.text(117, 79, 102, 14, tint, true, true, mode);
        self.text(
            108,
            102,
            120,
            39,
            TEXT,
            true,
            true,
            &format!("{:02}:{:02}", n / 60, n % 60),
        );
        self.text(
            122,
            151,
            92,
            13,
            MUTED,
            false,
            true,
            if c.paused > 0 {
                "Paused"
            } else if c.active() {
                "Remaining"
            } else {
                "Ready"
            },
        );
        if c.active() {
            self.text(
                16,
                223,
                304,
                14,
                MUTED,
                false,
                true,
                "Changes apply to your next session.",
            );
        } else {
            for (i, (study, rest)) in PRESETS.into_iter().enumerate() {
                let selected = (study, rest) == (c.study, c.rest);
                self.chip(
                    controls[i + 1],
                    &format!("{study}m / {rest}m"),
                    if selected { 0x234654 } else { TILE },
                    if selected { MINT } else { TEXT },
                    14,
                );
            }
        }
        for (i, (title, n, max, tint)) in
            [("Focus", c.study, 99, MINT), ("Break", c.rest, 60, GOLD)]
                .into_iter()
                .enumerate()
        {
            let minus = controls[4 + 2 * i];
            let plus = controls[5 + 2 * i];
            self.rect(18, minus.2 + 14, 8, 8, 4, tint);
            self.text(35, minus.2 + 5, 100, 15, TEXT, true, false, title);
            self.chip(minus, "−", TILE, if n == 1 { 0x758099 } else { TEXT }, 20);
            self.text(
                180,
                minus.2 + 5,
                98,
                16,
                TEXT,
                true,
                true,
                &format!("{n} min"),
            );
            self.chip(plus, "+", TILE, if n == max { 0x758099 } else { TEXT }, 20);
        }
        self.chip(
            controls[8],
            if c.paused > 0 {
                "Resume"
            } else if c.active() {
                "Pause"
            } else {
                "Start focus"
            },
            tint,
            BASE,
            16,
        );
        self.chip(
            controls[9],
            if c.active() { "Stop" } else { "Start break" },
            TILE,
            if c.active() { 0xffa5b7 } else { TEXT },
            15,
        );
    }
}
#[test]
fn layer_control_leaves_roam_and_rename_separate() {
    for on_top in [false, true] {
        let s = State {
            on_top,
            ..State::default()
        };
        for x in 0..336 {
            let id = match x {
                16..=109 => 18,
                118..=233 => PET_LAYER,
                242..=319 => 28,
                _ => 0,
            };
            assert_eq!(hit(s, x, 335), id);
        }
    }
}
#[test]
fn controls_match_visible_actions() {
    let mut s = State::default();
    for b in CARE.into_iter().chain([CLOSE]) {
        assert_eq!(hit(s, b.1 + b.3 / 2, b.2 + b.4 / 2), b.0);
        assert_eq!(hit(s, b.1 + b.3, b.2), 0);
    }
    s.page = Page::Timer;
    for b in timer(s.clock) {
        assert_eq!(hit(s, b.1 + 4, b.2 + 4), b.0);
    }
    s.clock.paused = 120;
    assert_eq!(hit(s, 224, 372), 46);
    assert_eq!(hit(s, 250, 230), 0);
    s.page = Page::Alarm;
    assert_eq!(hit(s, 48, 116), 47);
    s.clock.relax = true;
    assert_eq!(hit(s, 48, 116), 49);
    assert_eq!(hit(s, 188, 116), 48);
    assert_eq!(hit(s, 268, 116), 46);
}
