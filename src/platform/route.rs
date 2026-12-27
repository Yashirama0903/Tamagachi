//! Plan with the pet's entire footprint. A path is a stack of visible
//! waypoints, shared by roaming and both legs of a fetch.
use super::*;
use std::cell::RefCell;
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
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct SearchScratch {
    prev: Vec<u32>,
    g_score: Vec<u32>,
    seen_gen: Vec<u32>,
    closed_gen: Vec<u32>,
    blocked_gen: Vec<u32>,
    gen: u32,
    open: BinaryHeap<Reverse<(u32, u32)>>,
}

impl Default for SearchScratch {
    fn default() -> Self {
        Self {
            prev: Vec::new(),
            g_score: Vec::new(),
            seen_gen: Vec::new(),
            closed_gen: Vec::new(),
            blocked_gen: Vec::new(),
            gen: 0,
            open: BinaryHeap::new(),
        }
    }
}

impl SearchScratch {
    fn prepare(&mut self, count: usize) -> u32 {
        self.gen = self.gen.wrapping_add(1);
        if self.gen == 0 {
            self.seen_gen.fill(0);
            self.closed_gen.fill(0);
            self.blocked_gen.fill(0);
            self.gen = 1;
        }
        if self.prev.len() < count {
            self.prev.resize(count, 0);
            self.g_score.resize(count, 0);
            self.seen_gen.resize(count, 0);
            self.closed_gen.resize(count, 0);
            self.blocked_gen.resize(count, 0);
        }
        self.open.clear();
        self.gen
    }
}

struct MapCache {
    version: u64,
    area: Rect,
    side: i32,
    map: Map,
}

thread_local! {
    static SCRATCH: RefCell<SearchScratch> = RefCell::new(SearchScratch::default());
    static MAP_CACHE: RefCell<Option<MapCache>> = const { RefCell::new(None) };
}

