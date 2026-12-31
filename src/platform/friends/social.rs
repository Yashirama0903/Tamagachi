//! One rendezvous at a time. Participants share a clock so their paws
//! meet on the same frame. Other pets keep their own quiet idle animations.
use super::*;

#[derive(Debug, Copy, Clone, PartialEq)]
pub(in crate::platform) enum Activity {
    Chase,
    Play,
    Cuddle,
    Sleep,
    Copycat,
}
use Activity::*;
pub(in crate::platform) const ACTIVITIES: [Activity; 4] = [Chase, Play, Cuddle, Sleep];
#[derive(Clone, Copy)]
struct Actor {
    h: Handle,
    kind: Species,
    at: Point,
}
struct Duo {
    actors: [Actor; 2],
    side: i32,
    work: Rect,
    version: u64,
    path: Vec<Point>,
    activity: Activity,
    beat: u8,
    // Signed horizontal excursion; the leader starts before the follower.
    lane: i32,
    automatic: bool,
}
thread_local! {
    static DUO: std::cell::RefCell<Option<Duo>>=const{std::cell::RefCell::new(None)};
    static LAST: Cell<Option<([Species;2],Activity)>>=const{Cell::new(None)};
    static ROUND: Cell<usize>=const{Cell::new(0)};
}
pub(in crate::platform) fn playing() -> bool {
    DUO.with(|d| d.borrow().is_some())
}
pub(in crate::platform) fn paired(h: Handle) -> bool {
    DUO.with(|d| {
        d.borrow()
            .as_ref()
            .is_some_and(|p| p.actors.iter().any(|a| a.h == h))
    })
}
unsafe fn schedule(ms: u32) {
    let s = state();
    if !s.ready {
        return;
    }
    if any() && !s.paused && !s.hidden && !s.stay && (!s.settings.reduced() || playing()) {
        let ms = if s.settings.quiet() && ms > 1000 {
            ms * 3
        } else {
            ms
        };
        SetTimer(s.owner, SOCIAL, ms, 0);
    } else {
        KillTimer(s.owner, SOCIAL);
    }
}
pub(in crate::platform) unsafe fn changed() {
    cancel();
    schedule(4200)
}
unsafe fn paint(a: Actor, at: Point, pose: Pose, beat: u8) {
    let s = state();
    if s.owner == a.h {
        if s.kind != a.kind {
            return;
        }
        edit(|v| {
            v.visit = None;
            v.sparkle = beat % 6
        });
        draw(a.h, at, s.side, pose);
    } else if let Some(mut f) = get(a.kind).filter(|f| f.h == a.h && f.hold.is_none()) {
        f.visit = None;
        f.pose = pose;
        f.sparkle = beat % 6;
        put(f.kind, Some(f));
        drawing::present_as(f.h, f.side, pose, at, f.kind, f.sparkle);
    }
}
unsafe fn finish(d: Duo, completed: bool) {
    let s = state();
    for a in d.actors {
        if a.h == s.owner {
            if s.kind == a.kind
                && s.grab.is_none()
                && s.game.is_none()
                && !s.clock.active()
                && s.page != Page::Alarm
            {
                pose(a.h, Pose::Idle);
            }
        } else if let Some(f) = get(a.kind).filter(|f| f.h == a.h && f.hold.is_none()) {
            paint(a, pos(a.h), Pose::Idle, 0);
            SetTimer(f.h, ANIMATE, 1700, 0);
        }
    }
    let delay = if completed {
        let pair = d.actors.map(|a| a.kind);
        if d.automatic && journal::complete(pair, d.activity as usize).is_err() {
            edit(|s| s.save_error = true)
        }
        LAST.with(|v| v.set(Some((pair, d.activity))));
        let seed = s.profile.map_or(0, |p| p.seed);
        9000 + behavior::drive::sample(seed, pair[0], ROUND.with(Cell::get) as u32) % 9000
    } else {
        3200
    };
    schedule(delay);
}
pub(in crate::platform) unsafe fn cancel() {
    if let Some(d) = DUO.with(|v| v.take()) {
        finish(d, false)
    }
}
pub(in crate::platform) fn available(s: State) -> bool {
    s.ready
        && s.profile.is_some()
        && !s.hidden
        && !s.paused
        && !s.stay
        && s.game.is_none()
        && s.grab.is_none()
        && !s.clock.active()
        && s.page != Page::Alarm
        && !s.modal
}
fn activity(
    pair: [Species; 2],
    care: [Care; 2],
    favorites: [u8; 2],
    last: Option<Activity>,
    roll: u32,
) -> Activity {
    if care.iter().any(|c| c.energy < 25) {
        return Sleep;
    }
    if care
        .iter()
        .any(|&c| !behavior::drive::vigorous(c) || c.mood < 30)
    {
        return Cuddle;
    }
    let likes_running = pair
        .iter()
        .any(|k| matches!(k, Species::Dog | Species::Dragon | Species::Rabbit));
    let mut weights = [
        (
            Chase,
            23 + 14 * u32::from(likes_running) + 18 * u32::from(favorites.contains(&12)),
        ),
        (Play, 22),
        (Copycat, 20),
        (
            Cuddle,
            12 + 16 * u32::from(favorites.contains(&14) || pair.contains(&Species::RedPanda)),
        ),
        (
            Sleep,
            6 + 14 * u32::from(favorites.contains(&13) || pair.contains(&Species::Panda)),
        ),
    ];
    for (a, w) in &mut weights {
        if Some(*a) == last {
            *w = 0
        }
    }
    behavior::drive::weighted(weights, roll)
}

