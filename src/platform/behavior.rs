//! Decisions happen at idle boundaries. Short investigations never take over
//! the shared route used for long walks and fetch. No pointer history is saved.
use super::*;
use routines::Memory;
pub(super) mod drive;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Temper {
    Follower,
    Observer,
    Timid,
}
impl Temper {
    pub fn label(self) -> &'static str {
        match self {
            Self::Follower => "Follows the cursor",
            Self::Observer => "Watches the cursor",
            Self::Timid => "Shy around cursors",
        }
    }
}
pub(super) fn temper(k: Species, seed: u32) -> Temper {
    use Temper::*;
    match k {
        Species::Dog => Follower,
        Species::Cat => Observer,
        Species::Rabbit => Timid,
        _ => [Follower, Observer, Timid][progress::secret(seed, k) % 3],
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Feeling {
    Hungry,
    Sleepy,
    Lonely,
    Bored,
    Loved,
    Content,
}
fn feeling(c: Care, m: Memory, t: u64) -> Feeling {
    use Feeling::*;
    let age = t.saturating_sub(m.last);
    if c.health <= 35 || (m.last != 0 && age >= 86_400 && c.mood < 40) {
        Lonely
    } else if c.full <= 22 {
        Hungry
    } else if c.energy < 20 {
        Sleepy
    } else if m.last != 0 && age < 120 {
        Loved
    } else if c.mood < 35 || (m.last != 0 && age >= 5400) {
        Bored
    } else {
        Content
    }
}
pub(super) fn hint(k: Species, c: Care) -> &'static str {
    match feeling(c, routines::memory(k), now()) {
        Feeling::Lonely if c.full <= 22 => "I missed you. A meal?",
        Feeling::Lonely => "Stay a little while?",
        Feeling::Bored => "Can we play fetch?",
        Feeling::Loved => "That made my day!",
        _ => c.hint(),
    }
}
pub(super) fn care(k: Species) -> Care {
    let s = state();
    let mut c = if s.kind == k {
        s.care
    } else if let Some(c) = s.sessions[k as usize] {
        c
    } else {
        let (c, error) = read_care(k as u8);
        if !error {
            edit(|v| v.sessions[k as usize] = Some(c))
        }
        c
    };
    c.advance(now());
    c
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Visit {
    Jump(ledge::Jump),
    Inspect(Point, bool),
    Outing { goal: Point, fast: bool },
    Follow,
    Dodge(Point, bool),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Choice {
    Stay(Pose),
    Go(Visit),
}
fn inspect(at: Point, side: i32, icons: &[Rect], clear: impl Fn(Point) -> bool) -> Option<Visit> {
    let mut best = side as f64 * 8.;
    let mut pick = None;
    for r in icons {
        if r.right <= r.left || r.bottom <= r.top {
            continue;
        }
        let y = r.top + (r.bottom - r.top) / 2 - side / 2;
        for (x, right) in [(r.right + 10, false), (r.left - side - 10, true)] {
            let dest = Point { x, y };
            let d = route::distance(at, dest);
            if d < best && clear(dest) {
                best = d;
                pick = Some(Visit::Inspect(dest, right))
            }
        }
    }
    pick
}
pub(super) fn nearby_icon(at: Point, side: i32, work: Rect) -> Option<Visit> {
    inspect(at, side, &desktop::real_icons(), |p| {
        route::clear(at, p, work, side)
    })
}
fn notice(temper: Temper, at: Point, p: Point, side: i32, mobile: bool) -> Option<Choice> {
    let mid = center(at, side);
    let d = route::distance(mid, p) / side as f64;
    if !(0.68..=3.6).contains(&d) {
        return None;
    }
    let right = p.x > mid.x;
    Some(match temper {
        Temper::Follower if mobile && d > 1.15 => Choice::Go(Visit::Follow),
        Temper::Timid if mobile && d < 2.0 => {
            let goal = Point {
                x: at.x + if right { -side } else { side },
                y: at.y + (mid.y - p.y) / 3,
            };
            Choice::Go(Visit::Dodge(goal, right))
        }
        Temper::Timid => Choice::Stay(Pose::Act(Trick::Shy, 0, right)),
        _ => Choice::Stay(Pose::Act(Trick::Peek, 0, right)),
    })
}
fn reaction(c: Care, m: Memory, t: u64, turn: u32) -> Option<Pose> {
    use Feeling::*;
    if !turn.is_multiple_of(3) {
        return None;
    }
    Some(match feeling(c, m, t) {
        Hungry => Pose::Hungry(0),
        Lonely if c.full <= 22 && turn.is_multiple_of(2) => Pose::Hungry(0),
        Lonely => Pose::Act(Trick::Lonely, 0, false),
        Bored => Pose::Act(Trick::Bored, 0, false),
        Sleepy => Pose::Nap(0),
        Loved => Pose::Act(Trick::Nuzzle, 0, false),
        Content => return None,
    })
}
fn favorite(m: Memory) -> Option<Pose> {
    Some(match m.favorite {
        10 => Pose::Wag(0),
        11 => Pose::Groom(crate::sprite::Gesture::Wash, 0),
        12 => Pose::Act(Trick::ChaseTail, 0, false),
        13 => Pose::Nap(0),
        14 => Pose::Act(Trick::Nuzzle, 0, false),
        _ => return None,
    })
}
// Choose an open lane rather than walking into the same wall repeatedly.
// Each pet owns its destination. The shared route stays available to fetch.
fn outing(at: Point, side: i32, area: Rect, fast: bool, roll: u32) -> Option<Visit> {
    const DIRECTIONS: [(i32, i32); 8] = [
        (2, 0),
        (-2, 1),
        (1, -2),
        (0, 2),
        (-2, 0),
        (2, -1),
        (-1, 2),
        (0, -2),
    ];
    let span = if fast {
        4 + (roll % 4) as i32
    } else {
        2 + (roll % 3) as i32
    };
    for distance in [span, 2, 1] {
        for i in 0..8 {
            let (x, y) = DIRECTIONS[(i + (roll >> 12) as usize) % 8];
            let goal = Point {
                x: at.x + x * distance * side / 2,
                y: at.y + y * distance * side / 2,
            };
            if route::clear(at, goal, area, side) {
                return Some(Visit::Outing { goal, fast });
            }
        }
    }
    None
}

// Central gate for both starting and continuing independent trips. Manual
// requests can bypass a rest period, but never a drag, panel or timer.
pub(super) fn may_roam(s: State) -> bool {
    social::available(s) && !s.panel_open && !social::playing()
}
pub(super) unsafe fn idle(k: Species, at: Point, side: i32, mobile: bool) -> Choice {
    use drive::Intent::{Explore, Favorite, Groom, Inspect, Nap, Run};
    let s = state();
    let seed = s.profile.map_or(0, |p| journal::seed(k, p.seed));
    let m = routines::memory(k);
    let c = care(k);
    let t = now();
    let mobile = mobile && !s.settings.reduced();
    if s.settings.reduced() {
        return Choice::Stay(Pose::Blink);
    }
    let (intent, roll) = drive::decide(k, seed, c, m, mobile, t);
    let right = roll & 0x100 != 0;
    if c.full == 0 && c.health <= 25 {
        return Choice::Stay(cues::emit(k, Event::Critical).unwrap_or(Pose::Hungry(0)));
    }
    if matches!(intent, Run | Explore | Inspect) {
        let area = monitor(center(at, side)).work;
        if s.settings.ledges() && drive::vigorous(c) && (intent == Inspect || roll % 4 == 0) {
            if let Some(trip) = ledge::trip(at, k, side, area, roll) {
                return Choice::Go(trip);
            }
        }
        if intent == Inspect {
            if let Some(v) = nearby_icon(at, side, area) {
                cues::emit(k, Event::Inspect);
                return Choice::Go(v);
            }
        }
        if let Some(v) = outing(at, side, area, intent == Run, roll) {
            cues::emit(
                k,
                if intent == Run {
                    Event::Run
                } else {
                    Event::Walk
                },
            );
            return Choice::Go(v);
        }
        return Choice::Stay(Pose::Act(Trick::Peek, 0, right));
    }
    if let Some(p) = reaction(c, m, t, roll) {
        let e = match feeling(c, m, t) {
            Feeling::Hungry => Event::Hungry,
            Feeling::Lonely => Event::Lonely,
            Feeling::Loved => Event::Loved,
            Feeling::Bored => Event::Bored,
            Feeling::Sleepy => Event::Sleepy,
            Feeling::Content => Event::Content,
        };
        return Choice::Stay(cues::emit(k, e).unwrap_or(p));
    }
    if !s.panel_open && roll % 3 == 1 {
        if let Some(choice) = notice(temper(k, seed), at, cursor(), side, mobile) {
            cues::emit(k, Event::Watch);
            return choice;
        }
    }
    let event = match intent {
        drive::Intent::Trick => Event::Quirk,
        Groom => Event::Groom,
        Nap => Event::Nap,
        Favorite => Event::Loved,
        _ if right => Event::Watch,
        _ => Event::Content,
    };
    if let Some(p) = cues::emit(k, event) {
        if intent != Favorite {
            return Choice::Stay(p);
        }
    }
    let signature = || match progress::nature(k).signature {
        PoseKind::Wag => Pose::Wag(0),
        PoseKind::Leap => Pose::Bounce(0),
        PoseKind::Nap => Pose::Nap(0),
        PoseKind::Watch => Pose::Act(Trick::Peek, 0, right),
    };
    Choice::Stay(match intent {
        drive::Intent::Trick => Pose::Act(
            Trick::SOLO[(roll >> 16) as usize % Trick::SOLO.len()],
            0,
            right,
        ),
        Groom => k.groom(roll >> 8, 0),
        Nap => Pose::Nap(0),
        Favorite => favorite(m).unwrap_or_else(signature),
        _ if right => Pose::Blink,
        _ => signature(),
    })
}

// Shared local animation progression. Movement is handled by the window
// because it also needs the current monitor and nearby pet positions.
pub(super) fn next_frame(p: Pose) -> Option<Pose> {
    Some(match p {
        Pose::Act(a, i, r) if i < 15 => Pose::Act(a, i + 1, r),
        Pose::Eat(i, t) if i < 7 => Pose::Eat(i + 1, t),
        Pose::Eat(..) => Pose::Happy,
        Pose::Groom(g, i) if i < 15 => Pose::Groom(g, i + 1),
        Pose::Rub(i) if i < 6 => Pose::Rub(i + 1),
        Pose::Nap(i) if i < 7 => Pose::Nap(i + 1),
        Pose::Wag(i) if i < 7 => Pose::Wag(i + 1),
        Pose::Hungry(i) if i < 4 => Pose::Hungry(i + 1),
        Pose::Bounce(i) if i < 9 => Pose::Bounce(i + 1),
        _ => return None,
    })
}
pub(super) fn toward(a: Point, b: Point, stride: i32) -> Point {
    let d = route::distance(a, b);
    if d <= stride as f64 {
        return b;
    }
    let axis =
        |start: i32, end: i32| start + ((end - start) as f64 * stride as f64 / d).round() as i32;
    Point {
        x: axis(a.x, b.x),
        y: axis(a.y, b.y),
    }
}
impl Visit {
    pub fn start(self, at: Point) -> Pose {
        let right = match self {
            Self::Outing { goal, .. } | Self::Inspect(goal, _) | Self::Dodge(goal, _) => {
                goal.x >= at.x
            }
            Self::Jump(j) => j.right(),
            Self::Follow => false,
        };
        Pose::Trot(0, right)
    }

    pub fn step(
        self,
        at: Point,
        side: i32,
        area: Rect,
        pt: Point,
        i: u8,
        h: Handle,
    ) -> (Point, Pose) {
        let mid = center(at, side);
        let d = route::distance(mid, pt);
        let (target, right, action, limit) = match self {
            Self::Jump(j) => return j.advance(at, area, side, pt, i, h),
            Self::Outing { goal, fast } => {
                let safe = route::safe(at, area, side);
                if safe != at {
                    return (safe, Pose::Idle);
                }
                let stride = if fast { side / 6 } else { side / 14 };
                let next = toward(at, goal, stride.max(3));
                if d < side as f64 * 0.65
                    || !route::clear(at, next, area, side)
                    || !unsafe { friends::separated(next, side, h) }
                {
                    return (at, Pose::Idle);
                }
                let pose = if next != goal {
                    Pose::Trot(i.wrapping_add(1), goal.x >= at.x)
                } else if fast {
                    Pose::Bounce(0)
                } else {
                    Pose::Idle
                };
                return (next, pose);
            }

            Self::Inspect(p, r) => (p, r, Trick::Peek, 68),
            Self::Follow => {
                if d > side as f64 * 4.5 {
                    return (at, Pose::Idle);
                }
                let dest = toward(mid, pt, (d - side as f64 * 0.95).max(0.) as i32);
                (
                    Point {
                        x: dest.x - side / 2,
                        y: dest.y - side / 2,
                    },
                    pt.x > mid.x,
                    Trick::Peek,
                    24,
                )
            }
            Self::Dodge(p, r) => (p, r, Trick::Shy, 12),
        };
        if d < side as f64 * 0.62 {
            return (at, Pose::Idle);
        }
        let next = toward(at, target, (side / 8).max(4));
        if at == target
            || i >= limit
            || !route::clear(at, next, area, side)
            || !unsafe { friends::separated(next, side, h) }
        {
            return (at, Pose::Act(action, 0, right));
        }
        (next, Pose::Trot(i + 1, next.x > at.x))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn outings_respect_the_whole_work_area_and_settle() {
        let work = Rect {
            left: 0,
            top: 0,
            right: 1600,
            bottom: 900,
        };
        let start = Point { x: 900, y: 420 };
        for fast in [false, true] {
            let v = outing(start, 96, work, fast, 4).unwrap();
            let mut at = start;
            for i in 0..100 {
                let (p, pose) = v.step(at, 96, work, Point::default(), i, 0);
                assert!(route::clear(at, p, work, 96));
                at = p;
                if !matches!(pose, Pose::Trot(..)) {
                    assert_eq!(pose, if fast { Pose::Bounce(0) } else { Pose::Idle });
                    break;
                }
                assert!(i < 99);
            }
            assert_ne!(at, start);
            assert_eq!(
                v.step(start, 96, work, center(start, 96), 0, 0),
                (start, Pose::Idle)
            );
        }
        assert!(outing(
            Point::default(),
            96,
            Rect {
                right: 96,
                bottom: 96,
                ..work
            },
            true,
            1
        )
        .is_none());
    }
    #[test]
    fn pets_react_to_attention_boredom_neglect_and_needs() {
        let mut c = Care::default();
        let m = Memory {
            favorite: 12,
            last: 1000,
        };
        assert_eq!(feeling(c, m, 1050), Feeling::Loved);
        assert_eq!(feeling(c, m, 7000), Feeling::Bored);
        c.mood = 18;
        assert_eq!(feeling(c, m, 90000), Feeling::Lonely);
        c.full = 10;
        assert_eq!(reaction(c, m, 90000, 6), Some(Pose::Hungry(0)));
        c.full = 45;
        c.energy = 10;
        assert_eq!(reaction(c, m, 2000, 3), Some(Pose::Nap(0)));
        assert_eq!(favorite(m), Some(Pose::Act(Trick::ChaseTail, 0, false)));
        assert_eq!(favorite(Memory { favorite: 13, ..m }), Some(Pose::Nap(0)));
    }
    #[test]
    fn cursor_never_steals_a_click_or_breaks_stay() {
        let at = Point { x: -450, y: 70 };
        let near = Point { x: -250, y: 120 };
        for t in [Temper::Follower, Temper::Timid, Temper::Observer] {
            assert_eq!(notice(t, at, center(at, 100), 100, true), None);
            assert_eq!(notice(t, at, Point { x: 0, y: 70 }, 100, true), None);
            assert!(matches!(
                notice(t, at, near, 100, false),
                Some(Choice::Stay(_))
            ));
        }
        assert_eq!(
            notice(Temper::Follower, at, near, 100, true),
            Some(Choice::Go(Visit::Follow))
        );
        assert!(
            matches!(notice(Temper::Timid,at,near,100,true),Some(Choice::Go(Visit::Dodge(p,true))) if p.x<at.x)
        );
    }
    #[test]
    fn inspect_only_accessible_icon_edges() {
        let r = Rect {
            left: 300,
            right: 380,
            top: 100,
            bottom: 195,
        };
        let at = Point { x: 100, y: 88 };
        assert_eq!(
            inspect(at, 96, &[r], |_| true),
            Some(Visit::Inspect(Point { x: 194, y: 99 }, true))
        );
        assert_eq!(inspect(at, 96, &[r], |_| false), None);
        assert_eq!(inspect(at, 96, &[], |_| true), None);
    }
}
