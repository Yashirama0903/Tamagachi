//! Care and play use elapsed time. The separate life module handles warnings and loss.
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
    Fetch,
}
impl Care {
    pub fn advance(&mut self, t: u64) {
        // A meal lasts 9 h 27 min. Count complete intervals so frequent
        // updates and an overnight absence cost the same amount.
        let ticks = t.saturating_sub(self.at) / 1000;
        if ticks == 0 {
            return;
        }
        let previous = self.at;
        self.at += ticks * 1000;
        let n = ticks.min(255) as u8;
        let nourished = self.full;
        self.full = self.full.saturating_sub(n);
        self.mood = self
            .mood
            .saturating_sub((self.at / 3600 - previous / 3600).min(100) as u8);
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
            Action::Fetch => (-1, 10, -5, 4, 0, "Caught it!"),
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
    fn two_or_three_meals_per_day() {
        let mut c = Care {
            full: 95,
            at: 0,
            ..Care::default()
        };
        let mut offline = c;
        offline.advance(86400);
        for t in (0..=86400).step_by(60) {
            c.advance(t)
        }
        assert_eq!(offline, c);
        assert_eq!(c.full, 9);
        assert_eq!(c.mood, 39);
        let mut meals = 0;
        for t in (86400..=86400 * 8).step_by(60) {
            c.advance(t);
            if c.full <= 22 {
                c.apply(Action::Meal);
                meals += 1;
            }
        }
        assert!((14..=21).contains(&meals));
    }
    #[test]
    fn time_is_monotonic() {
        let mut c = Care::default();
        let t = c.at;
        c.advance(t + 1250);
        assert_eq!((c.full, c.at), (44, t + 1000));
        let copy = c;
        c.advance(t);
        assert_eq!(copy, c);
        c.advance(t + 999999);
        assert_eq!((c.full, c.health), (0, 10));
    }
}