fn invitation(a: Species, b: Species, n: usize) -> Activity {
    let seed = state().profile.map_or(0, |p| p.seed);
    let roll = behavior::drive::sample(seed ^ now() as u32, a, n as u32);
    let pair = [a, b];
    activity(
        pair,
        pair.map(behavior::care),
        pair.map(|k| routines::memory(k).favorite),
        LAST.with(Cell::get).map(|(_, act)| act),
        roll,
    )
}
fn shifted(p: Point, x: i32) -> Point {
    Point { x: p.x + x, ..p }
}
fn displacement(lane: i32, beat: u8, leader: bool) -> i32 {
    // Three beats of lag on both legs. Both finish exactly where they began.
    let t = beat as i32;
    let out = (t - if leader { 0 } else { 3 }).clamp(0, 14);
    let back = (t - if leader { 21 } else { 18 }).clamp(0, 14);
    lane * (out - back) / 14
}
impl Duo {
    fn poses(&self) -> [(Point, Pose); 2] {
        let i = self.beat;
        let [a, b] = self.actors;
        let right = a.at.x < b.at.x;
        std::array::from_fn(|idx| {
            let face = right ^ (idx == 1);
            let mut at = self.actors[idx].at;
            let p = match self.activity {
                Copycat => {
                    // One pet demonstrates, the other answers, then both jump.
                    if i >= 32 {
                        Pose::Bounce(i - 32)
                    } else if i / 16 == idx as u8 {
                        Pose::Act(Trick::Roll, i % 16, face)
                    } else {
                        Pose::Act(Trick::Peek, i % 16, face)
                    }
                }
                Cuddle => Pose::Act(Trick::Nuzzle, i % 16, face),
                Play => Pose::Act(Trick::HighFive, i % 16, face),
                Sleep => Pose::Act(Trick::Doze, (i + idx as u8 * 2) % 16, face),
                Chase => {
                    let lead = face != (self.lane > 0);
                    let offset = displacement(self.lane, i, lead);
                    at = shifted(at, offset);
                    if i >= 35 {
                        Pose::Act(Trick::HighFive, i - 35, face)
                    } else if offset == displacement(self.lane, i + 1, lead) {
                        Pose::Wag(i)
                    } else {
                        Pose::Trot(i, (self.lane > 0) ^ (i >= 18))
                    }
                }
            };
            (at, p)
        })
    }
    fn duration(&self) -> (u8, u32) {
        match self.activity {
            Copycat => (42, 94),
            Chase => (51, 74),
            Play => (32, 96),
            Cuddle => (32, 124),
            Sleep => (32, 230),
        }
    }
}

