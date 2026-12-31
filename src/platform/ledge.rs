//! Short ballistic trips. Validate the same discrete swept segments that
//! will be drawn, including the full sprite, before starting the jump.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Jump {
    start: Point,
    end: Point,
    frames: u8,
    lift: i32,
    version: u64,
    edge: bool,
    window: Option<(Handle, Rect)>,
    kind: Species,
}
impl Jump {
    fn point(self, i: u8) -> Point {
        let n = self.frames as i32;
        let i = i.min(self.frames) as i32;
        Point {
            x: self.start.x + (self.end.x - self.start.x) * i / n,
            y: self.start.y + (self.end.y - self.start.y) * i / n
                - (4 * self.lift * i * (n - i)) / (n * n),
        }
    }
    fn safe(self, clear: impl Fn(Point, Point) -> bool) -> bool {
        (0..self.frames).all(|i| clear(self.point(i), self.point(i + 1)))
    }
    pub(super) fn right(self) -> bool {
        self.end.x >= self.start.x
    }
    pub(super) fn advance(
        self,
        at: Point,
        area: Rect,
        side: i32,
        pointer: Point,
        i: u8,
        h: Handle,
    ) -> (Point, Pose) {
        if self.version != desktop::version()
            || self.point(i) != at
            || !state().settings.ledges()
            || (self.window.is_some() && self.window != foreground_bounds())
        {
            return (route::safe(at, area, side), Pose::Idle);
        }
        let next = self.point(i + 1);
        if route::distance(center(next, side), pointer) < side as f64 * 0.7
            || !route::clear(at, next, area, side)
            || !unsafe { friends::separated(next, side, h) }
        {
            return (at, Pose::Idle);
        }
        if i + 1 >= self.frames {
            let event = if self.edge { Event::Edge } else { Event::Perch };
            return (
                next,
                cues::emit(self.kind, event).unwrap_or(Pose::Act(Trick::Peek, 0, self.right())),
            );
        }
        (next, Pose::Trot(i + 1, self.right()))
    }
}
fn plan(
    start: Point,
    k: Species,
    side: i32,
    area: Rect,
    icons: &[Rect],
    roll: u32,
) -> Option<Jump> {
    let mut landings: Vec<Point> = icons
        .iter()
        .filter(|r| r.right > r.left && r.bottom > r.top)
        .map(|r| Point {
            x: r.left + (r.right - r.left - side) / 2,
            y: r.top - side - 10,
        })
        .filter(|&p| clamp(p, area, side) == p && route::distance(start, p) <= side as f64 * 5.)
        .collect();
    landings.sort_by_key(|&p| route::distance(start, p) as i32);
    let edge = landings.is_empty();
    if edge {
        let right = area.right - side;
        let floor = area.bottom - side;
        let y = start.y.min(floor - side / 2).max(area.top);
        landings.extend([
            Point { x: area.left, y },
            Point { x: right, y },
            Point {
                x: (start.x + side).min(right),
                y: floor,
            },
            Point {
                x: (start.x - side).max(area.left),
                y: floor,
            },
        ]);
        landings.rotate_left(roll as usize % 4);
    }
    for end in landings.into_iter().take(8) {
        let d = route::distance(start, end);
        if d < side as f64 * 0.6 || d > side as f64 * 5.0 {
            continue;
        }
        for lift in [side, side / 2, side / 4] {
            let jump = Jump {
                start,
                end,
                lift,
                edge,
                window: None,
                kind: k,
                version: desktop::version(),
                frames: (d * 5. / side as f64).clamp(10., 26.) as u8,
            };
            if jump.safe(|a, b| route::clear(a, b, area, side)) {
                return Some(jump);
            }
        }
    }
    None
}
// Query only geometry, and only when icon landings are unavailable.
// A changed foreground window invalidates a jump just like an icon map change.
fn foreground_bounds() -> Option<(Handle, Rect)> {
    unsafe {
        let h = GetForegroundWindow();
        if h == 0
            || h == GetShellWindow()
            || h == GetDesktopWindow()
            || h == state().owner
            || h == state().panel
        {
            return None;
        }
        let mut r = Rect::default();
        (GetWindowRect(h, &mut r) != 0).then_some((h, r))
    }
}

fn window_jump(
    start: Point,
    k: Species,
    side: i32,
    area: Rect,
    window: (Handle, Rect),
) -> Option<Jump> {
    let r = window.1;
    if r.right - r.left < side || r.bottom <= r.top || r.top - side - 10 < area.top {
        return None;
    }
    let mut jump = plan(start, k, side, area, &[r], 0)?;
    if jump.edge {
        return None;
    }
    jump.window = Some(window);
    Some(jump)
}

pub(super) fn trip(
    start: Point,
    k: Species,
    side: i32,
    area: Rect,
    roll: u32,
) -> Option<behavior::Visit> {
    let icons = desktop::real_icons();
    let ordinary = plan(start, k, side, area, &icons, roll);
    let jump = match ordinary {
        Some(j) if !j.edge => j,
        _ => foreground_bounds()
            .and_then(|w| window_jump(start, k, side, area, w))
            .or(ordinary)?,
    };
    cues::emit(k, Event::Jump);
    Some(behavior::Visit::Jump(jump))
}
#[test]
fn jump_clears_label_and_stays_in_the_work_area() {
    let work = Rect {
        left: 0,
        top: 0,
        right: 1200,
        bottom: 760,
    };
    let icon = Rect {
        left: 800,
        top: 420,
        right: 890,
        bottom: 525,
    };
    let start = Point { x: 550, y: 340 };
    let window = Rect {
        left: 600,
        right: 1000,
        top: 310,
        bottom: 680,
    };
    let perch = window_jump(start, Species::Rabbit, 96, work, (1, window)).unwrap();
    assert_eq!(perch.end.y + 96, 300);
    assert!(window_jump(
        start,
        Species::Rabbit,
        96,
        work,
        (1, Rect { top: 5, ..window })
    )
    .is_none());
    let j = plan(start, Species::Rabbit, 96, work, &[icon], 1).unwrap();
    assert_eq!(j.point(0), start);
    assert_eq!(j.point(j.frames).y + 96, 410);
    assert!(j.safe(|a, b| [a, b]
        .iter()
        .all(|&p| clamp(p, work, 96) == p && (p.x + 96 < icon.left || p.y + 96 < icon.top))));
    assert!(!j.safe(|_, b| b.x < 685));
    assert!(
        plan(Point { x: 910, y: 550 }, Species::Rabbit, 96, work, &[], 1)
            .unwrap()
            .edge
    );
}
