//! A small separate ball window keeps everything outside the ball click-through.
use super::*;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Ready,
    Held,
    Flying,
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
    runner: f64,
    frame: u32,
    zoom: f64,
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
            runner: origin.x as f64,
            frame: 0,
            zoom: dpi as f64 / 96.,
        };
        g.park();
        g
    }
    fn floor(self) -> f64 {
        (self.origin.y + self.side - self.diameter / 2 - 2) as f64
    }
    fn park(&mut self) {
        self.stage = Stage::Ready;
        let margin = self.diameter / 2 + 8;
        self.x = if self.origin.x - self.court.left > self.court.right - self.origin.x - self.side {
            self.origin.x - margin
        } else {
            self.origin.x + self.side + margin
        } as f64;
        self.y = self.floor();
        self.bound();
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
        self.x = self
            .x
            .clamp(left, ((self.court.right - r) as f64).max(left));
        self.y = self.y.clamp(top, self.floor().max(top));
    }
    fn take(&mut self, p: Point) {
        self.stage = Stage::Held;
        self.start = p;
        self.offset = Point {
            x: self.x as i32 - p.x,
            y: self.y as i32 - p.y,
        };
        self.vx = 0.;
        self.vy = 0.;
        self.last = Instant::now();
    }
    fn follow(&mut self, p: Point, dt: f64) {
        let (x, y) = (self.x, self.y);
        self.x = (p.x + self.offset.x) as f64;
        self.y = (p.y + self.offset.y) as f64;
        self.bound();
        let factor = 1. - (-dt / 0.052).exp();
        self.vx += ((self.x - x) / dt - self.vx) * factor;
        self.vy += ((self.y - y) / dt - self.vy) * factor;
    }
    fn release(&mut self, p: Point) {
        let dx = (p.x - self.start.x) as f64;
        let dy = (p.y - self.start.y) as f64;
        if dx.hypot(dy) < 5. * self.zoom && self.vx.hypot(self.vy) < 120. * self.zoom {
            self.park();
            return;
        }
        let z = self.zoom;
        self.stage = Stage::Flying;
        self.vx = (self.vx * 0.77 + dx * 0.42).clamp(-1950. * z, 1950. * z);
        self.vy = (self.vy * 0.65 + dy * 0.24).clamp(-1350. * z, 900. * z);
        if self.floor() - self.y < 40. * z {
            self.vy = self.vy.min(-290. * z);
        }
        self.frame = 0;
    }
    // Integrate gravity and damped bounces before moving the runner. Only the
    // transition back to Ready awards credit, even on a very short throw.
    fn advance(&mut self, dt: f64, speed: f64) -> bool {
        if !matches!(self.stage, Stage::Flying | Stage::Returning) {
            return false;
        }
        let z = self.zoom;
        self.frame = self.frame.wrapping_add(1);
        let half = self.side as f64 / 2.;
        let target = if self.stage == Stage::Flying {
            self.vy += 2200. * z * dt;
            self.x += self.vx * dt;
            self.y += self.vy * dt;
            let (x, y) = (self.x, self.y);
            self.bound();
            if self.x != x {
                self.vx *= -0.58;
            }
            if self.y != y {
                if y > self.y {
                    self.vy = if self.vy > 170. * z {
                        -self.vy * 0.46
                    } else {
                        0.
                    };
                    self.vx *= 0.72;
                } else {
                    self.vy = self.vy.abs() * 0.52;
                }
            }
            if self.vx.abs() < 8. * z {
                self.vx = 0.;
            }
            (self.x - half).clamp(
                self.court.left as f64,
                (self.court.right - self.side).max(self.court.left) as f64,
            )
        } else {
            self.origin.x as f64
        };
        let stride = speed * z * dt;
        self.runner += (target - self.runner).clamp(-stride, stride);
        if self.stage == Stage::Flying
            && (self.runner - target).abs() < half * 0.64
            && self.y > self.floor() - half
            && self.frame > 4
            && self.vy.abs() < 530. * z
        {
            self.stage = Stage::Returning;
        }
        if self.stage == Stage::Returning {
            self.x = self.runner + half;
            self.y = self.origin.y as f64 + half * 1.4;
            if (self.runner - target).abs() < 0.5 && target == self.origin.x as f64 {
                self.park();
                return true;
            }
        }
        false
    }
}
unsafe fn place(g: Game) {
    let p = g.at();
    SetWindowPos(state().ball, -1, p.x, p.y, 0, 0, 0x11);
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
                SetTimer(s.owner, END_FETCH, 35000, 0);
            } else {
                SetTimer(s.owner, PLAY, 25, 0);
            }
        }
        edit(|s| s.game = Some(g));
        place(g);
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
    let speed = progress::speed(s.kind, s.profile.map_or(0, |p| p.seed));
    let done = g.advance(dt, speed);
    edit(|s| s.game = Some(g));
    let at = Point {
        x: g.runner.round() as i32,
        y: g.origin.y,
    };
    if done {
        KillTimer(h, PLAY);
        SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
        act(h, Action::Fetch);
        SetTimer(h, END_FETCH, 35000, 0);
    } else {
        let gait = Pose::Trot(((g.frame / 3) % 12) as u8, g.runner >= prev);
        if state().pose != gait {
            draw(h, at, g.side, gait);
        } else {
            SetWindowPos(h, 0, at.x, at.y, 0, 0, MOVE_ONLY);
        }
    }
    place(g)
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
    if state().hidden {
        show(h, true)
    }
    panel::close();
    stop();
    let s = state();
    let ball = if s.ball == 0 { create() } else { s.ball };
    let work = monitor(center(pos(h), s.side)).work;
    let mut at = clamp(pos(h), work, s.side);
    at.y = work.bottom - s.side - 3;
    at = clamp(at, work, s.side);
    let g = Game::new(at, s.side, work, GetDpiForWindow(h));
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
    draw(h, at, s.side, Pose::Idle);
    panel::open(h);
    SetTimer(h, END_FETCH, 35000, 0);
    ShowWindow(ball, SW_SHOWNOACTIVATE);
    place(g);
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
    for _ in 0..1200 {
        tick(h);
        moved |= pos(h).x != g.origin.x;
        if state().game.unwrap().stage == Stage::Ready {
            break;
        }
    }
    assert!(moved);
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
        assert_eq!(g.runner, -960.);
    }
}