// Prefer a nearby companion. Rotate the initiator so a third pet can join
// on the next round. Only the mover travels to the meeting place.
unsafe fn plan(request: Option<Activity>, n: usize) -> Option<Duo> {
    let s = state();
    let mut group = vec![Actor {
        h: s.owner,
        kind: s.kind,
        at: pos(s.owner),
    }];
    for f in all().into_iter().flatten() {
        if f.hold.is_some() {
            return None;
        }
        if f.side == s.side {
            group.push(Actor {
                h: f.h,
                kind: f.kind,
                at: pos(f.h),
            })
        }
    }
    if group.len() < 2 {
        return None;
    }
    let auto = request.is_none();
    if auto {
        let len = group.len();
        group.rotate_left(n % len);
    }
    let anchor = group[0];
    let side = s.side;
    let work = monitor(center(anchor.at, side)).work;
    let pointer = cursor();
    let others = &mut group[1..];
    let last = LAST.with(Cell::get);
    others.sort_by_key(|a| {
        let repeat =
            auto && last.is_some_and(|(p, _)| p.contains(&a.kind) && p.contains(&anchor.kind));
        let familiarity = if auto && n % 3 != 0 {
            journal::score(anchor.kind, a.kind) as i32 * side / 12
        } else {
            0
        };
        (
            repeat,
            route::distance(a.at, anchor.at) as i32 - familiarity,
        )
    });
    let gap = side - side / 5;
    for &visitor in &group[1..] {
        if monitor(center(visitor.at, side)).work != work {
            continue;
        }
        if auto
            && [anchor, visitor].iter().any(|a| {
                let pose = if a.h == s.owner {
                    s.pose
                } else {
                    let Some(f) = get(a.kind) else { return true };
                    f.pose
                };
                matches!(
                    pose,
                    Pose::Nap(..) | Pose::Eat(..) | Pose::Rub(..) | Pose::Act(..)
                ) || fullscreen(a.h)
                    || route::distance(center(a.at, side), pointer) < side as f64 * 0.62
            })
        {
            continue;
        }
        let preferred = request.unwrap_or_else(|| invitation(anchor.kind, visitor.kind, n));
        let dir = if visitor.at.x >= anchor.at.x { 1 } else { -1 };
        let mut blocks = Vec::new();
        for a in group.iter().filter(|a| a.h != visitor.h && a.h != anchor.h) {
            let pad = side / 6;
            blocks.push(Rect {
                left: a.at.x + pad,
                top: a.at.y + pad,
                right: a.at.x + side - pad,
                bottom: a.at.y + side - pad,
            });
        }
        let fallback = (auto && preferred == Chase).then_some(Play);
        for activity in std::iter::once(preferred).chain(fallback) {
            for sign in [dir, -dir] {
                let dest = shifted(anchor.at, gap * sign);
                let Some((path, lane, version)) = route::meeting(
                    visitor.at,
                    dest,
                    anchor.at,
                    work,
                    side,
                    &blocks,
                    activity == Chase,
                ) else {
                    continue;
                };
                return Some(Duo {
                    actors: [visitor, anchor],
                    path,
                    side,
                    work,
                    activity,
                    lane,
                    version,
                    beat: 0,
                    automatic: auto,
                });
            }
        }
    }
    None
}
pub(in crate::platform) unsafe fn start(request: Option<Activity>) -> bool {
    let s = state();
    if !available(s) || s.panel_open || !any() || playing() {
        return false;
    }
    if request.is_none() && s.settings.reduced() {
        return false;
    }
    if request.is_none() && s.rest_until.is_some_and(|t| t > std::time::Instant::now()) {
        return false;
    }
    let n = ROUND.with(Cell::get);
    let Some(d) = plan(request, n) else {
        // A blocked initiator should not keep other pairs from playing.
        if request.is_none() {
            ROUND.with(|v| v.set(n.wrapping_add(1)))
        }
        return false;
    };
    if d.automatic {
        let [visitor, host] = d.actors;
        let seed = journal::seed(visitor.kind, s.profile.unwrap().seed);
        let familiar = journal::score(host.kind, visitor.kind);
        let shy = behavior::temper(visitor.kind, seed) == behavior::Temper::Timid;
        let tired = behavior::care(visitor.kind).energy < 18;
        let hesitant = shy || tired;
        let affection = journal::genes(visitor.kind, seed).weight(crate::genome::Axis::Affection);
        let roll = behavior::drive::sample(seed, visitor.kind, n as u32) % 100;
        if hesitant && n % 2 == 1 && roll > 55 + affection + familiar as u32 {
            paint(host, host.at, Pose::Act(Trick::Stretch, 0, false), 0);
            paint(
                visitor,
                visitor.at,
                if tired {
                    Pose::Nap(0)
                } else {
                    Pose::Act(Trick::Shy, 0, host.at.x > visitor.at.x)
                },
                0,
            );
            for a in d.actors {
                SetTimer(a.h, ANIMATE, 145, 0);
            }
            journal::remember(visitor.kind, "Wanted a little space");
            ROUND.with(|v| v.set(n.wrapping_add(1)));
            schedule(6100);
            return true;
        }
        cues::emit(host.kind, Event::Meet);
        paint(host, host.at, Pose::Bounce(0), 0);
    }
    for a in d.actors {
        KillTimer(a.h, ANIMATE);
    }
    ROUND.with(|v| v.set(n.wrapping_add(1)));
    let delay = if d.automatic { 450 } else { 74 };
    DUO.with(|v| v.replace(Some(d)));
    schedule(delay);
    true
}
pub(in crate::platform) unsafe fn tick() {
    let Some(mut d) = DUO.with(|v| v.take()) else {
        if !start(None) {
            schedule(2300)
        }
        return;
    };
    let s = state();
    let [visitor, host] = d.actors;
    if !available(s)
        || s.panel_open
        || d.version != desktop::version()
        || d.side != s.side
        || (d.automatic
            && (fullscreen(host.h)
                || d.actors.iter().any(|a| {
                    route::distance(center(pos(a.h), d.side), cursor()) < d.side as f64 * 0.53
                })))
    {
        finish(d, false);
        return;
    }
    let delay = if let Some(&target) = d.path.last() {
        let old = pos(visitor.h);
        let next = behavior::toward(old, target, (d.side / 6).max(6));
        if !route::clear(old, next, d.work, d.side) {
            finish(d, false);
            return;
        }
        if target == next {
            d.path.pop();
        }
        paint(visitor, next, Pose::Trot(d.beat, next.x > old.x), d.beat);
        if d.beat % 4 == 0 {
            paint(host, host.at, Pose::Wag(d.beat / 4), d.beat)
        }
        d.beat = d.beat.wrapping_add(1);
        if d.path.is_empty() {
            d.actors[0].at = next;
            d.beat = 0
        }
        68
    } else {
        let (duration, delay) = d.duration();
        if d.beat >= duration {
            finish(d, true);
            return;
        }
        for (a, (p, pose)) in d.actors.into_iter().zip(d.poses()) {
            paint(a, p, pose, d.beat);
        }
        d.beat += 1;
        delay
    };
    DUO.with(|v| v.replace(Some(d)));
    schedule(delay);
}

