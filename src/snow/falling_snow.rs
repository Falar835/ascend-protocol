use super::air;
use crate::world::noise::random;
use mod_api::client::fog::FogType;
use mod_api::*;
use std::sync::Mutex;

const BOX: f64 = 30.0;
const HALF: i32 = 15;
const FLAKES: i32 = 2600;
const STORM_FLAKES: i32 = 7000;
const BATCH: usize = 1000;
const FAR: f64 = 14.5;
const SIZE: f64 = 0.04;
const FALL: f64 = 0.075;
const STORM_FALL: f64 = 0.16;
const STORM_WIND: f64 = 0.75;
const STORM_SIGHT: f32 = 34.0;
const DAY: i64 = 24000;
const REFRESH: i64 = 10;

#[derive(Default)]
struct View {
    seen: i64,
    corner: [i32; 2],
    heights: Vec<i32>,
    snowing: bool,
    storm: bool,
}

#[derive(Default)]
pub struct FallingSnow {
    view: Mutex<View>,
}

impl FallingSnow {
    // --------- what the sky does here ---------

    pub fn look(&self, host: &dyn ClientHost) {
        let mut view = self.view.lock().unwrap();
        let level = host.client_session().client_level();
        let eye = host.local_player().and_then(|player| player.entity().block_position(host));
        let (Some(level), Some(at), Some(seed)) = (level, eye, air::seed()) else {
            *view = View::default();
            return;
        };
        let Some(time) = level.game_time(host) else {
            return;
        };
        view.snowing = air::is_snowing(seed, air::warmth_at(seed, at), time);
        view.storm = view.snowing && air::is_storm(seed, time);
        let old = (time - view.seen).abs() >= REFRESH || view.heights.is_empty();
        if view.snowing && old {
            let corner = [at[0] - HALF - 2, at[2] - HALF - 2];
            let side = HALF * 2 + 4;
            let columns: Vec<(i32, i32)> =
                (0..side * side).map(|n| (corner[0] + n % side, corner[1] + n / side)).collect();
            if let Ok(heights) = host.client_surface_heights(&columns, Heightmap::MotionBlocking) {
                view.heights = heights.into_iter().map(|top| top.unwrap_or(i32::MAX)).collect();
                view.corner = corner;
                view.seen = time;
            }
        }
    }

    pub fn hides_rain(&self) -> Flow {
        if self.view.lock().unwrap().snowing { Flow::Cancel } else { Flow::Continue }
    }

    // --------- flakes ---------

    pub fn draw(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterWeather {
            return;
        }
        let view = self.view.lock().unwrap();
        let level = host.client_session().client_level();
        let strength = level.and_then(|level| level.weather(host)).map_or(0.0, |sky| sky.0);
        if !view.snowing || strength < 0.02 {
            return;
        }
        let day = level.and_then(|level| level.day_time(host)).unwrap_or(0);
        let color = color(day, strength);
        let time = event.view.game_time.rem_euclid(1 << 20) as f64 + f64::from(event.view.partial_tick);
        let count = if view.storm { STORM_FLAKES } else { FLAKES };
        let camera = event.view.camera;
        let quads: Vec<WorldQuad> = (0..count)
            .map(|flake| flake_at(flake, time, camera, view.storm))
            .filter(|at| view.is_open(*at))
            .filter_map(|at| facing(at, camera, color))
            .collect();
        for part in quads.chunks(BATCH) {
            let _ = event.draw.quads(part);
        }
    }

    // --------- a storm hides the distance ---------

    pub fn fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        let storm = self.view.lock().unwrap().storm;
        if !storm || event.fog_type != FogType::Atmospheric {
            return;
        }
        let level = host.client_session().client_level();
        let strength = level.and_then(|level| level.weather(host)).map_or(0.0, |sky| sky.0);
        let near = |far: f32, close: f32| far + (close - far) * strength;
        let fog = &mut *event.fog;
        fog.environmental_start = near(fog.environmental_start.min(200.0), 2.0);
        fog.environmental_end = near(fog.environmental_end.min(400.0), STORM_SIGHT);
        fog.sky_end = near(fog.sky_end.min(400.0), STORM_SIGHT);
        fog.cloud_end = near(fog.cloud_end.min(400.0), STORM_SIGHT);
    }
}

impl View {
    fn is_open(&self, at: [f64; 3]) -> bool {
        let side = HALF * 2 + 4;
        let [x, z] = [at[0].floor() as i32 - self.corner[0], at[2].floor() as i32 - self.corner[1]];
        let inside = (0..side).contains(&x) && (0..side).contains(&z);
        let top = inside.then(|| self.heights.get((z * side + x) as usize)).flatten();
        top.is_some_and(|top| at[1] >= f64::from(*top))
    }
}

fn flake_at(flake: i32, time: f64, camera: [f64; 3], storm: bool) -> [f64; 3] {
    let start = |salt| random(7, salt, flake, 0) * BOX;
    let own = 0.7 + 0.6 * random(7, 924, flake, 0);
    let sway = (time * 0.05 * own + f64::from(flake)).sin() * 0.35;
    let (fall, wind) = if storm { (STORM_FALL, STORM_WIND) } else { (FALL, 0.012) };
    let moving =
        [start(921) + time * wind * own + sway, start(922) - time * fall * own, start(923) + sway];
    [0, 1, 2].map(|axis| {
        let from = camera[axis] - BOX / 2.0;
        from + (moving[axis] - from).rem_euclid(BOX)
    })
}

fn facing(at: [f64; 3], camera: [f64; 3], color: u32) -> Option<WorldQuad> {
    let [dx, dy, dz] = [0, 1, 2].map(|axis| at[axis] - camera[axis]);
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if !(0.6..FAR).contains(&distance) {
        return None;
    }
    let seen = (1.0 - distance / FAR).mul_add(1.6, 0.15).min(1.0);
    let alpha = (f64::from(color >> 24) * seen) as u32;
    let color = color & 0x00FF_FFFF | alpha << 24;
    let away = dx.hypot(dz).max(0.01);
    let [rx, rz] = [dz / away * SIZE, -dx / away * SIZE];
    let corner = |side: f64, up: f64| [at[0] + rx * side, at[1] + SIZE * up, at[2] + rz * side];
    let corners = [corner(-1.0, 1.0), corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0)];
    Some(WorldQuad::new(corners, color, WorldDepth::Tested))
}

pub fn color(day_time: i64, strength: f32) -> u32 {
    let hour = day_time.rem_euclid(DAY) as f64 / DAY as f64;
    let sun = ((hour * std::f64::consts::TAU).sin() * 2.0 + 0.5).clamp(0.0, 1.0);
    let light = (70.0 + 180.0 * sun) as u32;
    let alpha = (215.0 * strength) as u32;
    alpha << 24 | light << 16 | light << 8 | (light + 5).min(255)
}
