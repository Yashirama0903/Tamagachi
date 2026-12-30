//! Sample the same arc for collision prediction and animation.
use super::{Point, Rect};
pub(super) const FRAMES: u8 = 12;
pub(super) const FRAME_MS: u32 = 42;

pub(super) fn sample(a: Point, b: Point, side: i32, i: u8) -> Point {
    let t = f64::from(i) / f64::from(FRAMES);
    let lift = side as f64 * 0.65 + (a.y - b.y).abs() as f64 * 0.25;
    Point {
        x: a.x + ((b.x - a.x) as f64 * t).round() as i32,
        y: a.y + ((b.y - a.y) as f64 * t - 4. * lift * t * (1. - t)).round() as i32,
    }
}

pub(super) fn landing(
    at: Point,
    side: i32,
    icons: &[Rect],
    work: Rect,
    clear: impl Fn(Point, Point) -> bool,
) -> Option<Point> {
    let mut best = None;
    let mut limit = 9 * i64::from(side).pow(2);
    let mut consider = |p: Point| {
        let d = i64::from(p.x - at.x).pow(2) + i64::from(p.y - at.y).pow(2);
        if d < i64::from(side / 2).pow(2) || d > limit {
            return;
        }
        let mut prev = at;
        for i in 1..=FRAMES {
            let next = sample(at, p, side, i);
            if !clear(prev, next) {
                return;
            }
            prev = next;
        }
        best = Some(p);
        limit = d;
    };
    let on_screen = |r: &&Rect| {
        r.left < r.right
            && r.top < r.bottom
            && r.top < work.bottom
            && r.top >= work.top
            && r.left < work.right
            && r.right > work.left
    };
    let mut local = icons.iter().filter(on_screen).peekable();
    if local.peek().is_none() {
        // Stay inside the work area, above a bottom taskbar.
        for dx in [-side, side] {
            consider(Point {
                x: at.x + dx,
                y: work.bottom - side,
            });
        }
    }
    for r in local {
        consider(Point {
            x: r.left + (r.right - r.left - side) / 2,
            y: r.top - side - 10,
        });
    }
    best
}

// A requested jump still works in open space away from the taskbar.
pub(super) fn open_space(
    at: Point,
    side: i32,
    clear: impl Fn(Point, Point) -> bool,
) -> Option<Point> {
    for dx in [-side, side] {
        let end = Point {
            x: at.x + dx,
            y: at.y,
        };
        if (1..=FRAMES).all(|i| clear(sample(at, end, side, i - 1), sample(at, end, side, i))) {
            return Some(end);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Point = Point { x: -300, y: 300 };
    const WORK: Rect = Rect {
        left: -800,
        right: 0,
        top: 0,
        bottom: 400,
    };
    #[test]
    fn clears_arc_and_centers_above_icon() {
        let icon = Rect {
            left: -180,
            right: -120,
            top: 390,
            bottom: 400,
        };
        let p = landing(A, 100, &[icon], WORK, |_, _| true).unwrap();
        assert_eq!(p, Point { x: -200, y: 280 });
        assert_eq!(sample(A, p, 100, 0), A);
        assert_eq!(sample(A, p, 100, 6).y, 220);
        assert_eq!(sample(A, p, 100, FRAMES), p);
    }
    #[test]
    fn edge_fallback_checks_midflight_obstacles_and_range() {
        assert!(landing(A, 100, &[], WORK, |_, p| p.y > 240).is_none());
        assert_eq!(
            landing(A, 100, &[], WORK, |_, p| p.x <= A.x).unwrap().x,
            -400
        );
        assert!(landing(Point { x: -300, y: 0 }, 100, &[], WORK, |_, _| true).is_none());
    }

    #[test]
    fn icons_on_another_monitor_do_not_disable_edge_hops() {
        let other = Rect {
            left: 30,
            right: 100,
            top: 200,
            bottom: 260,
        };
        let p = landing(A, 100, &[other], WORK, |_, _| true).unwrap();
        assert_eq!(p.y + 100, WORK.bottom);
        assert_eq!((p.x - A.x).abs(), 100);
    }
    #[test]
    fn manual_hop_tries_both_directions_and_respects_low_ceilings() {
        assert_eq!(
            open_space(A, 100, |_, p| p.x > A.x),
            Some(Point { x: -200, y: 300 })
        );
        assert_eq!(open_space(A, 100, |_, p| p.y >= 250), None);
    }
}