fn with_map<R>(area: Rect, side: i32, f: impl FnOnce(u64, &Map) -> R) -> R {
    let ver = desktop::version();
    MAP_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let hit = slot
            .as_ref()
            .is_some_and(|c| c.version == ver && c.area == area && c.side == side);
        if !hit {
            let (v, icons) = desktop::snapshot(area);
            let map = Map::new(area, side, &icons);
            *slot = Some(MapCache {
                version: v,
                area,
                side,
                map,
            });
        }
        let c = slot.as_ref().unwrap();
        f(c.version, &c.map)
    })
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
    #[inline]
    fn visible(&self, a: Point, b: Point) -> bool {
        if a == b {
            return !self
                .blocks
                .iter()
                .any(|r| a.x >= r.left && a.x <= r.right && a.y >= r.top && a.y <= r.bottom);
        }
        let dx = (b.x - a.x) as f64;
        let dy = (b.y - a.y) as f64;
        let inv_dx = if dx != 0.0 { 1.0 / dx } else { 0.0 };
        let inv_dy = if dy != 0.0 { 1.0 / dy } else { 0.0 };
        !self.blocks.iter().any(|r| {
            let (mut low, mut high) = (0f64, 1f64);
            if a.x == b.x {
                if a.x < r.left || a.x > r.right {
                    return false;
                }
            } else {
                let u = (r.left - a.x) as f64 * inv_dx;
                let v = (r.right - a.x) as f64 * inv_dx;
                low = low.max(u.min(v));
                high = high.min(u.max(v));
                if low > high {
                    return false;
                }
            }
            if a.y == b.y {
                if a.y < r.top || a.y > r.bottom {
                    return false;
                }
            } else {
                let u = (r.top - a.y) as f64 * inv_dy;
                let v = (r.bottom - a.y) as f64 * inv_dy;
                low = low.max(u.min(v));
                high = high.min(u.max(v));
                if low > high {
                    return false;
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
        let index = |x: i32, y: i32| (y * cols + x) as usize;
        let point = |i: usize| Point {
            x: area.left + (i as i32 % cols) * step,
            y: area.top + (i as i32 / cols) * step,
        };
        let sq = |a: Point, b: Point| i64::from(a.x - b.x).pow(2) + i64::from(a.y - b.y).pow(2);

        SCRATCH.with(|cell| {
            let mut sc = cell.borrow_mut();
            let gen = sc.prepare(count);
            for r in &self.blocks {
                let x0 = ((r.left - area.left + step - 1) / step).max(0);
                let x1 = (r.right - area.left).div_euclid(step).min(cols - 1);
                let y0 = ((r.top - area.top + step - 1) / step).max(0);
                let y1 = (r.bottom - area.top).div_euclid(step).min(rows - 1);
                if x0 <= x1 {
                    for y in y0..=y1 {
                        sc.blocked_gen[index(x0, y)..=index(x1, y)].fill(gen);
                    }
                }
            }

            // O(1) fast path for nearest unblocked grid cell to `start`, with expanding ring fallback.
            let sx0 = ((start.x - area.left + step / 2) / step).clamp(0, cols - 1);
            let sy0 = ((start.y - area.top + step / 2) / step).clamp(0, rows - 1);
            let source = if sc.blocked_gen[index(sx0, sy0)] != gen {
                Some(index(sx0, sy0))
            } else {
                let mut found: Option<(usize, i64)> = None;
                let max_r = cols.max(rows);
                for rad in 1..=max_r {
                    let y_lo = (sy0 - rad).max(0);
                    let y_hi = (sy0 + rad).min(rows - 1);
                    let x_lo = (sx0 - rad).max(0);
                    let x_hi = (sx0 + rad).min(cols - 1);
                    for x in x_lo..=x_hi {
                        for y in [y_lo, y_hi] {
                            let idx = index(x, y);
                            if sc.blocked_gen[idx] != gen {
                                let d = sq(start, point(idx));
                                if found.is_none_or(|(_, best_d)| d < best_d) {
                                    found = Some((idx, d));
                                }
                            }
                        }
                    }
                    for y in (y_lo + 1)..y_hi {
                        for x in [x_lo, x_hi] {
                            let idx = index(x, y);
                            if sc.blocked_gen[idx] != gen {
                                let d = sq(start, point(idx));
                                if found.is_none_or(|(_, best_d)| d < best_d) {
                                    found = Some((idx, d));
                                }
                            }
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
                found.map(|(i, _)| i)
            };

            let Some(source) = source else {
                return (start, vec![]);
            };
            let home = if self.visible(start, point(source)) {
                start
            } else {
                point(source)
            };
            // Early exit for safe() / point-only queries: no search needed!
            if start == goal {
                return (home, vec![]);
            }

            let gx = ((goal.x - area.left + step / 2) / step).clamp(0, cols - 1);
            let gy = ((goal.y - area.top + step / 2) / step).clamp(0, rows - 1);
            let goal_idx = index(gx, gy);
            let goal_free = sc.blocked_gen[goal_idx] != gen;
            let h = |x: i32, y: i32| ((x - gx).abs() + (y - gy).abs()) as u32;

            sc.seen_gen[source] = gen;
            sc.g_score[source] = 0;
            sc.prev[source] = source as u32;
            sc.open.push(Reverse((
                h(source as i32 % cols, source as i32 / cols),
                source as u32,
            )));

            let mut best = source;
            let mut best_sq = sq(point(source), goal);

            while let Some(Reverse((_, iu))) = sc.open.pop() {
                let i = iu as usize;
                if sc.closed_gen[i] == gen {
                    continue;
                }
                sc.closed_gen[i] = gen;
                let d = sq(point(i), goal);
                if d < best_sq {
                    best_sq = d;
                    best = i;
                }
                if goal_free && i == goal_idx {
                    best = i;
                    break;
                }
                let ng = sc.g_score[i] + 1;
                let (x, y) = (i as i32 % cols, i as i32 / cols);
                for (u, v) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if u >= 0 && u < cols && v >= 0 && v < rows {
                        let j = index(u, v);
                        if sc.blocked_gen[j] == gen || sc.closed_gen[j] == gen {
                            continue;
                        }
                        if sc.seen_gen[j] != gen || ng < sc.g_score[j] {
                            sc.seen_gen[j] = gen;
                            sc.g_score[j] = ng;
                            sc.prev[j] = iu;
                            sc.open.push(Reverse((ng + h(u, v), j as u32)));
                        }
                    }
                }
            }

            let mut raw = vec![];
            if self.visible(point(best), goal) {
                raw.push(goal);
            }
            let mut cur = best;
            loop {
                raw.push(point(cur));
                if cur == source {
                    break;
                }
                cur = sc.prev[cur] as usize;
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
                    p = next;
                }
            }
            path.reverse();
            (home, path)
        })
    }
}
// Sweep the entire ball, including between frames. Find the last free
// pixel before the first collision in a single analytical Liang-Barsky pass.
fn swept(map: &Map, a: Point, b: Point) -> Point {
    if a == b {
        return a;
    }
    let dx = (b.x - a.x) as f64;
    let dy = (b.y - a.y) as f64;
    let inv_dx = if dx != 0.0 { 1.0 / dx } else { 0.0 };
    let inv_dy = if dy != 0.0 { 1.0 / dy } else { 0.0 };
    let mut min_t = 2.0f64;
    for r in &map.blocks {
        let (mut low, mut high) = (0f64, 1f64);
        if a.x == b.x {
            if a.x < r.left || a.x > r.right {
                continue;
            }
        } else {
            let u = (r.left - a.x) as f64 * inv_dx;
            let v = (r.right - a.x) as f64 * inv_dx;
            low = low.max(u.min(v));
            high = high.min(u.max(v));
            if low > high {
                continue;
            }
        }
        if a.y == b.y {
            if a.y < r.top || a.y > r.bottom {
                continue;
            }
        } else {
            let u = (r.top - a.y) as f64 * inv_dy;
            let v = (r.bottom - a.y) as f64 * inv_dy;
            low = low.max(u.min(v));
            high = high.min(u.max(v));
            if low > high {
                continue;
            }
        }
        if low < min_t {
            min_t = low;
        }
    }
    if min_t > 1.0 {
        return b;
    }
    if min_t <= 0.0 {
        return a;
    }
    let len = dx.hypot(dy).max(1.0);
    let step_t = (1.0 / len).min(min_t);
    let mut t = (min_t - step_t * 0.5).max(0.0);
    let mut p = Point {
        x: a.x + (dx * t).round() as i32,
        y: a.y + (dy * t).round() as i32,
    };
    if map.visible(a, p) {
        return p;
    }
    for _ in 0..4 {
        t = (t - step_t).max(0.0);
        p = Point {
            x: a.x + (dx * t).round() as i32,
            y: a.y + (dy * t).round() as i32,
        };
        if map.visible(a, p) {
            return p;
        }
    }
    a
}
pub(super) fn drag_ball(a: Point, b: Point, area: Rect, side: i32) -> Point {
    // Held balls follow the pointer again immediately after it clears a
    // blocked region. Swept collision still applies throughout free flight.
    with_map(area, side, |_, map| {
        let b = clamp(b, area, side);
        if map.visible(b, b) {
            return b;
        }
        let a = if map.visible(a, a) {
            a
        } else {
            map.path(a, a).0
        };
        let p = swept(map, a, b);
        // Continue along a free edge so the ball doesn't stick to a folder.
        let x = swept(map, p, Point { x: b.x, y: p.y });
        let y = swept(map, p, Point { x: p.x, y: b.y });
        if distance(x, b) < distance(y, b) {
            x
        } else {
            y
        }
    })
}
pub(super) fn flight(a: Point, b: Point, area: Rect, side: i32) -> Point {
    with_map(area, side, |_, map| {
        let from = if map.visible(a, a) {
            a
        } else {
            map.path(a, a).0
        };
        swept(map, from, clamp(b, area, side))
    })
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
pub(super) fn clear(a: Point, b: Point, work: Rect, side: i32) -> bool {
    clamp(b, work, side) == b && with_map(work, side, |_, map| map.visible(a, b))
}
// Validate the entire chase lane before either window starts moving.
// The host is an obstacle on approach, then moves in sync with the visitor.
pub(super) fn meeting(
    at: Point,
    dest: Point,
    anchor: Point,
    work: Rect,
    side: i32,
    extra: &[Rect],
    chase: bool,
) -> Option<(Vec<Point>, i32, u64)> {
    let (version, mut obstacles) = desktop::snapshot(work);
    obstacles.extend_from_slice(extra);
    let map = Map::new(work, side, &obstacles);
    if [dest, anchor]
        .iter()
        .any(|&p| clamp(p, work, side) != p || !map.visible(p, p))
    {
        return None;
    }
    let lane = if chase { map.lane(dest, anchor)? } else { 0 };
    // The transparent margins may touch at the final, nose-to-nose pose.
    let pad = side - (dest.x - anchor.x).abs() + 7;
    obstacles.push(Rect {
        left: anchor.x + pad,
        right: anchor.x + side - pad,
        top: anchor.y + pad,
        bottom: anchor.y + side - pad,
    });
    let (home, path) = Map::new(work, side, &obstacles).path(at, dest);
    (home == at && path.first() == Some(&dest)).then_some((path, lane, version))
}
impl Map {
    fn lane(&self, a: Point, b: Point) -> Option<i32> {
        [3 * self.side, 2 * self.side, self.side, self.side / 2]
            .into_iter()
            .flat_map(|d| [d, -d])
            .find(|&dx| {
                [a, b].into_iter().all(|p| {
                    let end = Point { x: p.x + dx, ..p };
                    clamp(end, self.area, self.side) == end && self.visible(p, end)
                })
            })
    }
}
#[test]
fn chase_lane_respects_both_sprites_and_obstacles() {
    let area = Rect {
        left: 0,
        right: 800,
        top: 0,
        bottom: 300,
    };
    let a = Point { x: 230, y: 20 };
    let b = Point { x: 310, y: 20 };
    let right = Rect {
        left: 430,
        right: 470,
        top: 20,
        bottom: 50,
    };
    let left = Rect {
        left: 180,
        right: 210,
        ..right
    };
    assert_eq!(Map::new(area, 100, &[]).lane(a, b), Some(300));
    assert_eq!(Map::new(area, 100, &[right]).lane(a, b), Some(-200));
    assert_eq!(Map::new(area, 100, &[right, left]).lane(a, b), None);
}
pub(super) fn safe(at: Point, area: Rect, side: i32) -> Point {
    with_map(area, side, |_, map| {
        let p = clamp(at, area, side);
        if map.visible(p, p) {
            p
        } else {
            map.path(p, p).0
        }
    })
}
pub(super) fn plan(at: Point, goal: Point, area: Rect, side: i32) -> (Point, Point) {
    with_map(area, side, |version, map| {
        let (start, points) = map.path(at, goal);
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
    })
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
pub(super) fn bench_path(
    area: Rect,
    side: i32,
    icons: &[Rect],
    from: Point,
    to: Point,
) -> (Point, Point) {
    let (start, pts) = Map::new(area, side, icons).path(from, to);
    (start, pts.first().copied().unwrap_or(start))
}
#[cfg(test)]
pub(super) fn bench_swept(area: Rect, side: i32, icons: &[Rect], a: Point, b: Point) -> Point {
    let map = Map::new(area, side, icons);
    swept(&map, a, b)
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
