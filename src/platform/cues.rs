//! Event-driven expressions. A new event replaces the previous accent.
//! The owner of a game, route or timer keeps control of its own pose.
use super::*;
use crate::genome::Axis;
use crate::sprite::Gesture;
use std::{
    cell::RefCell,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Event {
    Quirk,
    Groom,
    Watch,
    Nap,
    Content,
    Bored,
    Lonely,
    Loved,
    Sleepy,
    Critical,
    Hungry,
    Meal,
    Treat,
    Delight,
    Full,
    Rub,
    Fetch,
    Catch,
    Run,
    Meet,
    Walk,
    Inspect,
    Jump,
    Perch,
    Edge,
    Study,
    Half,
    Minute,
    Break,
    Alarm,
}
#[derive(Clone, Copy)]
enum Motion {
    Keep,
    Roll,
    ChaseTail,
    Sneeze,
    Stretch,
    Scratch,
    Wash,
    Ears,
    Pant,
    Yawn,
    Peek,
    Blink,
    Wag,
    Shy,
    Nap,
    Doze,
    Bounce,
    Nuzzle,
    Bored,
    Lonely,
    Hungry,
}
impl Motion {
    fn pose(self, right: bool) -> Option<Pose> {
        use Motion::*;
        let trick = |t| Pose::Act(t, 0, right);
        Some(match self {
            Keep => return None,
            Roll => trick(Trick::Roll),
            ChaseTail => trick(Trick::ChaseTail),
            Sneeze => trick(Trick::Sneeze),
            Stretch => trick(Trick::Stretch),
            Scratch => trick(Trick::Scratch),
            Wash => Pose::Groom(Gesture::Wash, 0),
            Ears => Pose::Groom(Gesture::Ears, 0),
            Pant => Pose::Groom(Gesture::Pant, 0),
            Yawn => Pose::Groom(Gesture::Yawn, 0),
            Peek => trick(Trick::Peek),
            Blink => Pose::Blink,
            Wag => Pose::Wag(0),
            Shy => trick(Trick::Shy),
            Nap => Pose::Nap(0),
            Doze => trick(Trick::Doze),
            Bounce => Pose::Bounce(0),
            Nuzzle => trick(Trick::Nuzzle),
            Bored => trick(Trick::Bored),
            Lonely => trick(Trick::Lonely),
            Hungry => Pose::Hungry(0),
        })
    }
}
#[derive(Clone, Copy)]
enum Icon {
    Star,
    Dash,
    Drop,
    Sun,
    Leaf,
    Wind,
    Moon,
    Note,
    Heart,
    Question,
    Alert,
    Bowl,
    Spark,
    Clock,
}
impl Icon {
    fn pixels(self) -> ([u8; 7], u32) {
        use self::Icon::*;
        match self {
            Star => ([8, 28, 127, 62, 28, 54, 34], 0xffef80),
            Dash => ([0, 6, 12, 127, 24, 48, 0], 0xffc16b),
            Drop => ([8, 8, 28, 62, 62, 62, 28], 0x75dfff),
            Sun => ([73, 8, 28, 127, 28, 8, 73], 0xffcb5c),
            Leaf => ([3, 15, 29, 59, 55, 30, 32], 0xa7fa84),
            Wind => ([0, 6, 1, 126, 0, 62, 4], 0xceefff),
            Moon => ([14, 28, 56, 56, 57, 31, 14], 0xfada9d),
            Note => ([15, 9, 9, 9, 57, 59, 3], 0xcfb0ff),
            Heart => ([0, 54, 127, 127, 62, 28, 8], 0xff799e),
            Question => ([28, 34, 2, 4, 8, 0, 8], 0xffefbf),
            Alert => ([28, 28, 28, 8, 8, 0, 8], 0xff675f),
            Bowl => ([8, 20, 42, 0, 127, 62, 28], 0xffc379),
            Spark => ([8, 9, 28, 127, 28, 72, 8], 0x91ffe1),
            Clock => ([28, 42, 73, 77, 65, 34, 28], 0xffda78),
        }
    }
}
#[derive(Clone, Copy)]
struct Cue {
    event: Event,
    animation: Motion,
    icon: Icon,
    axis: Axis,
    weight: u32,
    ms: u64,
    cooldown: u64,
    label: &'static str,
}
include!(concat!(env!("OUT_DIR"), "/cues.rs"));
struct History {
    last: [u64; 100],
    show: Option<(usize, Instant)>,
    turn: u32,
}
thread_local! {static HISTORY:RefCell<[History;6]>=RefCell::new(std::array::from_fn(|_|History{last:[0;100],show:None,turn:0}));}
pub(super) fn forget(k: Species) {
    HISTORY.with(|cell| {
        cell.borrow_mut()[k as usize] = History {
            last: [0; 100],
            show: None,
            turn: 0,
        }
    });
}
fn select(
    history: &History,
    event: Event,
    genes: crate::genome::Genome,
    t: u64,
    roll: u32,
) -> Option<usize> {
    let mut sum = 0;
    let mut choices = [(0, 0); 100];
    let mut n = 0;
    for (i, c) in CUES.iter().enumerate() {
        if c.event != event || t.saturating_sub(history.last[i]) < c.cooldown {
            continue;
        }
        sum += c.weight * (1 + genes.weight(c.axis));
        choices[n] = (sum, i);
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let ticket = roll % sum;
    choices[..n]
        .iter()
        .find(|(end, _)| ticket < *end)
        .map(|&(_, i)| i)
}
pub(super) fn clear(k: Species) {
    HISTORY.with(|h| h.borrow_mut()[k as usize].show = None)
}
pub(super) fn emit(k: Species, event: Event) -> Option<Pose> {
    let s = state();
    let seed = journal::seed(k, s.profile?.seed);
    let genes = journal::genes(k, seed);
    HISTORY.with(|cell| {
        let mut h = cell.borrow_mut();
        let history = &mut h[k as usize];
        let t = now();
        let roll = behavior::drive::sample(seed ^ t as u32, k, history.turn);
        history.turn = history.turn.wrapping_add(1);
        history.show = None;
        let i = select(history, event, genes, t, roll)?;
        let c = CUES[i];
        history.last[i] = t;
        history.show = Some((i, Instant::now() + Duration::from_millis(c.ms)));
        journal::remember(k, c.label);
        c.animation.pose(roll & 1024 != 0)
    })
}
pub(super) fn decorate(buf: &mut [u32], side: usize, k: Species, pose: Pose) {
    if matches!(
        pose,
        Pose::Idle | Pose::Ball | Pose::BallRoll(_) | Pose::Picked
    ) || side < 40
    {
        return;
    }
    let Some((i, end)) = HISTORY.with(|h| h.borrow()[k as usize].show) else {
        return;
    };
    let left = end.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return;
    }
    let c = CUES[i];
    let (rows, color) = c.icon.pixels();
    let scale = (side / 48).max(1);
    let elapsed = c.ms.saturating_sub(left.as_millis() as u64);
    let y = 2 * scale + scale * ((elapsed / 160) % 3) as usize;
    let x = side - 10 * scale;
    for outline in [true, false] {
        let pad = if outline { scale } else { 0 };
        for (j, row) in rows.iter().enumerate() {
            for u in 0..7 {
                if row & (64 >> u) == 0 {
                    continue;
                }
                for v in y + j * scale - pad..y + (j + 1) * scale + pad {
                    buf[v * side + x + u * scale - pad..v * side + x + (u + 1) * scale + pad].fill(
                        if outline {
                            0xff291f3a
                        } else {
                            color | 0xff000000
                        },
                    );
                }
            }
        }
    }
}
#[test]
fn every_entry_is_selectable_and_visible() {
    let genes = crate::genome::Genome::founder(Species::Cat, 23, [0; 16]);
    let mut h = History {
        last: [0; 100],
        show: None,
        turn: 0,
    };
    for (i, c) in CUES.iter().enumerate() {
        h.last.fill(100);
        h.last[i] = 0;
        assert_eq!(select(&h, c.event, genes, 100, 2), Some(i));
        h.last[i] = 100;
        assert_eq!(select(&h, c.event, genes, 100, 2), None);
        assert!(c.icon.pixels().0.iter().any(|&r| r != 0));
        HISTORY
            .with(|s| s.borrow_mut()[0].show = Some((i, Instant::now() + Duration::from_secs(2))));
        let mut frame = vec![0; 64 * 64];
        decorate(
            &mut frame,
            64,
            Species::RedPanda,
            c.animation.pose(true).unwrap_or(Pose::Happy),
        );
        assert!(frame.iter().any(|&c| c != 0));
        clear(Species::RedPanda);
        frame.fill(0);
        decorate(&mut frame, 64, Species::RedPanda, Pose::Happy);
        assert!(frame.iter().all(|&c| c == 0));
    }
}
