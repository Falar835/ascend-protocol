use super::current::{Current, FASTEST, current};
use super::noise::{mix_to, random, step};
use crate::snow::falling_snow::color;
use mod_api::*;
use std::sync::Mutex;

const REACH: f64 = 34.0;
const FORGET: f64 = 44.0;
const CLEAR_TO: f64 = 22.0;
const GONE_AT: f64 = 36.0;
const APART_FAST: f64 = 4.0;
const APART_CALM: f64 = 7.0;
const TOO_CLOSE: f64 = 0.55;
const TRIES: i32 = 30;
const MOST: usize = 60;
const PIECE: f64 = 0.6;
const SLOWEST: f64 = 0.035;
const SURFACE: f64 = 0.905;
const BRIGHT: f32 = 0.95;
const BATCH: usize = 1000;

// --------- one long line of foam: where it has been, newest place last ---------

struct Line {
    path: Vec<[f64; 3]>,
    head: [f64; 3],
    before: [f64; 3],
    long: f64,
    wide: f64,
    seen: f64,
    age: f64,
    life: f64,
    sway: f64,
    stopped: bool,
}

#[derive(Default)]
struct State {
    time: i64,
    lines: Vec<Line>,
}

#[derive(Default)]
pub struct FoamLines {
    state: Mutex<State>,
}

impl FoamLines {
    pub fn tick(&self, host: &dyn ClientHost) {
        let mut state = self.state.lock().unwrap();
        let level = host.client_session().client_level();
        let eye = host.local_player().and_then(|player| player.entity().block_position(host));
        let (Some(level), Some([x, _, z])) = (level, eye) else {
            state.lines.clear();
            return;
        };
        let Some(time) = level.game_time(host).filter(|time| *time != state.time) else {
            return;
        };
        state.time = time;
        let [x, z] = [x, z].map(f64::from);
        let wet = |[x, y, z]: [i32; 3]| level.fluid_state(host, [x, y, z]).is_some_and(|fluid| !fluid.is_empty());
        let open = |x: i32, z: i32| {
            current(x, z).filter(|current| wet([x, current.top, z]) && !wet([x, current.top + 1, z]))
        };
        state.lines.iter_mut().for_each(|line| line.drift(&open));
        state.lines.retain(|line| {
            line.age < line.life && (line.head[0] - x).hypot(line.head[2] - z) < FORGET
        });
        if time % 10 == 0 {
            thin_out(&mut state.lines);
        }
        for one in 0..TRIES {
            let luck = |salt| random(time, salt, one, 0);
            let at = [x + (luck(5721) * 2.0 - 1.0) * REACH, z + (luck(5722) * 2.0 - 1.0) * REACH];
            let [block_x, block_z] = at.map(|at| at.floor() as i32);
            if state.lines.len() >= MOST {
                break;
            }
            let Some(here) = current(block_x, block_z) else {
                continue;
            };
            let apart = apart(here.speed);
            if state.lines.iter().any(|line| line.is_near(at, apart)) {
                continue;
            }
            if let Some(current) = open(block_x, block_z) {
                state.lines.push(Line::new(at, &current, luck));
            }
        }
    }

    // --------- draw ---------

    pub fn draw(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterWeather {
            return;
        }
        let state = self.state.lock().unwrap();
        if state.lines.is_empty() {
            return;
        }
        let day = host.client_session().client_level().and_then(|level| level.day_time(host));
        let color = color(day.unwrap_or(0), BRIGHT);
        let part = f64::from(event.view.partial_tick);
        let Some([x, _, z]) = host.local_player().and_then(|player| player.entity().block_position(host)) else {
            return;
        };
        let eye = [f64::from(x), f64::from(z)];
        let quads: Vec<WorldQuad> = state.lines.iter().flat_map(|line| line.quads(part, color, eye)).collect();
        for some in quads.chunks(BATCH) {
            let _ = event.draw.quads(some);
        }
    }
}

// --------- fast water carries more lines than calm water, never closer than 4 blocks ---------

fn apart(speed: f64) -> f64 {
    mix_to(APART_CALM, APART_FAST, step(0.12, 0.5, speed))
}

fn thin_out(lines: &mut [Line]) {
    for late in 1..lines.len() {
        let (older, rest) = lines.split_at_mut(late);
        let line = &mut rest[0];
        let at = [line.head[0], line.head[2]];
        let near = |other: &Line| !other.stopped && other.is_near(at, APART_FAST * TOO_CLOSE);
        if !line.stopped && older.iter().any(near) {
            line.stop();
        }
    }
}

