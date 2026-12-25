//! The clock only writes on transitions. Wall-time deadlines cover sleep and restart.
use super::*;
use crate::save::{path, run};
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clock {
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
                run::<6>(
                    &p,
                    "SELECT study,rest,relax,deadline,paused,quiet FROM focus WHERE id=1",
                )
                .ok()
                .flatten()
            })
            .map(|[a, b, c, d, e, f]| Self {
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
            "INSERT OR REPLACE INTO focus VALUES(1,{},{},{},{},{},{});",
            self.study, self.rest, self.relax as u8, self.deadline, self.paused, self.quiet as u8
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
                self.deadline = t + 60 * if self.relax { self.rest } else { self.study };
                self.paused = 0;
            }
            46 => {
                self.deadline = 0;
                self.relax = false;
                self.paused = 0;
            }
            48 => {
                self.deadline = t + 300;
                self.paused = 0;
            }
            50 => self.quiet = !self.quiet,
            _ => {}
        }
    }
}
pub(super) unsafe fn control(h: Handle, id: u32) {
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
    c.event(id, now());
    c.store();
    edit(|s| s.clock = c);
    if matches!(id, 41..=44 | 50) {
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
        panel::paint(h);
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
        edit(|s| s.page = Page::Alarm);
        pose(h, Pose::Bounce(0));
        panel::open(h);
    } else {
        if !s.hidden && s.game.is_none() {
            pose(h, Pose::Clock(remain as u16, s.clock.relax));
        }
        if s.page == Page::Timer {
            panel::paint(h)
        }
    }
}
#[test]
fn clock_roundtrip() {
    let mut c = Clock::default();
    c.event(45, 1000);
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
