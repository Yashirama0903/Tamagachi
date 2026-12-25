//! Plan with the pet's entire footprint. A path is a stack of visible
//! waypoints, shared by roaming and both legs of a fetch.
use super::*;
use std::cell::RefCell;
use std::collections::VecDeque;
#[derive(Default)]
struct Route {
    points: Vec<Point>,
    version: u64,
    side: i32,
    goal: Point,
}
thread_local! {static PATH:RefCell<Route>=RefCell::new(Route::default());}
pub(super) fn distance(a: Point, b: Point) -> f64 {
    ((b.x - a.x) as f64).hypot((b.y - a.y) as f64)
}
struct Map {
    area: Rect,
    side: i32,
    blocks: Vec<Rect>,
}
impl Map {
    fn new(area: Rect, side: i32, icons: &[Rect]) -> Self {
        // Convert to forbidden positions of the sprite's top-left corner.
        let pad = 6;
        let blocks = icons
            .iter()
            .filter(|r| {
                r.left < area.right
                    && r.right > area.left
                    && r.top < area.bottom
                    && r.bottom > area.top
            })
            .map(|r| Rect {
                left: r.left - side - pad,
                right: r.right + pad,
                top: r.top - side - pad,
                bottom: r.bottom + pad,
            })
            .collect();
        Self { area, side, blocks }
    }
    fn visible(&self, a: Point, b: Point) -> bool {
        !self.blocks.iter().any(|r| {
            let (mut low, mut high) = (0f64, 1f64);
            for (start, end, min, max) in [(a.x, b.x, r.left, r.right), (a.y, b.y, r.top, r.bottom)]
            {
                if start == end {
                    if start < min || start > max {
                        return false;
                    }
                } else {
                    let dir = (end - start) as f64;
                    let u = (min - start) as f64 / dir;
                    let v = (max - start) as f64 / dir;
                    low = low.max(u.min(v));
                    high = high.min(u.max(v));
                    if low > high {
                        return false;
                    }
                }
            }
            true
        })
    }
    fn path(&self, at: Point, want: Point) -> (Point, Vec<Point>) {
        let area = self.area;
        let start = clamp(at, area, self.side);
        let goal = clamp(want, area, self.side);
        if self.visible(start, goal) {
            return (start, vec![goal]);
        }
        let width = (area.right - area.left - self.side).max(0);
        let height = (area.bottom - area.top - self.side).max(0);
        let step = (width.max(height) / 430).max(12);
        let (cols, rows) = (width / step + 1, height / step + 1);
        let count = (cols * rows) as usize;
        let mut prev = vec![usize::MAX; count];
        let index = |x: i32, y: i32| (y * cols + x) as usize;
        let point = |i: usize| Point {
            x: area.left + (i as i32 % cols) * step,
            y: area.top + (i as i32 / cols) * step,
        };
        let blocked = usize::MAX - 1;
        for r in &self.blocks {
            let x0 = ((r.left - area.left + step - 1) / step).max(0);
            let x1 = (r.right - area.left).div_euclid(step).min(cols - 1);
            let y0 = ((r.top - area.top + step - 1) / step).max(0);
            let y1 = (r.bottom - area.top).div_euclid(step).min(rows - 1);
            if x0 <= x1 {
                for y in y0..=y1 {
                    prev[index(x0, y)..=index(x1, y)].fill(blocked);
                }
            }
        }
        let sq = |a: Point, b: Point| i64::from(a.x - b.x).pow(2) + i64::from(a.y - b.y).pow(2);
        let Some(source) = (0..count)
            .filter(|i| prev[*i] != blocked)
            .min_by_key(|i| sq(start, point(*i)))
        else {
            return (start, vec![]);
        };
        let home = if self.visible(start, point(source)) {
            start
        } else {
            point(source)
        };
        let mut queue = VecDeque::from([source]);
        prev[source] = source;
        let mut best = source;
        let mut score = sq(point(source), goal);
        while let Some(i) = queue.pop_front() {
            let d = sq(point(i), goal);
            if d < score {
                score = d;
                best = i;
            }
            let (x, y) = (i as i32 % cols, i as i32 / cols);
            for (u, v) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                if u >= 0 && u < cols && v >= 0 && v < rows {
                    let j = index(u, v);
                    if prev[j] == usize::MAX {
                        prev[j] = i;
                        queue.push_back(j);
                    }
                }
            }
        }
        let mut raw = vec![];
        if self.visible(point(best), goal) {
            raw.push(goal)
        }
        loop {
            raw.push(point(best));
            if best == source {
                break;
            }
            best = prev[best];
        }
        let mut path = Vec::new();
        let mut p = home;
        while let Some(mut next) = raw.pop() {
            while let Some(&v) = raw.last() {
                if !self.visible(p, v) {
                    break;
                }
                next = v;
                raw.pop();
            }
            if p != next {
                path.push(next);
                p = next
            }
        }
        path.reverse();
        (home, path)
    }
}
// Sweep the entire ball, including between frames. Find the last free
// pixel before the first collision even if both endpoints are open.
fn swept(map: &Map, a: Point, b: Point) -> Point {
    if map.visible(a, b) {
        return b;
    }
    let mut last = a;
    let mut high = 1.;
    let mut low = 0.;
    for _ in 0..16 {
        let t = (high + low) / 2.;
        let p = Point {
            x: a.x + ((b.x - a.x) as f64 * t).round() as i32,
            y: a.y + ((b.y - a.y) as f64 * t).round() as i32,
        };
        if map.visible(a, p) {
            last = p;
            low = t;
        } else {
            high = t;
        }
    }
    last
}
pub(super) fn drag_ball(a: Point, b: Point, area: Rect, side: i32) -> Point {
    // Held balls follow the pointer again immediately after it clears a
    // blocked region. Swept collision still applies throughout free flight.
    let (_, icons) = desktop::snapshot(area);
    let map = Map::new(area, side, &icons);
    let b = clamp(b, area, side);
    if map.visible(b, b) {
        return b;
    }
    let a = if map.visible(a, a) {
        a
    } else {
        map.path(a, a).0
    };
    let p = swept(&map, a, b);
    // Continue along a free edge so the ball doesn't stick to a folder.
    let x = swept(&map, p, Point { x: b.x, y: p.y });
    let y = swept(&map, p, Point { x: p.x, y: b.y });
    if distance(x, b) < distance(y, b) {
        x
    } else {
        y
    }
}
pub(super) fn flight(a: Point, b: Point, area: Rect, side: i32) -> Point {
    let (_, icons) = desktop::snapshot(area);
    let map = Map::new(area, side, &icons);
    let from = if map.visible(a, a) {
        a
    } else {
        map.path(a, a).0
    };
    swept(&map, from, clamp(b, area, side))
}
#[test]
fn hard_throw_cannot_jump_a_desktop_shortcut() {
    let area = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1000,
    };
    let map = Map::new(
        area,
        45,
        &[Rect {
            left: 600,
            top: 200,
            right: 696,
            bottom: 315,
        }],
    );
    for (a, b) in [
        (Point { x: 20, y: 220 }, Point { x: 1710, y: 220 }),
        (Point { x: 1500, y: 200 }, Point { x: 21, y: 320 }),
        (Point { x: 610, y: 920 }, Point { x: 610, y: 10 }),
    ] {
        let end = swept(&map, a, b);
        assert_ne!(end, b);
        assert!(map.visible(a, end));
        assert!(distance(a, end) > 400.);
    }
}
pub(super) fn safe(at: Point, area: Rect, side: i32) -> Point {
    let (_, icons) = desktop::snapshot(area);
    Map::new(area, side, &icons).path(at, at).0
}
pub(super) fn plan(at: Point, goal: Point, area: Rect, side: i32) -> (Point, Point) {
    let (version, icons) = desktop::snapshot(area);
    let (start, points) = Map::new(area, side, &icons).path(at, goal);
    let end = points.first().copied().unwrap_or(start);
    PATH.with(|p| {
        *p.borrow_mut() = Route {
            points,
            version,
            side,
            goal,
        }
    });
    (start, end)
}
pub(super) fn next(at: Point, stride: f64, side: i32) -> (Point, bool) {
    PATH.with(|slot| {
        let mut r = slot.borrow_mut();
        if r.side != side {
            return (at, true);
        }
        let Some(&goal) = r.points.last() else {
            return (at, true);
        };
        let d = distance(at, goal);
        if d <= stride.max(1.) {
            r.points.pop();
            return (goal, r.points.is_empty());
        }
        let move_axis = |a: i32, b: i32| a + ((b - a) as f64 * stride.max(1.) / d).round() as i32;
        (
            Point {
                x: move_axis(at.x, goal.x),
                y: move_axis(at.y, goal.y),
            },
            false,
        )
    })
}
pub(super) fn changed() -> bool {
    PATH.with(|p| p.borrow().version != desktop::version())
}
pub(super) fn goal() -> Point {
    PATH.with(|p| p.borrow().goal)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_detours_with_room_for_the_whole_pet() {
        let r = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1000,
        };
        let icons = [
            Rect {
                left: 660,
                top: 200,
                right: 875,
                bottom: 670,
            },
            Rect {
                left: 1100,
                top: 410,
                right: 1340,
                bottom: 995,
            },
        ];
        for side in [80, 120, 180] {
            let map = Map::new(r, side, &icons);
            let start = Point { x: 360, y: 480 };
            let end = Point { x: 1650, y: 540 };
            let (mut p, mut v) = map.path(start, end);
            assert_eq!(p, start);
            assert!(v.len() > 1);
            while let Some(w) = v.pop() {
                assert!(map.visible(p, w));
                p = w;
            }
            assert_eq!(p, end);
            let inside = Point { x: 675, y: 335 };
            let (fixed, _) = map.path(inside, inside);
            assert_ne!(fixed, inside);
            assert!(map.visible(fixed, fixed));
            let (_, v) = map.path(start, inside);
            let nearest = *v.first().unwrap();
            assert!(map.visible(nearest, nearest));
        }
    }
    #[test]
    fn inaccessible_goal_stays_on_reachable_side() {
        let area = Rect {
            left: -1920,
            top: -100,
            right: 0,
            bottom: 960,
        };
        let map = Map::new(
            area,
            120,
            &[Rect {
                left: -900,
                right: -820,
                ..area
            }],
        );
        let (_, path) = map.path(Point { x: -1300, y: 190 }, Point { x: -450, y: 190 });
        assert!(path.first().unwrap().x + 120 < -900);
    }
    #[test]
    fn four_icon_columns_allow_a_walk_into_the_open_lower_gap() {
        let area = Rect {
            left: 11,
            top: 11,
            right: 1909,
            bottom: 1004,
        };
        let mut icons = vec![];
        for x in 0..4 {
            for y in 0..if x == 3 { 5 } else { 9 } {
                icons.push(Rect {
                    left: x * 95 + 1,
                    top: y * 117 + 4,
                    right: x * 95 + 93,
                    bottom: y * 117 + 109,
                });
            }
        }
        for side in [80, 120, 180] {
            let map = Map::new(area, side, &icons);
            let from = Point { x: 123, y: 210 };
            let to = Point { x: 300, y: 740 };
            let (mut p, mut path) = map.path(from, to);
            assert!(p.x > 380);
            while let Some(q) = path.pop() {
                assert!(map.visible(p, q));
                p = q;
            }
            assert_eq!(p, to);
        }
    }
}
