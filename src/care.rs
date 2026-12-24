//! Care and play use elapsed time. No per-frame writes and no irreversible outcomes.
use std::time::{SystemTime, UNIX_EPOCH};
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct Care {
    pub full: u8,
    pub mood: u8,
    pub energy: u8,
    pub bond: u8,
    pub health: u8,
    pub at: u64,
}
impl Default for Care {
    fn default() -> Self {
        Self {
            full: 45,
            mood: 62,
            energy: 74,
            bond: 5,
            health: 90,
            at: now(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Meal,
    Treat,
    Rub,
    Rest,
    Throw(bool),
}
impl Care {
    pub fn advance(&mut self, t: u64) {
        let ticks = t.saturating_sub(self.at) / 600;
        if ticks == 0 {
            return;
        }
        self.at += ticks * 600;
        let n = ticks.min(255) as u8;
        let nourished = self.full.div_ceil(2);
        self.full = self.full.saturating_sub(n.saturating_mul(2));
        self.mood = self.mood.saturating_sub(n);
        self.energy = self.energy.saturating_add(n).min(100);
        let hungry = n.saturating_sub(nourished);
        if self.full == 0 {
            self.health = self.health.saturating_sub(hungry).max(10)
        }
    }

    pub fn apply(&mut self, a: Action) -> &'static str {
        let (food, mood, energy, bond, health, msg) = match a {
            Action::Meal if self.full == 100 => return "Already full! Try playing fetch.",
            Action::Meal => (34, 4, 5, 2, 8, "Yum! That hit the spot."),
            Action::Treat if self.full == 100 => return "Too full for a treat right now.",
            Action::Treat => (12, 15, 3, 5, 1, "A sweet treat!"),
            Action::Rub => (0, 4, 0, 2, 0, "More scratches, please!"),
            Action::Rest => (0, 1, 28, 0, 2, "A nice, cozy nap."),
            Action::Throw(true) => (-4, 10, -5, 4, 0, "Caught it!"),
            Action::Throw(false) => (-2, 2, -2, 1, 0, "So close!"),
        };
        let plus = |x: u8, y: i16| (x as i16 + y).clamp(0, 100) as u8;
        self.full = plus(self.full, food);
        self.mood = plus(self.mood, mood);
        self.energy = plus(self.energy, energy);
        self.bond = plus(self.bond, bond);
        self.health = plus(self.health, health);
        msg
    }
    pub fn hint(&self) -> &'static str {
        if self.full <= 20 {
            "My tummy is rumbling."
        } else if self.energy < 15 {
            "Time for a nap."
        } else if self.mood < 40 {
            "Let's play fetch!"
        } else {
            "Rub my head to pet me."
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Fetch {
    pub throws: u8,
    pub hits: u8,
    pub step: u32,
    pub cooldown: u8,
}
impl Fetch {
    pub fn marker(self) -> i32 {
        let t = (self.step % 80) as i32;
        100 - (t - 40).abs() * 5 / 2
    }
    pub fn goal(self) -> i32 {
        let round = self.throws.saturating_sub((self.cooldown > 0) as u8);
        [50, 72, 32][round.min(2) as usize]
    }
    pub fn tick(&mut self) {
        if self.cooldown > 0 {
            self.cooldown -= 1;
            if self.cooldown == 0 && self.throws < 3 {
                self.step = 0;
            }
        } else if self.throws < 3 {
            self.step = self.step.wrapping_add(1)
        }
    }
    pub fn toss(&mut self) -> Option<bool> {
        if self.cooldown != 0 || self.throws >= 3 {
            return None;
        }
        let hit = (self.marker() - self.goal()).abs() <= 15;
        self.hits += hit as u8;
        self.throws += 1;
        self.cooldown = 26;
        Some(hit)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meal_treat_and_pet() {
        let mut c = Care::default();
        c.apply(Action::Meal);
        assert_eq!((c.full, c.health), (79, 98));
        c.apply(Action::Treat);
        assert_eq!((c.full, c.mood, c.bond), (91, 81, 12));
        c.apply(Action::Rub);
        assert_eq!(c.bond, 14);
        c.apply(Action::Meal);
        let max = c;
        c.apply(Action::Treat);
        assert_eq!(c, max);
    }
    #[test]
    fn time_is_monotonic() {
        let mut c = Care::default();
        let t = c.at;
        c.advance(t + 1250);
        assert_eq!((c.full, c.at), (41, t + 1200));
        let copy = c;
        c.advance(t);
        assert_eq!(copy, c);
        c.advance(t + 999999);
        assert_eq!((c.full, c.health), (0, 10));
    }
    #[test]
    fn fetch_scores_once_per_throw() {
        let mut f = Fetch::default();
        for (step, expected) in [(20, true), (0, false), (13, true)] {
            f.step = step;
            let release = (f.goal(), f.marker());
            assert_eq!(f.toss(), Some(expected));
            assert_eq!((f.goal(), f.marker()), release);
            assert_eq!(f.toss(), None);
            for _ in 0..26 {
                f.tick()
            }
        }
        assert_eq!(f.hits, 2);
        assert_eq!(f.toss(), None);
    }
}
