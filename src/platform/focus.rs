//! The clock only writes on transitions. Wall-time deadlines cover sleep and restart.
use super::*;
use crate::save::{path, run};
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clock {
    // Preserve the running session's length when editing the next one.
    pub duration: u64,
    pub study: u64,
    pub rest: u64,
    pub relax: bool,
    pub deadline: u64,
    pub paused: u64,
    pub quiet: bool,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            duration: 0,
            study: 25,
            rest: 5,
            relax: false,
            deadline: 0,
            paused: 0,
            quiet: false,
        }
    }
}
impl Clock {
    pub fn load() -> Self {
        path()
            .and_then(|p| {
                run::<7>(
                    &p,
                    "SELECT study,rest,relax,deadline,paused,quiet,COALESCE((SELECT seconds FROM focus_duration WHERE id=1),60*CASE WHEN relax THEN rest ELSE study END) FROM focus WHERE id=1",
                )
                .ok()
                .flatten()
            })
            .map(|[a, b, c, d, e, f, g]| Self {
                duration: g.min(5940),
                study: a.clamp(1, 99),
                rest: b.clamp(1, 60),
                relax: c != 0,
                deadline: d,
                paused: e.min(5940),
                quiet: f != 0,
            })
            .unwrap_or_default()
    }
    fn store(self) {
        let sql = format!(
            "BEGIN;INSERT OR REPLACE INTO focus VALUES(1,{},{},{},{},{},{}); INSERT OR REPLACE INTO focus_duration VALUES(1,{}); COMMIT;",
            self.study, self.rest, self.relax as u8, self.deadline, self.paused, self.quiet as u8,self.duration
        );
        if path().is_none_or(|p| run::<1>(&p, &sql).is_err()) {
            edit(|s| s.save_error = true)
        }
    }
    pub fn active(self) -> bool {
        self.deadline != 0 || self.paused != 0
    }
    pub fn remaining(self, t: u64) -> u64 {
        if self.deadline > 0 {
            self.deadline.saturating_sub(t).min(5940)
        } else {
            self.paused
        }
    }
    pub fn label(self) -> String {
        let n = self.remaining(now());
        format!(
            "{}   {:02}:{:02}",
            if self.paused > 0 {
                "Paused"
            } else if self.relax {
                "Break"
            } else {
                "Focus"
            },
            n / 60,
            n % 60
        )
    }
    fn event(&mut self, id: u32, t: u64) {
        match id {
            41 => self.study = self.study.saturating_sub(1).max(1),
            42 => self.study = (self.study + 1).min(99),
            43 => self.rest = self.rest.saturating_sub(1).max(1),
            44 => self.rest = (self.rest + 1).min(60),
            45 if self.deadline > t => {
                self.paused = self.remaining(t);
                self.deadline = 0;
            }
            45 if self.paused > 0 => {
                self.deadline = t + self.paused;
                self.paused = 0;
            }
            45 | 47 | 49 => {
                self.relax = id == 47;
                self.duration = 60 * if self.relax { self.rest } else { self.study };
                self.deadline = t + self.duration;
                self.paused = 0;
            }
            46 => {
                self.duration = 0;
                self.deadline = 0;
                self.relax = false;
                self.paused = 0;
            }
            48 => {
                self.duration = 300;
                self.deadline = t + self.duration;
                self.paused = 0;
            }
            50 => self.quiet = !self.quiet,
            51..=53 if !self.active() => {
                (self.study, self.rest) = panel::PRESETS[(id - 51) as usize]
            }
            _ => {}
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Arrival {
    home: Point,
    start: Point,
    end: Point,
}

fn lane(area: Rect, side: i32) -> (Point, Point) {
    let y = area.bottom - side;
    let height = (side * 5 / 4).min((y - area.top).max(0));
    let width = (area.right - area.left - side).max(0);
    for fraction in [88, 76, 64, 52, 40, 28, 16, 96, 4] {
        let start = Point {
            x: area.left + width * fraction / 100,
            y,
        };
        let end = Point {
            y: y - height,
            ..start
        };
        if route::safe(start, area, side) == start && route::flight(start, end, area, side) == end {
            return (start, end);
        }
    }
    let start = route::safe(
        Point {
            x: area.left + width * 3 / 4,
            y,
        },
        area,
        side,
    );
    (
        start,
        route::flight(
            start,
            Point {
                y: start.y - height,
                ..start
            },
            area,
            side,
        ),
    )
}

unsafe fn enter(h: Handle) {
    let s = state();
    let home = pos(h);
    let mut r = Rect::default();
    let fg = GetForegroundWindow();
    let pt = if fg != 0 && fg != GetShellWindow() && GetWindowRect(fg, &mut r) != 0 {
        Point {
            x: (r.left + r.right) / 2,
            y: (r.top + r.bottom) / 2,
        }
    } else {
        center(home, s.side)
    };
    let area = monitor(pt).work;
    let (start, end) = lane(area, s.side);
    edit(|s| {
        s.page = Page::Alarm;
        s.arrival = Some(Arrival { home, start, end });
    });
    KillTimer(h, ANIMATE);
    if s.paused || s.settings.reduced() || !draw(h, start, s.side, Pose::Climb(0)) {
        reveal(h);
        return;
    }
    layer(h);
    arm(h);
}
pub(super) unsafe fn reveal(h: Handle) {
    let s = state();
    KillTimer(h, ANIMATE);
    if let Some(a) = s.arrival {
        let area = monitor(center(a.end, s.side)).work;
        let at = route::safe(a.end, area, s.side);
        draw(h, at, s.side, Pose::Clock(0, s.clock.relax));
        panel::open(h);
    }
}
pub(super) unsafe fn climb(h: Handle) {
    let s = state();
    let (Some(a), Pose::Climb(i)) = (s.arrival, s.pose) else {
        return;
    };
    if i >= 32 {
        reveal(h);
        return;
    }
    let f = i + 1;
    // Three pulls. The body rises as the leading paw takes its weight,
    // with a brief rest while the other paw comes up.
    let t = f.saturating_sub(8) as i32;
    let lift = 8 * (t / 8) + [0, 0, 1, 3, 6, 7, 8, 8][t as usize % 8];
    let at = Point {
        x: a.start.x,
        y: a.start.y + (a.end.y - a.start.y) * lift / 24,
    };
    if draw(h, at, s.side, Pose::Climb(f)) {
        arm(h)
    } else {
        reveal(h)
    }
}
unsafe fn leave(h: Handle) {
    let s = state();
    if let Some(a) = s.arrival {
        KillTimer(h, ANIMATE);
        panel::close();
        edit(|s| {
            s.arrival = None;
            s.page = Page::Care;
        });
        layer(h);
        let home = route::safe(a.home, monitor(center(a.home, s.side)).work, s.side);
        draw(h, home, s.side, Pose::Idle);
    }
}
pub(super) unsafe fn control(h: Handle, id: u32) {
    if state().arrival.is_some() {
        leave(h);
    }
    if id == 40 {
        panel::close();
        if state().hidden {
            show(h, true);
        }
        edit(|s| s.page = Page::Timer);
        panel::open(h);
        return;
    }
    let mut c = state().clock;
    let resuming = c.paused > 0;
    c.event(id, now());
    if matches!(id, 45 | 47 | 48 | 49) && !resuming && c.paused == 0 {
        cues::emit(
            state().kind,
            if c.relax { Event::Break } else { Event::Study },
        );
    }
    c.store();
    edit(|s| s.clock = c);
    if matches!(id, 41..=44 | 50..=53) {
        panel::paint(h);
        return;
    }
    if id != 45 || c.paused == 0 {
        // Keep Resume and Stop available when paused.
        panel::close();
    }
    if c.active() {
        SetTimer(h, CLOCK, 1000, 0);
        tick(h);
        if c.paused > 0 {
            panel::paint(h);
        }
    } else {
        KillTimer(h, CLOCK);
        pose(h, Pose::Idle);
        layer(h);
    }
}
pub(super) unsafe fn tick(h: Handle) {
    let s = state();
    if !s.clock.active() || s.grab.is_some() || s.modal {
        return;
    }
    let remain = s.clock.remaining(now());
    if remain == 0 {
        if s.page == Page::Alarm {
            return;
        }
        KillTimer(h, CLOCK);
        fetch::stop();
        panel::close();
        if s.hidden {
            show(h, true)
        }
        cues::emit(s.kind, Event::Alarm);
        enter(h);
    } else {
        if s.clock.paused == 0 {
            if remain == 60 {
                cues::emit(s.kind, Event::Minute);
            } else if remain * 2 == s.clock.duration {
                cues::emit(s.kind, Event::Half);
            }
        }
        if !s.hidden && s.game.is_none() {
            pose(h, Pose::Clock(remain as u16, s.clock.relax));
        }
        if s.panel_open
            && s.clock.paused == 0
            && matches!(s.page, Page::Timer | Page::Care)
            && !s.picker
            && s.game.is_none()
        {
            panel::paint(h)
        }
    }
}
#[test]
fn clock_roundtrip() {
    // Older versions have only the original focus row.
    run::<1>(
        &path().unwrap(),
        "INSERT INTO focus VALUES(1,25,5,1,0,120,0)",
    )
    .unwrap();
    let legacy = Clock::load();
    assert_eq!((legacy.duration, legacy.paused), (300, 120));
    let mut c = Clock::default();
    c.event(53, 900);
    assert_eq!((c.study, c.rest), (50, 10));
    c.event(52, 910);
    c.event(45, 1000);
    c.event(42, 1030);
    c.event(51, 1031);
    assert_eq!((c.study, c.duration), (26, 1500));
    assert_eq!(c.remaining(1060), 1440);
    c.event(45, 1060);
    assert_eq!(c.remaining(9000), 1440);
    c.event(45, 9000);
    c.store();
    assert_eq!(Clock::load(), c);
    assert_eq!(c.remaining(10441), 0);
    c.event(48, 10500);
    assert_eq!(c.remaining(10501), 299);
    c.event(47, 10800);
    assert!(c.relax);
    c.event(46, 11000);
    assert!(!c.active());
    std::fs::remove_file(path().unwrap()).unwrap();
}
