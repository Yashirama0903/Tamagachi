//! Learn only the local times of accepted actions inside Tamagachi.
use super::*;
use crate::save::{path, run};
use std::path::Path;
fn minute() -> u32 {
    let t = progress::local_time();
    t[4] as u32 * 60 + t[5] as u32
}
fn add(p: &Path, k: Species, id: u32, day: u32, m: u32, t: u64) {
    let sql=format!("BEGIN;DELETE FROM habits WHERE day<{}; INSERT OR REPLACE INTO habits VALUES({},{id},{day},{m},{t});COMMIT;",day.saturating_sub(14),k as u8);
    let _ = run::<1>(p, &sql);
}
pub(super) fn record(action: Action) {
    let id = match action {
        Action::Meal => 10,
        Action::Fetch => 12,
        Action::Rest => 13,
        Action::Rub => 14,
        Action::Treat => 11,
    };
    if let Some(p) = path() {
        let k = state().kind;
        add(&p, k, id, progress::today(), minute(), now());
        RECENT.with(|v| v.borrow_mut()[k as usize] = None);
    }
}
fn suggestion(p: &Path, k: Species, c: Care, day: u32, m: u32, t: u64) -> Option<u32> {
    // Distinct days prevent one long game or a pile of snacks training a routine.
    // Circular distance allows patterns that straddle midnight.
    let sql=format!("WITH recent AS (SELECT *,min(abs(minute-{m}),1440-abs(minute-{m})) AS gap FROM habits WHERE slot={} AND day>={})
    SELECT coalesce(max(CASE WHEN activity=0 THEN stamp END),0),
    coalesce(max(CASE WHEN activity=10 THEN stamp END),0),
    coalesce(max(CASE WHEN activity=12 THEN stamp END),0),
    coalesce(max(CASE WHEN activity=13 THEN stamp END),0),
    count(DISTINCT CASE WHEN day<{day} AND activity=10 AND gap<=30 THEN day END),
    count(DISTINCT CASE WHEN day<{day} AND activity=12 AND gap<=30 THEN day END),
    count(DISTINCT CASE WHEN day<{day} AND activity=13 AND gap<=30 THEN day END) FROM recent;",k as u8,day.saturating_sub(14));
    let [last, meal, game, nap, food_days, game_days, nap_days] = run::<7>(p, &sql).ok()??;
    if t.saturating_sub(last) < 3 * 3600 {
        return None;
    }
    if c.full <= 22 || (food_days >= 3 && c.full <= 66 && t.saturating_sub(meal) >= 5 * 3600) {
        return Some(10);
    }
    if c.full > 25 && game_days >= 3 && c.energy >= 20 && t.saturating_sub(game) >= 3 * 3600 {
        return Some(12);
    }
    if nap_days >= 3 && c.energy < 85 && t.saturating_sub(nap) >= 3 * 3600 {
        return Some(13);
    }
    None
}
pub(super) unsafe fn check(h: Handle) {
    let s = state();
    if s.profile.is_none()
        || s.hidden
        || s.clock.quiet
        || s.panel_open
        || s.clock.active()
        || s.game.is_some()
        || s.grab.is_some()
        || s.modal
    {
        return;
    }
    edit(|s| s.care.advance(now()));
    let Some(p) = path() else {
        return;
    };
    let m = minute();
    let day = progress::today();
    if let Some(id) = suggestion(&p, s.kind, state().care, day, m, now()) {
        social::cancel();
        add(&p, s.kind, 0, day, m, now());
        edit(|s| s.page = Page::Ask(id));
        pose(
            h,
            if id == 10 {
                Pose::Hungry(0)
            } else {
                Pose::Happy
            },
        );
        panel::open(h);
        SetTimer(h, DISMISS, 45000, 0);
    }
}
#[test]
fn reminders_learn_days_per_pet_and_cool_down() {
    let p = path().unwrap();
    let k = Species::Dog;
    let t = 5000000;
    let c = Care::default();
    for m in 0..6 {
        add(&p, k, 10, 100, m, t - 86400)
    }
    assert_eq!(suggestion(&p, k, c, 101, 1438, t), None);
    for day in 101..103 {
        add(&p, k, 10, day, 1430, t - 86400);
    }
    assert_eq!(suggestion(&p, k, c, 103, 2, t), Some(10));
    assert_eq!(suggestion(&p, k, c, 103, 720, t), None);
    assert_eq!(suggestion(&p, Species::Panda, c, 103, 2, t), None);
    let low = Care { full: 19, ..c };
    assert_eq!(suggestion(&p, k, low, 103, 720, t), Some(10));
    add(&p, k, 0, 103, 720, t);
    assert_eq!(suggestion(&p, k, low, 103, 722, t + 120), None);
    assert_eq!(suggestion(&p, k, c, 120, 2, t + 86400 * 17), None);
    std::fs::remove_file(p).unwrap();
}

// Cache only in-game actions. Each minute counts at most once per activity.
// A burst of mouse movement cannot train a preference on its own.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Memory {
    pub favorite: u8,
    pub last: u64,
}
impl Memory {
    pub fn label(self) -> &'static str {
        match self.favorite {
            10 => "Loves mealtime",
            11 => "Loves treats",
            12 => "Loves fetch",
            13 => "Loves naps",
            14 => "Loves head rubs",
            _ => "Still learning",
        }
    }
}
thread_local! {
    static RECENT:std::cell::RefCell<[Option<(u32,Memory)>;6]>=const{std::cell::RefCell::new([None;6])};
}
fn recall(p: &Path, k: Species, day: u32) -> Memory {
    let sql=format!("WITH recent AS (SELECT activity,stamp FROM habits WHERE slot={} AND day BETWEEN {} AND {day} AND activity BETWEEN 10 AND 14)
    SELECT COALESCE((SELECT activity FROM recent GROUP BY activity HAVING COUNT(*)>=3 ORDER BY COUNT(*) DESC,MAX(stamp) DESC,activity LIMIT 1),0),COALESCE(MAX(stamp),0) FROM recent",k as u8,day.saturating_sub(13));
    let [favorite, last] = run::<2>(p, &sql).ok().flatten().unwrap_or_default();
    Memory {
        favorite: favorite as u8,
        last,
    }
}
pub(super) fn forget(k: Species) {
    RECENT.with(|v| v.borrow_mut()[k as usize] = None);
}
pub(super) fn memory(k: Species) -> Memory {
    let day = progress::today();
    RECENT.with(|cache| {
        let mut v = cache.borrow_mut();
        let slot = &mut v[k as usize];
        if let Some((d, m)) = *slot {
            if d == day {
                return m;
            }
        }
        let m = path().map(|p| recall(&p, k, day)).unwrap_or_default();
        *slot = Some((day, m));
        m
    })
}
#[test]
fn favorites_change_with_care_and_ignore_prompts() {
    let db = path().unwrap();
    let k = Species::Rabbit;
    for t in 1..10 {
        add(&db, k, 14, 44, 60, t);
    }
    assert_eq!(recall(&db, k, 44).favorite, 0);
    for t in 61..64 {
        add(&db, k, 12, 44, t, t as u64);
    }
    add(&db, k, 0, 44, 90, 90);
    assert_eq!(
        recall(&db, k, 44),
        Memory {
            favorite: 12,
            last: 63
        }
    );
    assert_eq!(recall(&db, Species::Cat, 44), Memory::default());
    for t in 101..105 {
        add(&db, k, 13, 45, t, t as u64);
    }
    assert_eq!(recall(&db, k, 45).favorite, 13);
    assert_eq!(recall(&db, k, 59), Memory::default());
    std::fs::remove_file(db).unwrap();
}
