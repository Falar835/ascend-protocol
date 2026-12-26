use super::noise::{At, random, step};
use super::stream_levels::Fall;
use super::streams::{all_near, wobble};
use crate::snow::air;
use crate::snow::falling_snow::color;
use mod_api::*;
use std::sync::Mutex;

const REACH: f64 = 72.0;
const LOOK_AGAIN: i64 = 40;
const LEAST_FALL: f64 = 4.0;
const MOST_FALLS: usize = 5;
const BATCH: usize = 1000;
const SEA_TOP: f64 = 62.9;
const BRIGHT: f32 = 0.55;

struct Curtain {
    x: f64,
    z: f64,
    ahead: [f64; 2],
    half: f64,
    top: f64,
    foot: f64,
}

#[derive(Default)]
struct View {
    seen: i64,
    falls: Vec<Curtain>,
}

#[derive(Default)]
pub struct Spray {
    view: Mutex<View>,
}

impl Spray {
    // --------- which falls are close ---------

    pub fn look(&self, host: &dyn ClientHost) {
        let mut view = self.view.lock().unwrap();
        let level = host.client_session().client_level();
        let eye = host.local_player().and_then(|player| player.entity().block_position(host));
        let time = level.and_then(|level| level.game_time(host));
        let (Some(time), Some([x, _, z]), Some(seed)) = (time, eye, air::seed()) else {
            *view = View::default();
            return;
        };
        if (time - view.seen).abs() < LOOK_AGAIN {
            return;
        }
        view.seen = time;
        let [x, z] = [x, z].map(f64::from);
        let mut falls: Vec<(f64, Curtain)> = all_near(seed, [x - REACH, z - REACH], [x + REACH, z + REACH])
            .flat_map(|stream| {
                let half = |fall: &Fall| stream.points[fall.at.saturating_sub(1)].half;
                stream.falls.iter().map(|fall| curtain(seed, fall, half(fall))).collect::<Vec<_>>()
            })
            .map(|fall| ((fall.x - x).hypot(fall.z - z), fall))
            .filter(|(away, fall)| *away < REACH && fall.top - fall.foot >= LEAST_FALL)
            .collect();
        falls.sort_by(|a, b| a.0.total_cmp(&b.0));
        view.falls = falls.into_iter().take(MOST_FALLS).map(|(_, fall)| fall).collect();
    }

    // --------- mist at the foot of a fall ---------

    pub fn draw(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterWeather {
            return;
        }
        let view = self.view.lock().unwrap();
        if view.falls.is_empty() {
            return;
        }
        let day = host.client_session().client_level().and_then(|level| level.day_time(host));
        let color = color(day.unwrap_or(0), BRIGHT);
        let time = event.view.game_time.rem_euclid(1 << 20) as f64 + f64::from(event.view.partial_tick);
        let camera = event.view.camera;
        let quads: Vec<WorldQuad> = view
            .falls
            .iter()
            .flat_map(|fall| fall.mist(time, camera, color))
            .collect();
        for part in quads.chunks(BATCH) {
            let _ = event.draw.quads(part);
        }
    }
}

fn curtain(seed: i64, fall: &Fall, half: f64) -> Curtain {
    let [dx, dz] = [fall.to[0] - fall.x, fall.to[1] - fall.z];
    let long = dx.hypot(dz).max(0.01);
    let mut here = At { seed, x: fall.x, z: fall.z };
    for _ in 0..8 {
        let moved = wobble(&here);
        here = here.moved((fall.x - moved.x) * 0.6, (fall.z - moved.z) * 0.6);
    }
    Curtain {
        x: here.x + 0.5,
        z: here.z + 0.5,
        ahead: [dx / long, dz / long],
        half,
        top: SEA_TOP + fall.top,
        foot: SEA_TOP + fall.foot,
    }
}

impl Curtain {
    fn at(&self, side: f64, ahead: f64) -> [f64; 2] {
        let [dx, dz] = self.ahead;
        let ahead = ahead + 0.44 * (side.abs() - 1.0).max(0.0);
        [self.x + dx * ahead - dz * side, self.z + dz * ahead + dx * side]
    }

    fn mist(&self, time: f64, camera: [f64; 3], color: u32) -> impl Iterator<Item = WorldQuad> {
        let tall = self.top - self.foot;
        let count = (50.0 + tall * 11.0).min(420.0) as i32;
        (0..count).filter_map(move |one| {
            let luck = |salt| random(11, salt, one, 0);
            let life = 40.0 + 45.0 * luck(5611);
            let age = (time / life + luck(5612)).fract();
            let turn = luck(5613) * std::f64::consts::TAU;
            let out = (1.0 + 0.16 * tall.min(24.0)) * age * (0.4 + luck(5614));
            let [x, z] = self.at((luck(5615) - 0.5) * 2.0 * self.half, 2.0 + out * 0.8);
            let up = (1.0 + 0.24 * tall.min(30.0)) * (age * (1.7 - age)) * (0.3 + 0.7 * luck(5616));
            let size = 0.10 + 0.55 * age * (0.4 + luck(5617));
            let seen = step(0.0, 0.12, age) * (1.0 - age) * 0.42;
            let at = [x + turn.cos() * out, self.foot + up, z + turn.sin() * out];
            facing(at, [size, size], camera, faded(color, seen))
        })
    }
}

pub fn faded(color: u32, part: f64) -> u32 {
    let alpha = (f64::from(color >> 24) * part.clamp(0.0, 1.0)) as u32;
    color & 0x00FF_FFFF | alpha << 24
}

pub fn facing(at: [f64; 3], [wide, tall]: [f64; 2], camera: [f64; 3], color: u32) -> Option<WorldQuad> {
    let [dx, dz] = [at[0] - camera[0], at[2] - camera[2]];
    let away = dx.hypot(dz);
    if away < 0.5 || color >> 24 == 0 {
        return None;
    }
    let [rx, rz] = [dz / away * wide, -dx / away * wide];
    let corner = |side: f64, up: f64| [at[0] + rx * side, at[1] + tall * up, at[2] + rz * side];
    let corners = [corner(-1.0, 1.0), corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0)];
    Some(WorldQuad::new(corners, color, WorldDepth::Tested))
}
