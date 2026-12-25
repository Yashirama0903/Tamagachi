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
        _ => return,
    };
    if let Some(p) = path() {
        add(&p, state().kind, id, progress::today(), minute(), now())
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
