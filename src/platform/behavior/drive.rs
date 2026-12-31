//! One short-lived decision history per species, independent of window swaps.
//! Only preferences are stable across launches. Activity never writes a save.
use super::*;

#[derive(Debug, Copy, Clone, PartialEq)]
pub(super) enum Intent {
    Run,
    Explore,
    Inspect,
    Trick,
    Groom,
    Nap,
    Express,
    Favorite,
}
use Intent::*;

#[derive(Default, Copy, Clone)]
pub(super) struct Mind {
    last: Option<Intent>,
    still: u8,
    turn: u32,
}

thread_local! {
    static MINDS: Cell<[Mind;6]> = Cell::default();
}

pub(in crate::platform) fn forget(k: Species) {
    MINDS.with(|slot| {
        let mut minds = slot.get();
        minds[k as usize] = Mind::default();
        slot.set(minds);
    });
}

pub(super) fn decide(
    k: Species,
    seed: u32,
    c: Care,
    m: Memory,
    mobile: bool,
    t: u64,
) -> (Intent, u32) {
    MINDS.with(|slot| {
        let mut minds = slot.get();
        let mind = &mut minds[k as usize];
        let roll = sample(seed ^ t as u32, k, mind.turn);
        let action = mind.choose(k, seed, c, m, mobile, roll);
        journal::remember(
            k,
            match action {
                Run => "Out for a sprint",
                Explore => "Exploring the desktop",
                Inspect => "Looking for a perch",
                Trick => "Practising a trick",
                Groom => "Freshening up",
                Nap => "Taking a rest",
                Express => "Watching the room",
                Favorite => "Enjoying a favorite activity",
            },
        );
        slot.set(minds);
        (action, roll)
    })
}

// A reproducible shuffle for a given pet, second and decision number.
pub(in crate::platform) fn sample(seed: u32, k: Species, turn: u32) -> u32 {
    let mut x = seed ^ (k as u32 + 1).wrapping_mul(0x9e3779b9) ^ turn.wrapping_mul(0x85ebca6b);
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}

pub(in crate::platform) fn weighted<T: Copy, const N: usize>(
    weights: [(T, u32); N],
    roll: u32,
) -> T {
    let sum = weights.iter().map(|(_, w)| *w).sum::<u32>();
    let mut ticket = roll % sum;
    for (item, weight) in weights {
        if ticket < weight {
            return item;
        }
        ticket -= weight;
    }
    unreachable!("a ticket below the total always selects an item")
}

pub(in crate::platform) fn vigorous(c: Care) -> bool {
    c.energy >= 25 && c.full > 15 && c.health > 35
}

impl Mind {
    fn choose(
        &mut self,
        k: Species,
        seed: u32,
        c: Care,
        m: Memory,
        mobile: bool,
        roll: u32,
    ) -> Intent {
        use crate::genome::Axis::*;
        let genes = journal::genes(k, seed);
        let active = vigorous(c);
        let curious = k == Species::Cat;
        let sprinter = matches!(k, Species::Dog | Species::Rabbit | Species::Dragon);
        let restless = active && mobile && (self.still >= 3 || self.turn == 0);
        let eager = m.favorite == 12 || progress::secret(seed, k) == 2;
        let mut weights = [
            (
                Run,
                if !active {
                    0
                } else {
                    8 + genes.weight(Boldness)
                        + 15 * u32::from(sprinter)
                        + 12 * u32::from(eager)
                        + u32::from(c.mood < 40) * 10
                },
            ),
            (Explore, if active { 21 } else { 4 }),
            (
                Inspect,
                genes.weight(Curiosity) + if curious { 16 } else { 2 },
            ),
            (
                Trick,
                if active {
                    9 + genes.weight(Mischief)
                } else {
                    3
                },
            ),
            (Groom, 12),
            (
                Nap,
                genes.weight(Rest) / 2
                    + if !active {
                        38
                    } else if k == Species::Panda || m.favorite == 13 {
                        17
                    } else {
                        3
                    },
            ),
            (Express, 14),
            (Favorite, if m.favorite == 0 { 0 } else { 11 }),
        ];
        for (kind, w) in &mut weights {
            let movement = matches!(kind, Run | Explore | Inspect);
            if (movement && !mobile)
                || (restless && !matches!(kind, Run | Explore))
                || Some(*kind) == self.last
            {
                *w = 0;
            }
        }
        let pick = weighted(weights, roll);
        self.last = Some(pick);
        self.still = if matches!(pick, Run | Explore) {
            0
        } else {
            self.still.saturating_add(1)
        };
        self.turn = self.turn.wrapping_add(1);
        pick
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_species_initiates_motion_and_varies_activity() {
        for k in Species::ALL {
            let mut mind = Mind::default();
            let mut runs = 0;
            let mut pauses = 0;
            for n in 0..500 {
                let prev = mind.last;
                let intent = mind.choose(
                    k,
                    11,
                    Care::default(),
                    Memory::default(),
                    true,
                    sample(51, k, n),
                );
                assert_ne!(Some(intent), prev);
                assert!(mind.still <= 3);
                if n == 0 {
                    assert_eq!(mind.still, 0)
                }
                runs += usize::from(intent == Run);
                pauses += usize::from(intent == Nap);
            }
            assert!(runs > 10 && pauses > 0);
        }
    }
    #[test]
    fn preferences_change_choices_but_quiet_modes_and_needs_win() {
        let k = Species::Dog;
        let c = Care::default();
        let fetch = Memory {
            favorite: 12,
            last: 1,
        };
        let mut extra = 0;
        for roll in 0..2000 {
            let pick = |care, mem, mobile| Mind::default().choose(k, 9, care, mem, mobile, roll);
            assert!(!matches!(pick(c, fetch, false), Run | Explore | Inspect));
            for tired in [
                Care { energy: 10, ..c },
                Care { full: 1, ..c },
                Care { health: 20, ..c },
            ] {
                assert_ne!(pick(tired, fetch, true), Run);
            }
            extra += i32::from(pick(c, fetch, true) == Run)
                - i32::from(pick(c, Memory::default(), true) == Run);
        }
        assert!(extra > 0);
    }
}