impl Line {
    fn new([x, z]: [f64; 2], current: &Current, luck: impl Fn(u64) -> f64) -> Self {
        let Current { speed, top, .. } = *current;
        let head = [x, f64::from(top) + SURFACE, z];
        Line {
            path: vec![head],
            head,
            before: head,
            long: mix_to(5.0, 9.0, luck(5723)) * mix_to(0.8, 1.2, speed),
            wide: mix_to(0.035, 0.06, luck(5724)) * mix_to(0.8, 1.5, speed),
            seen: mix_to(0.35, 0.85, step(0.1, 0.7, speed)),
            age: 0.0,
            life: mix_to(260.0, 420.0, luck(5725)) * mix_to(1.0, 0.45, speed),
            sway: luck(5726) * std::f64::consts::TAU,
            stopped: false,
        }
    }

    fn is_near(&self, [x, z]: [f64; 2], apart: f64) -> bool {
        let away = |at: &[f64; 3]| (at[0] - x).hypot(at[2] - z);
        away(&self.head) < self.long + apart && self.path.iter().any(|at| away(at) < apart)
    }

    fn stop(&mut self) {
        self.stopped = true;
        self.life = self.life.min(self.age + 30.0);
    }

    fn drift(&mut self, open: &impl Fn(i32, i32) -> Option<Current>) {
        self.age += 1.0;
        self.before = self.head;
        let [x, y, z] = self.head;
        let next = open(x.floor() as i32, z.floor() as i32)
            .filter(|current| (f64::from(current.top) + SURFACE - y).abs() < 1.1);
        let Some(Current { ahead: [dx, dz], speed, top }) = next.filter(|_| !self.stopped) else {
            if !self.stopped {
                self.stop();
            }
            return;
        };
        let pace = (speed * FASTEST).max(SLOWEST);
        let side = 0.16 * (self.sway + self.age * pace * 0.9).sin();
        self.head = [x + (dx - dz * side) * pace, f64::from(top) + SURFACE, z + (dz + dx * side) * pace];
        let last = self.path[self.path.len() - 1];
        if (self.head[0] - last[0]).hypot(self.head[2] - last[2]) >= PIECE {
            self.path.push(self.head);
            if self.path.len() as f64 * PIECE > self.long {
                self.path.remove(0);
            }
        }
    }

    // --------- a flat ribbon, thin at both ends ---------

    fn quads(&self, part: f64, color: u32, eye: [f64; 2]) -> Vec<WorldQuad> {
        let now = self.age + part;
        let seen = self.seen * step(0.0, 40.0, now) * (1.0 - step(self.life - 28.0, self.life, now));
        let head = [0, 1, 2].map(|axis| mix_to(self.before[axis], self.head[axis], part));
        let away = (head[0] - eye[0]).hypot(head[2] - eye[1]);
        let seen = seen * (1.0 - step(CLEAR_TO, GONE_AT, away));
        if seen < 0.01 {
            return Vec::new();
        }
        let mut path = self.path.clone();
        path.push(head);
        let count = path.len();
        if count < 3 {
            return Vec::new();
        }
        let edges: Vec<[[f64; 3]; 2]> = (0..count)
            .map(|at| {
                let [a, b] = [path[at.saturating_sub(1)], path[(at + 1).min(count - 1)]];
                let [dx, dz] = [b[0] - a[0], b[2] - a[2]];
                let long = dx.hypot(dz).max(0.001);
                let along = at as f64 / (count - 1) as f64;
                let wide = self.wide * (along * std::f64::consts::PI).sin().max(0.0).sqrt();
                let [x, y, z] = path[at];
                let [sx, sz] = [-dz / long * wide, dx / long * wide];
                [[x + sx, y, z + sz], [x - sx, y, z - sz]]
            })
            .collect();
        let alpha = (f64::from(color >> 24) * seen) as u32;
        let color = color & 0x00FF_FFFF | alpha << 24;
        edges
            .windows(2)
            .map(|pair| {
                let corners = [pair[0][0], pair[0][1], pair[1][1], pair[1][0]];
                WorldQuad::new(corners, color, WorldDepth::Tested)
            })
            .collect()
    }
}
