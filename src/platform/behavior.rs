//! Decisions happen at idle boundaries. Short investigations never take over
//! the shared route used for long walks and fetch. No pointer history is saved.
use super::*;
use routines::Memory;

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
    Jump(Point, Point),
    Inspect(Point, bool),
    Follow,
    Dodge(Point, bool),
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Choice {
    Stay(Pose),
    Walk,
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
pub(super) fn jump(at: Point, side: i32, work: Rect, requested: bool) -> Option<Visit> {
    let clear = |a, b| route::clear(a, b, work, side);
    let mut goal = parkour::landing(at, side, &desktop::real_icons(), work, clear);
    if requested && goal.is_none() {
        goal = parkour::open_space(at, side, clear);
    }
    goal.map(|p| Visit::Jump(at, p))
}
pub(super) unsafe fn idle(k: Species, turn: u32, at: Point, side: i32, mobile: bool) -> Choice {
    let mobile = mobile && !social::playing();
    use Choice::*;
    let s = state();
    let seed = s.profile.map_or(0, |p| p.seed);
    let m = routines::memory(k);
    let c = care(k);
    if let Some(p) = reaction(c, m, now(), turn) {
        return Stay(p);
    }
    let pt = cursor();
    if !s.panel_open && turn % 3 != 2 {
        if let Some(choice) = notice(temper(k, seed), at, pt, side, mobile) {
            return choice;
        }
    }
    let step = turn % 10;
    let round = turn / 10;
    let offset = progress::secret(seed, k);
    if mobile && (step == 2 || k == Species::Cat && step == 7) {
        let area = monitor(center(at, side)).work;
        if round % 2 == 0 {
            if let Some(v) = jump(at, side, area, false) {
                return Go(v);
            }
        }
        if let Some(visit) = nearby_icon(at, side, area) {
            return Go(visit);
        }
    }
    let trick = |j| {
        Pose::Act(
            Trick::SOLO[(round as usize * 3 + j + offset) % 5],
            0,
            (turn.wrapping_add(k as u32)) % 2 == 0,
        )
    };
    Stay(match step {
        0 | 5 if mobile => return Walk,
        1 => trick(0),
        3 => trick(1),
        7 => trick(2),
        4 | 8 => k.groom(round * 2 + u32::from(step == 8), 0),
        6 => favorite(m).unwrap_or(match progress::nature(k).signature {
            PoseKind::Wag => Pose::Wag(0),
            PoseKind::Leap => Pose::Bounce(0),
            PoseKind::Nap => Pose::Nap(0),
            PoseKind::Watch => Pose::Act(Trick::Peek, 0, false),
        }),
        9 => Pose::Blink,
        _ => Pose::Wag(0),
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
            Self::Jump(start, goal) => {
                if d < side as f64 * 0.62
                    || i >= parkour::FRAMES
                    || at != parkour::sample(start, goal, side, i)
                {
                    return (at, Pose::Idle);
                }
                let next = parkour::sample(start, goal, side, i + 1);
                if !route::clear(at, next, area, side)
                    || !unsafe { friends::separated(next, side, h) }
                {
                    return (at, Pose::Idle);
                }
                let right = goal.x > start.x;
                return (
                    next,
                    if next == goal {
                        Pose::Act(Trick::Balance, 0, right)
                    } else {
                        Pose::Trot(i + 1, right)
                    },
                );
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

    #[test]
    fn jump_completes_in_open_space_and_stops_for_cursor_or_drag() {
        let area = Rect {
            left: 0,
            top: 0,
            right: 1400,
            bottom: 900,
        };
        let start = Point { x: 850, y: 400 };
        let away = Point { x: 50, y: 30 };
        let hop = jump(start, 96, area, true).unwrap();
        assert_eq!(
            hop.step(start, 96, area, center(start, 96), 0, 0),
            (start, Pose::Idle)
        );
        assert_eq!(hop.step(start, 96, area, away, 5, 0), (start, Pose::Idle));
        let mut at = start;
        for i in 0..parkour::FRAMES {
            let (next, pose) = hop.step(at, 96, area, away, i, 0);
            assert!(route::clear(at, next, area, 96));
            if i + 1 == parkour::FRAMES {
                assert_eq!(pose, Pose::Act(Trick::Balance, 0, false));
            } else {
                assert_eq!(pose, Pose::Trot(i + 1, false));
                assert!(next.y < start.y);
            }
            at = next;
        }
        assert_eq!(at, Point { x: 754, y: 400 });
    }
}
