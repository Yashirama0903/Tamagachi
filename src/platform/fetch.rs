//! A small separate ball window keeps everything outside the ball click-through.
use super::*;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Ready,
    Held,
    Flying,
    Chasing,
    Returning,
}

#[derive(Clone, Copy)]
pub(super) struct Game {
    stage: Stage,
    court: Rect,
    origin: Point,
    diameter: i32,
    side: i32,
    // Ball centre in screen pixels. Velocity uses pixels per second.
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    last: Instant,
    start: Point,
    offset: Point,
    pointer: Point,
    runner: Point,
    landing: Point,
    air: f64,
    lift: (f64, f64),
    frame: u32,
    zoom: f64,
    roll: f64,
    roll_vel: f64,
    ball_phase: u8,
}
impl Game {
    fn new(origin: Point, side: i32, court: Rect, dpi: u32) -> Self {
        let diameter = scale(36, dpi);
        let mut g = Self {
            stage: Stage::Ready,
            origin,
            side,
            court,
            diameter,
            x: 0.,
            y: 0.,
            vx: 0.,
            vy: 0.,
            last: Instant::now(),
            start: Point::default(),
            offset: Point::default(),
            pointer: Point::default(),
            runner: origin,
            landing: origin,
            air: 0.,
            lift: (0., 0.),
            frame: 0,
            zoom: dpi as f64 / 96.,
            roll: 0.,
            roll_vel: 0.,
            ball_phase: 0,
        };
        g.park();
        g
    }
    fn ball_phase(self) -> u8 {
        (self.roll.rem_euclid(12.0) as u8) % 12
    }
    fn park(&mut self) {
        self.stage = Stage::Ready;
        self.roll_vel = 0.;
        // Leave a gap for grabbing the ball even beside a column of icons.
        let d = self.diameter;
        let side = self.side;
        let Point { x, y } = self.origin;
        let mut edges = [x - d - 8, x + side + 8];
        if x - self.court.left < self.court.right - x - side {
            edges.reverse();
        }
        let mid = x + (side - d) / 2;
        let row = y + side * 2 / 3 - d / 2;
        for (px, py) in [
            (edges[0], row),
            (edges[1], row),
            (mid, y - d - 8),
            (mid, y + side + 8),
        ] {
            let ball = route::safe(Point { x: px, y: py }, self.court, d);
            let point = center(ball, d);
            self.x = point.x as f64;
            self.y = point.y as f64;
            if ball.x + d <= x || ball.x >= x + side || ball.y + d <= y || ball.y >= y + side {
                break;
            }
        }
    }
    fn at(self) -> Point {
        Point {
            x: self.x.round() as i32 - self.diameter / 2,
            y: self.y.round() as i32 - self.diameter / 2,
        }
    }
    fn bound(&mut self) {
        let r = self.diameter / 2;
        let left = (self.court.left + r) as f64;
        let top = (self.court.top + r) as f64;
        self.x = self.x.clamp(
            left,
            ((self.court.right - self.diameter + r) as f64).max(left),
        );
        self.y = self.y.clamp(
            top,
            ((self.court.bottom - self.diameter + r) as f64).max(top),
        );
    }
    fn take(&mut self, p: Point) {
        self.stage = Stage::Held;
        self.start = p;
        self.pointer = center(self.at(), self.diameter);
        self.offset = Point {
            x: self.x as i32 - p.x,
            y: self.y as i32 - p.y,
        };
        self.vx = 0.;
        self.vy = 0.;
        self.roll_vel = 0.;
        self.last = Instant::now();
    }
    fn follow(&mut self, p: Point, dt: f64) {
        // Estimate momentum from the original bounded mouse samples, just
        // like v0.4. The visible ball can be nudged off an icon independently.
        let Point { x, y } = self.pointer;
        let prev_x = self.x;
        let from = self.at();
        self.x = (p.x + self.offset.x) as f64;
        self.y = (p.y + self.offset.y) as f64;
        self.bound();
        self.pointer = center(self.at(), self.diameter);
        let safe = center(
            route::drag_ball(from, self.at(), self.court, self.diameter),
            self.diameter,
        );
        self.x = safe.x as f64;
        self.y = safe.y as f64;
        self.roll += (self.x - prev_x) / (self.diameter as f64 * 0.45).max(1.0);
        let factor = 1. - (-dt / 0.052).exp();
        self.vx += ((self.pointer.x - x) as f64 / dt - self.vx) * factor;
        self.vy += ((self.pointer.y - y) as f64 / dt - self.vy) * factor;
    }
    fn release(&mut self, p: Point) {
        if route::distance(self.start, p) < 5. * self.zoom
            && self.vx.hypot(self.vy) < 120. * self.zoom
        {
            self.park();
            return;
        }
        self.stage = Stage::Flying;
        self.frame = 0;
        self.air = 0.;
        self.lift = (self.x, self.y);
        let limit = 0.29
            * ((self.court.right - self.court.left) as f64)
                .hypot((self.court.bottom - self.court.top) as f64);
        // A slow release places the ball at the pointer. A faster flick gives it momentum.
        let speed = self.vx.hypot(self.vy);
        let time = if speed < 65. * self.zoom {
            0.
        } else {
            0.20f64.min(limit / speed)
        };
        let from = self.at();
        self.x = self.pointer.x as f64 + self.vx * time;
        self.y = self.pointer.y as f64 + self.vy * time;
        self.bound();
        let stop = center(
            route::flight(from, self.at(), self.court, self.diameter),
            self.diameter,
        );
        self.x = stop.x as f64;
        self.y = stop.y as f64;
        let desired = Point {
            x: self.x.round() as i32 - self.side / 2,
            y: self.y.round() as i32 - self.side / 2,
        };
        let (start, dest) = route::plan(self.runner, desired, self.court, self.side);
        self.runner = start;
        let goal = if dest == clamp(desired, self.court, self.side) {
            route::safe(self.at(), self.court, self.diameter)
        } else {
            Point {
                x: dest.x + (self.side - self.diameter) / 2,
                y: dest.y + (self.side - self.diameter) / 2,
            }
        };
        let safe = route::flight(from, goal, self.court, self.diameter);
        self.landing = center(safe, self.diameter);
        if safe != goal {
            let want = Point {
                x: self.landing.x - self.side / 2,
                y: self.landing.y - self.side / 2,
            };
            self.runner = route::plan(self.runner, want, self.court, self.side).0;
        }
        (self.x, self.y) = self.lift;
        let dir = if (self.landing.x as f64 - self.lift.0) < -1.0 {
            -1.0
        } else {
            1.0
        };
        let dist = (self.landing.x as f64 - self.lift.0).hypot(self.landing.y as f64 - self.lift.1);
        self.roll_vel = dir * (dist / 26.0).clamp(5.0, 14.0);
    }
    fn advance(&mut self, dt: f64, speed: f64) -> bool {
        if !matches!(
            self.stage,
            Stage::Flying | Stage::Chasing | Stage::Returning
        ) {
            return false;
        }
        self.frame = self.frame.wrapping_add(1);
        if route::changed() {
            let (start, end) = route::plan(self.runner, route::goal(), self.court, self.side);
            self.runner = start;
            if self.stage == Stage::Returning {
                self.origin = end;
            } else {
                self.landing = center(end, self.side);
            }
        }
        if self.stage == Stage::Flying {
            let prev_x = self.x;
            let prev_y = self.y;
            let from = self.at();
            self.air += dt;
            let t = (self.air / 0.53).min(1.);
            let (x, y) = self.lift;
            let height = if t < 0.72 {
                let u = t / 0.72;
                4. * u * (1. - u) * 68.
            } else {
                let u = (t - 0.72) / 0.28;
                4. * u * (1. - u) * 13.
            };
            let k = 1. - (1. - t).powi(2);
            self.x = x + (self.landing.x as f64 - x) * k;
            self.y = y + (self.landing.y as f64 - y) * k - height * self.zoom;
            self.bound();
            // Clip the decorative bounce too. A curved path can otherwise
            // graze a row of icons above a clear horizontal throw.
            let mut safe = route::flight(from, self.at(), self.court, self.diameter);
            if safe != self.at() {
                // An overhanging icon should flatten the bounce, not catch a
                // ball whose intended landing spot is still reachable.
                let baseline = y + (self.landing.y as f64 - y) * k;
                self.y = baseline;
                self.bound();
                let base = self.at();
                if route::flight(from, base, self.court, self.diameter) == base {
                    let up = Point {
                        x: base.x,
                        y: base.y - (height * self.zoom).round() as i32,
                    };
                    let peak = route::flight(base, up, self.court, self.diameter);
                    let candidate = route::flight(from, peak, self.court, self.diameter);
                    safe = if candidate == peak { peak } else { base };
                    self.y = center(safe, self.diameter).y as f64;
                } else {
                    self.y = baseline - height * self.zoom;
                    self.bound();
                }
            }
            if safe != self.at() {
                let p = center(safe, self.diameter);
                self.x = p.x as f64;
                self.y = p.y as f64;
                self.landing = p;
                let want = Point {
                    x: p.x - self.side / 2,
                    y: p.y - self.side / 2,
                };
                self.runner = route::plan(self.runner, want, self.court, self.side).0;
                self.stage = Stage::Chasing;
            }
            let dx = self.x - prev_x;
            let dy = self.y - prev_y;
            let step_px = if dx.abs() >= 0.25 {
                dx
            } else {
                dy.abs() * if self.roll_vel < 0.0 { -0.5 } else { 0.5 }
            };
            self.roll += step_px / (self.diameter as f64 * 0.28).max(1.0);
            if t >= 1. {
                self.stage = Stage::Chasing;
            }
        } else if self.stage == Stage::Chasing {
            self.air += dt;
            self.x = self.landing.x as f64;
            self.y = self.landing.y as f64;
            if self.roll_vel.abs() >= 0.12 {
                self.roll += self.roll_vel * dt;
                self.roll_vel *= (-dt * 4.2).exp();
            } else {
                self.roll_vel = 0.0;
            }
        }
        let (at, done) = route::next(self.runner, speed * self.zoom * dt, self.side);
        self.runner = at;
        if self.stage == Stage::Chasing && done {
            self.stage = Stage::Returning;
            let (_, home) = route::plan(at, self.origin, self.court, self.side);
            self.origin = home;
        } else if self.stage == Stage::Returning {
            let prev_x = self.x;
            self.x = (at.x + self.side / 2) as f64;
            self.y = (at.y + self.side * 2 / 3) as f64;
            self.bound();
            self.roll += (self.x - prev_x) / (self.diameter as f64 * 0.35).max(1.0);
            if done {
                self.park();
                return true;
            }
        }
        false
    }
}
// Move the ball and update its rolling frame whenever its rotation phase changes.
unsafe fn place(g: &mut Game) {
    let p = g.at();
    let phase = g.ball_phase();
    if phase != g.ball_phase {
        g.ball_phase = phase;
        drawing::present(state().ball, g.diameter, Pose::BallRoll(phase), p);
    } else {
        SetWindowPos(state().ball, -1, p.x, p.y, 0, 0, 0x11);
    }
}
unsafe fn take(p: Point) {
    let s = state();
    if let Some(mut g) = s.game.filter(|g| g.stage == Stage::Ready) {
        panel::close();
        KillTimer(s.owner, END_FETCH);
        g.take(p);
        edit(|s| s.game = Some(g));
        SetTimer(s.owner, PLAY, 15, 0);
    }
}
unsafe fn follow(p: Point, release: bool) {
    let s = state();
    if let Some(mut g) = s.game.filter(|g| g.stage == Stage::Held) {
        let dt = g.last.elapsed().as_secs_f64().clamp(0.005, 0.08);
        g.last = Instant::now();
        g.follow(p, dt);
        if release {
            g.release(p);
            if g.stage == Stage::Ready {
                KillTimer(s.owner, PLAY);
                SetTimer(s.owner, END_FETCH, 15000, 0);
            } else {
                SetTimer(s.owner, PLAY, 25, 0);
            }
        }
        place(&mut g);
        edit(|s| s.game = Some(g));
    }
}
pub(super) unsafe fn tick(h: Handle) {
    let Some(mut g) = state().game else { return };
    if g.stage == Stage::Held {
        let primary = if GetSystemMetrics(23) != 0 { 2 } else { 1 };
        follow(cursor(), GetAsyncKeyState(primary) >= 0);
        return;
    }
    if g.stage == Stage::Ready {
        return;
    }
    let dt = g.last.elapsed().as_secs_f64().clamp(0.01, 0.05);
    g.last = Instant::now();
    let prev = g.runner;
    let s = state();
    let speed = progress::speed(
        s.kind,
        s.profile.map_or(0, |p| journal::seed(s.kind, p.seed)),
    );
    let done = g.advance(dt, speed);
    let at = g.runner;
    if done {
        KillTimer(h, PLAY);
        SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
        act(h, Action::Fetch);
        SetTimer(h, END_FETCH, 15000, 0);
    } else {
        let gait = Pose::Trot((g.frame / 3) as u8, g.runner.x >= prev.x);
        if state().pose != gait {
            draw(h, at, g.side, gait);
        } else {
            SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
        }
    }
    place(&mut g);
    edit(|s| s.game = Some(g));
}
unsafe extern "system" fn ball_proc(h: Handle, msg: u32, wp: usize, lp: isize) -> isize {
    match msg {
        0x21 => return 3,
        DOWN => take(cursor()),
        UP => follow(cursor(), true),
        RIGHT_UP | 0x1f | 0x10 => stop(),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe fn create() -> Handle {
    let name = wide("Tamagachi.Ball");
    let instance = GetModuleHandleW(null());
    let class = Class {
        style: 0,
        proc: ball_proc,
        class_extra: 0,
        window_extra: 0,
        instance,
        icon: 0,
        cursor: LoadCursorW(0, 32649),
        background: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    RegisterClassW(&class);
    CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        name.as_ptr(),
        wide("Fetch · Drag and release the ball").as_ptr(),
        0x80000000,
        0,
        0,
        1,
        1,
        state().owner,
        0,
        instance,
        null(),
    )
}
pub(super) unsafe fn start(h: Handle) {
    cues::emit(state().kind, Event::Fetch);
    if state().hidden {
        show(h, true)
    }
    panel::close();
    stop();
    let s = state();
    let ball = if s.ball == 0 { create() } else { s.ball };
    let work = monitor(center(pos(h), s.side)).work;
    let at = route::safe(pos(h), work, s.side);
    let mut g = Game::new(at, s.side, work, GetDpiForWindow(h));
    if ball == 0 || !drawing::present(ball, g.diameter, Pose::Ball, g.at()) {
        edit(|s| s.note = "Ball unavailable. Try Play again.");
        panel::open(h);
        return;
    }
    edit(|s| {
        s.game = Some(g);
        s.ball = ball;
        s.paused = false;
    });
    KillTimer(h, ANIMATE);
    layer(h);
    draw(h, at, s.side, Pose::Happy);
    panel::open(h);
    SetTimer(h, END_FETCH, 15000, 0);
    ShowWindow(ball, SW_SHOWNOACTIVATE);
    place(&mut g);
    edit(|s| s.game = Some(g));
}
pub(super) unsafe fn stop() {
    let s = state();
    if s.game.is_none() {
        return;
    }
    panel::close();
    KillTimer(s.owner, END_FETCH);
    KillTimer(s.owner, PLAY);
    ShowWindow(s.ball, 0);
    edit(|s| s.game = None);
    layer(s.owner);
    pose(s.owner, Pose::Idle);
}
#[cfg(test)]
pub(super) unsafe fn simulate(h: Handle) {
    let g = state().game.unwrap();
    let at = center(g.at(), g.diameter);
    take(at);
    let target = Point {
        x: at.x - 320,
        y: at.y - 110,
    };
    follow(target, false);
    assert_ne!(pos(state().ball), g.at());
    follow(target, true);
    let mut moved = false;
    let mut vertical = false;
    for _ in 0..1200 {
        tick(h);
        let ball = state().game.unwrap();
        let mut bounds = Rect::default();
        assert_ne!(GetWindowRect(state().ball, &mut bounds), 0);
        assert_eq!(bounds.right - bounds.left, g.diameter);
        assert_eq!(bounds.bottom - bounds.top, g.diameter);
        assert_eq!(pos(state().ball), ball.at());
        moved |= pos(h).x != g.origin.x;
        vertical |= (pos(h).y - g.origin.y).abs() > 45;
        if state().game.unwrap().stage == Stage::Ready {
            break;
        }
    }
    assert!(moved && vertical);
    assert_eq!(pos(h), g.origin);
    assert_eq!(state().game.unwrap().stage, Stage::Ready);
}
#[test]
fn throws_stay_on_monitor_and_return_once() {
    let court = Rect {
        left: -1920,
        top: -500,
        right: 0,
        bottom: 540,
    };
    for (x, y) in [(-1800, 300), (-615, -400), (-40, 430), (-915, 90)] {
        let mut g = Game::new(Point { x: -960, y: 439 }, 96, court, 96);
        let p = center(g.at(), g.diameter);
        g.take(p);
        g.release(p);
        assert_eq!(g.stage, Stage::Ready);
        g.take(p);
        g.follow(Point { x, y }, 0.02);
        g.release(Point { x, y });
        let mut rewards = 0;
        for _ in 0..500 {
            rewards += g.advance(0.025, 480.) as u32;
            let a = g.at();
            assert!(a.x >= court.left && a.x + g.diameter <= court.right);
            assert!(a.y >= court.top && a.y + g.diameter <= court.bottom);
        }
        assert_eq!(rewards, 1);
        assert_eq!(g.runner, g.origin);
    }
}

#[test]
fn slow_release_lands_at_different_heights_and_returns() {
    let court = Rect {
        left: 10,
        top: 10,
        right: 1910,
        bottom: 1008,
    };
    for y in [45, 170, 470, 810, 984] {
        let mut g = Game::new(Point { x: 1550, y: 640 }, 120, court, 120);
        g.take(center(g.at(), g.diameter));
        let aim = Point { x: 735, y };
        g.follow(aim, 0.02);
        for _ in 0..35 {
            g.follow(aim, 0.02)
        }
        g.release(aim);
        assert_eq!(g.landing, aim);
        let mut collected = false;
        let mut returns = 0;
        for _ in 0..480 {
            returns += g.advance(0.025, 560.) as i32;
            assert_eq!(g.at(), clamp(g.at(), court, g.diameter));
            assert_eq!(g.runner, clamp(g.runner, court, g.side));
            if g.stage == Stage::Returning && route::distance(center(g.runner, g.side), aim) < 62. {
                collected = true;
            }
        }
        assert!(collected);
        assert_eq!(returns, 1);
    }
}

#[test]
fn fast_drag_and_release_never_enter_icon_column() {
    let court = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1000,
    };
    // A restricted shell reserves x=0..480. Even a single mouse event
    // spanning the screen must leave the ball entirely outside it.
    for side in [80, 120, 180] {
        let mut g = Game::new(Point { x: 1450, y: 610 }, side, court, 120);
        g.take(center(g.at(), g.diameter));
        let end = Point { x: -100, y: 250 };
        g.follow(end, 0.005);
        assert!(g.at().x > 480);
        g.release(end);
        let mut rewards = 0;
        for _ in 0..420 {
            rewards += g.advance(0.025, 530.) as u32;
            assert!(g.at().x > 480 && g.runner.x > 480);
        }
        assert_eq!(rewards, 1);
    }
}
#[test]
fn v4_flick_velocity_range_and_bounce() {
    let court = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1000,
    };
    let mut g = Game::new(Point { x: 1250, y: 640 }, 120, court, 120);
    let mut p = center(g.at(), g.diameter);
    g.take(p);
    let mut expected = (0.0, 0.0);
    for (dx, dy, dt) in [
        (-25, 6, 0.018f64),
        (-19, -7, 0.014),
        (-30, -12, 0.016),
        (-10, -4, 0.008),
    ] {
        p.x += dx;
        p.y += dy;
        g.follow(p, dt);
        let alpha = 1. - (-dt / 0.052).exp();
        expected.0 += (dx as f64 / dt - expected.0) * alpha;
        expected.1 += (dy as f64 / dt - expected.1) * alpha;
        assert_eq!(center(g.at(), g.diameter), p);
        assert_eq!((g.vx, g.vy), expected);
    }
    g.release(p);
    assert_eq!(
        g.landing,
        Point {
            x: (p.x as f64 + expected.0 * 0.2).round() as i32,
            y: (p.y as f64 + expected.1 * 0.2).round() as i32
        }
    );
    for f in 1..=53 {
        g.advance(0.01, 120.);
        let t = f as f64 / 53.;
        let (u, height) = if t < 0.72 {
            (t / 0.72, 68.)
        } else {
            ((t - 0.72) / 0.28, 13.)
        };
        let k = 1. - (1. - t).powi(2);
        assert!((g.x - (p.x as f64 + (g.landing.x - p.x) as f64 * k)).abs() < 0.001);
        assert!(
            (g.y - (p.y as f64 + (g.landing.y - p.y) as f64 * k
                - 4. * u * (1. - u) * height * 1.25))
                .abs()
                < 0.001
        );
    }
}
