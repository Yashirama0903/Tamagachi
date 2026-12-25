//! Quests belong to the permanent starter. Each other species maps to exactly
//! one quest. Only completed actions count, and best streaks never decrease.
use crate::{
    care::{Action, Care},
    sprite::Species,
};
use std::time::{SystemTime, UNIX_EPOCH};
use Species::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Profile {
    pub main: Species,
    pub active: Species,
    pub seed: u32,
    pub last_day: u32,
    pub streak: u32,
    pub best: u32,
    pub catches: u32,
    pub strokes: u32,
    pub meals: u32,
    pub bond: u32,
    pub size: usize,
    pub above: bool,
    pub stay: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quest {
    pub name: &'static str,
    pub count: u32,
    pub goal: u32,
    pub help: &'static str,
}
impl Quest {
    pub fn done(self) -> bool {
        self.count >= self.goal
    }
}
impl Profile {
    pub fn new(main: Species, c: Care) -> Self {
        Self {
            main,
            active: main,
            seed: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos(),
            last_day: 0,
            streak: 0,
            best: 0,
            catches: 0,
            strokes: 0,
            meals: 0,
            bond: c.bond as u32,
            size: 1,
            above: false,
            stay: false,
        }
    }
    pub fn quest(self, kind: Species, today: u32) -> Option<Quest> {
        let idx = (kind as usize + 6 - self.main as usize) % 6;
        let current = if self.best >= 7 {
            self.best
        } else if today > self.last_day.saturating_add(1) {
            0
        } else {
            self.streak
        };
        let (name, count, goal, help) = match idx {
            1 => (
                "Fetch",
                self.catches,
                5,
                "Have your main pet bring the ball back.",
            ),
            2 => (
                "Pets",
                self.strokes,
                12,
                "Rub your main pet until hearts appear.",
            ),
            3 => ("Bond", self.bond, 80, "Raise your main pet’s bond to 80."),
            4 => ("Meals", self.meals, 10, "Serve ten meals to your main pet."),
            5 => (
                "Days",
                current,
                7,
                "Feed your main pet seven days in a row.",
            ),
            _ => return None,
        };
        Some(Quest {
            name,
            count,
            goal,
            help,
        })
    }
    pub fn allowed(self, kind: Species) -> bool {
        self.quest(kind, self.last_day).is_none_or(Quest::done)
    }
    pub fn record(&mut self, action: Action, c: Care, today: u32) -> bool {
        if self.active != self.main {
            return false;
        }
        let before = *self;
        self.bond = self.bond.max(c.bond as u32);
        match action {
            Action::Meal | Action::Treat => {
                if action == Action::Meal {
                    self.meals = (self.meals + 1).min(10);
                }
                if today > self.last_day {
                    self.streak = if today == self.last_day + 1 {
                        (self.streak + 1).min(7)
                    } else {
                        1
                    };
                    self.best = self.best.max(self.streak);
                    self.last_day = today;
                }
            }
            Action::Fetch => self.catches = (self.catches + 1).min(5),
            Action::Rub => self.strokes = (self.strokes + 1).min(12),
            Action::Rest => {}
        }
        Species::ALL
            .into_iter()
            .any(|k| !before.allowed(k) && self.allowed(k))
    }
    pub fn switch(&mut self, kind: Species) -> bool {
        if !self.allowed(kind) {
            return false;
        }
        self.active = kind;
        true
    }
    pub fn numbers(self) -> [u32; 13] {
        [
            self.main as u32,
            self.active as u32,
            self.seed,
            self.last_day,
            self.streak,
            self.best,
            self.catches,
            self.strokes,
            self.meals,
            self.bond,
            self.size as u32,
            self.above as u32,
            self.stay as u32,
        ]
    }
    pub fn decode(
        [m,a,seed,last_day,streak,best,catches,strokes,meals,bond,size,above,stay]:[u32;13],
    ) -> Option<Self> {
        if last_day > 100000000
            || streak > best
            || best > 7
            || catches > 5
            || strokes > 12
            || meals > 10
            || bond > 100
            || size > 2
            || above > 1
            || stay > 1
        {
            return None;
        }
        let main = *Species::ALL.get(m as usize)?;
        let active = *Species::ALL.get(a as usize)?;
        let p = Self {
            main,
            active,
            seed,
            last_day,
            streak,
            best,
            catches,
            strokes,
            meals,
            bond,
            size: size as usize,
            above: above != 0,
            stay: stay != 0,
        };
        p.allowed(active).then_some(p)
    }
}
// Local calendar days avoid missed streaks at daylight saving transitions.
fn calendar_day(y: u32, m: u32, d: u32) -> u32 {
    let year = y - u32::from(m < 3);
    let month = if m < 3 { m + 9 } else { m - 3 };
    year * 365 + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + d
}
pub fn local_time() -> [u16; 8] {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut u16);
    }
    let mut t = [0u16; 8];
    unsafe { GetLocalTime(t.as_mut_ptr()) }
    t
}
pub fn today() -> u32 {
    let t = local_time();
    calendar_day(t[0] as u32, t[1] as u32, t[3] as u32)
}
#[derive(Clone, Copy)]
pub struct Nature {
    pub name: &'static str,
    pub description: &'static str,
    pub pace: i32,
    pub speed: f64,
    pub signature: PoseKind,
}
#[derive(Clone, Copy)]
pub enum PoseKind {
    Wag,
    Leap,
    Nap,
    Watch,
}
pub fn nature(kind: Species) -> Nature {
    use PoseKind::*;
    let (name, description, pace, speed, signature) = match kind {
        RedPanda => (
            "Affectionate",
            "Gains extra bond from head rubs.",
            7,
            550.,
            Wag,
        ),
        Dragon => ("Bold", "Loves high jumps and fast chases.", 11, 730., Leap),
        Dog => ("Playful", "Gains extra bond from fetch.", 10, 690., Wag),
        Panda => (
            "Laid-back",
            "Walks slowly and recharges more at naps.",
            5,
            465.,
            Nap,
        ),
        Cat => (
            "Curious",
            "Pauses to watch and loves treats.",
            8,
            615.,
            Watch,
        ),
        Rabbit => (
            "Springy",
            "Bounces often and sprints after the ball.",
            12,
            770.,
            Leap,
        ),
    };
    Nature {
        name,
        description,
        pace,
        speed,
        signature,
    }
}
pub const REVEAL_BOND: u8 = 35;
pub fn secret(seed: u32, k: Species) -> usize {
    // An individual save assigns six distinct affinities in a stable order.
    ((seed % 6 + (k as u32) * if seed & 8 == 0 { 1 } else { 5 }) % 6) as usize
}
pub const TRAITS: [(&str, &str); 6] = [
    ("Gourmet", "Meals give 3 extra bond."),
    ("Sweet tooth", "Treats give 3 extra bond."),
    ("Quick paws", "Fetch speed increases by 20%."),
    ("Cuddly", "Petting restores 4 energy."),
    ("Deep sleeper", "Naps restore 6 extra health."),
    ("Team player", "Fetch gives 2 extra bond."),
];
pub fn reward(c: &mut Care, kind: Species, seed: u32, a: Action) {
    let add = |stat: &mut u8, n: u8| *stat = stat.saturating_add(n).min(100);
    match (kind, a) {
        (RedPanda, Action::Rub) | (Dog, Action::Fetch) | (Cat, Action::Treat) => {
            add(&mut c.bond, 2)
        }
        (Panda, Action::Rest) => add(&mut c.energy, 12),
        _ => {}
    }
    match (secret(seed, kind), a) {
        (0, Action::Meal) | (1, Action::Treat) => add(&mut c.bond, 3),
        (3, Action::Rub) => add(&mut c.energy, 4),
        (4, Action::Rest) => add(&mut c.health, 6),
        (5, Action::Fetch) => add(&mut c.bond, 2),
        _ => {}
    }
}
pub fn speed(kind: Species, seed: u32) -> f64 {
    nature(kind).speed * if secret(seed, kind) == 2 { 1.2 } else { 1. }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streak_handles_midnight_gaps_and_clock_reversal() {
        let c = Care::default();
        let mut p = Profile::new(Dragon, c);
        for day in [10, 10, 9, 11, 13] {
            p.record(Action::Treat, c, day);
        }
        assert_eq!((p.streak, p.best), (1, 2));
        assert_eq!(p.quest(RedPanda, 16).unwrap().count, 0);
        for day in 14..=19 {
            p.record(Action::Meal, c, day);
        }
        assert!(p.allowed(RedPanda));
        p.record(Action::Meal, c, 31);
        assert_eq!(p.streak, 1);
        assert!(p.allowed(RedPanda));
        assert_eq!(calendar_day(2028, 3, 1) - calendar_day(2028, 2, 28), 2);
        assert_eq!(calendar_day(2027, 1, 1) - calendar_day(2026, 12, 31), 1);
    }
    #[test]
    fn every_starter_can_unlock_every_friend() {
        for k in Species::ALL {
            let mut c = Care::default();
            let mut p = Profile::new(k, c);
            for other in Species::ALL {
                assert_eq!(p.switch(other), k == other);
            }
            c.bond = 80;
            for n in 0..12 {
                for a in [Action::Meal, Action::Fetch, Action::Rub] {
                    p.record(a, c, n + 40);
                }
            }
            for other in Species::ALL {
                assert!(p.switch(other));
                assert_eq!(p.main, k);
            }
            assert_eq!(Profile::decode(p.numbers()), Some(p));
        }
    }
    #[test]
    fn secondary_pets_cannot_unlock_friends() {
        let c = Care::default();
        let mut p = Profile::new(Rabbit, c);
        for _ in 0..5 {
            p.record(Action::Fetch, c, 200);
        }
        assert!(p.switch(RedPanda));
        let before = p;
        p.record(Action::Meal, c, 201);
        assert_eq!(p, before);
    }
    #[test]
    fn traits_are_stable_and_affect_play() {
        let mut c = Care::default();
        reward(&mut c, RedPanda, 0, Action::Meal);
        assert_eq!(c.bond, 8);
        assert!(speed(RedPanda, 2) > speed(RedPanda, 0));
        for seed in 0..20 {
            let mut tr = Species::ALL.map(|k| secret(seed, k));
            tr.sort_unstable();
            assert_eq!(tr, [0, 1, 2, 3, 4, 5]);
        }
    }
}