#[test]
fn chase_keeps_space_and_swaps_leaders() {
    for lane in [-300, 300] {
        let mut stretched = false;
        for t in 0..=35 {
            let lead = displacement(lane, t, true);
            let follow = displacement(lane, t, false);
            assert!((lead - follow) * lane >= 0);
            if lead != follow {
                stretched = true
            }
            if t == 35 {
                assert_eq!((lead, follow), (0, 0))
            }
        }
        assert!(stretched);
    }
}
#[test]
fn quiet_modes_block_social_motion() {
    let mut s = State {
        ready: true,
        profile: Some(Profile::new(Species::Dog, Care::default())),
        ..State::default()
    };
    assert!(available(s));
    for k in 0..6 {
        let mut b = s;
        match k {
            0 => b.stay = true,
            1 => b.hidden = true,
            2 => b.paused = true,
            3 => b.modal = true,
            4 => b.page = Page::Alarm,
            _ => b.grab = Some(Grab::default()),
        }
        assert!(!available(b))
    }
    s.clock.paused = 5;
    assert!(!available(s));
}

#[cfg(test)]
pub(in crate::platform) unsafe fn exercise() {
    let owner = state().owner;
    let other = get(Species::Dragon).unwrap().h;
    panel::close();
    let s = state();
    assert!(available(s));
    let side = s.side;
    let area = monitor(pos(owner)).work;
    let at = (area.top..area.bottom)
        .step_by(24)
        .find_map(|y| {
            (area.left..area.right)
                .step_by(24)
                .map(|x| Point { x, y })
                .find(|&p| route::clear(p, shifted(p, side * 2), area, side))
        })
        .expect("room for two pets");
    SetWindowPos(owner, 0, at.x, at.y, 0, 0, MOVE_ONLY);
    SetWindowPos(other, 0, at.x + side * 2, at.y, 0, 0, MOVE_ONLY);
    for (i, trick) in Trick::SOLO.into_iter().enumerate() {
        command(owner, 80 + i as u32);
        for frame in 0..16 {
            assert_eq!(state().pose, Pose::Act(trick, frame, false));
            window(owner, WM_TIMER, ANIMATE, 0);
        }
        assert_eq!(state().pose, Pose::Idle);
    }
    for (i, trick) in [Trick::HighFive, Trick::HighFive, Trick::Nuzzle, Trick::Doze]
        .into_iter()
        .enumerate()
    {
        command(owner, 70 + i as u32);
        assert!(paired(owner) && paired(other), "pair {i}");
        let mut matched = false;
        let mut chased = false;
        for _ in 0..120 {
            window(owner, WM_TIMER, SOCIAL, 0);
            if !playing() {
                break;
            }
            let a = pos(owner);
            let b = pos(other);
            assert!(b.x - a.x >= side - side / 5);
            assert!(route::clear(a, a, area, side) && route::clear(b, b, area, side));
            chased |= a != at;
            if let (Pose::Act(a, _, true), Pose::Act(b, _, false)) =
                (state().pose, get(Species::Dragon).unwrap().pose)
            {
                matched |= a == trick && b == trick;
            }
        }
        assert!(matched && !playing(), "finished activity {i}");
        assert_eq!(chased, i == 0);
        assert_eq!(state().pose, Pose::Idle);
    }
    // The timer alone must bring the pair together, even without a menu.
    edit(|s| s.rest_until = None);
    ROUND.with(|v| v.set(0));
    let before = journal::score(s.kind, Species::Dragon);
    LAST.with(|v| v.set(None));
    window(owner, WM_TIMER, SOCIAL, 0);
    assert!(paired(owner) && paired(other));
    for _ in 0..120 {
        window(owner, WM_TIMER, SOCIAL, 0);
        if !playing() {
            break;
        }
    }
    assert!(!playing());
    assert!(LAST.with(Cell::get).is_some());
    assert_eq!(
        journal::score(s.kind, Species::Dragon),
        (before + 1).min(100)
    );
    // Companions can interrupt a nap too, without losing the selected pet.
    command(owner, 73);
    tick();
    tick();
    assert!(paired(other));
    super::proc(other, DOWN, 0, 0);
    assert!(!playing() && get(Species::Dragon).unwrap().hold.is_some());
    super::proc(other, 0x1f, 0, 0);
    assert!(get(Species::Dragon).unwrap().hold.is_none());
    assert_eq!(state().profile, s.profile);
    assert_eq!(state().care, s.care);
    command(owner, 72);
    tick();
    assert!(playing());
    command(owner, 2);
    assert!(!playing() && state().paused);
    assert!(!start(None));
    command(owner, 2);
    command(owner, 71);
    assert!(playing());
    let pt = center(pos(owner), side);
    grab(owner, pt);
    assert!(!playing());
    drag_to(owner, shifted(pt, -20));
    drop_pet(owner);
    assert_eq!(get(Species::Dragon).unwrap().pose, Pose::Idle);
}

#[test]
fn both_pets_influence_invitations() {
    let c = Care::default();
    let pair = [Species::Rabbit, Species::Cat];
    for n in 0..200 {
        for i in 0..2 {
            let mut care = [c, c];
            care[i].energy = 10;
            assert_eq!(activity(pair, care, [12, 12], None, n), Sleep);
            care[i] = Care { full: 5, ..c };
            assert_eq!(activity(pair, care, [12, 12], None, n), Cuddle);
        }
        for last in [Play, Copycat, Chase, Sleep, Cuddle] {
            assert_ne!(activity(pair, [c, c], [12, 13], Some(last), n), last);
        }
    }
}
