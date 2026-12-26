use super::cones::{Cone, volcanoes};
use super::forms::Form;
use super::land::volcano_field;
use super::noise::{At, random, step};
use super::place::{bent, place_at};
use super::spray::{facing, faded};
use crate::snow::air;
use crate::snow::falling_snow::color;
use mod_api::*;
use std::f64::consts::TAU;
use std::sync::Mutex;

const REACH: f64 = 260.0;
const LOOK_AGAIN: i64 = 60;
const BATCH: usize = 1000;
const SEA_TOP: f64 = 63.0;
const BRIGHT: f32 = 0.75;
const VENTS: i32 = 7;
const PUFFS: i32 = 26;
const LAKE_PUFFS: i32 = 90;

struct Vent {
    at: [f64; 3],
    wide: f64,
    tall: f64,
    puffs: i32,
}

#[derive(Default)]
struct View {
    seen: i64,
    vents: Vec<Vent>,
}

#[derive(Default)]
pub struct Gas {
    view: Mutex<View>,
}

impl Gas {
    // --------- live volcanoes close by ---------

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
        view.vents = vents(&At { seed, x: f64::from(x), z: f64::from(z) });
    }

    // --------- gas rises, spreads and thins out ---------

    pub fn draw(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterWeather {
            return;
        }
        let view = self.view.lock().unwrap();
        if view.vents.is_empty() {
            return;
        }
        let day = host.client_session().client_level().and_then(|level| level.day_time(host));
        let color = color(day.unwrap_or(0), BRIGHT);
        let time = event.view.game_time.rem_euclid(1 << 20) as f64 + f64::from(event.view.partial_tick);
        let camera = event.view.camera;
        let quads: Vec<WorldQuad> =
            view.vents.iter().flat_map(|vent| vent.gas(time, camera, color)).collect();
        for part in quads.chunks(BATCH) {
            let _ = event.draw.quads(part);
        }
    }
}

fn vents(here: &At) -> Vec<Vent> {
    let there = bent(here);
    let Some(field) = volcano_field(&there) else {
        return Vec::new();
    };
    let all = volcanoes(here.seed, &field);
    let live = all.cones.iter().filter(|cone| cone.live);
    live.filter(|cone| (cone.x - there.x).hypot(cone.z - there.z) < REACH + cone.reach)
        .flat_map(|cone| of_cone(here, cone))
        .filter(|vent| (vent.at[0] - here.x).hypot(vent.at[2] - here.z) < REACH)
        .collect()
}

fn of_cone(here: &At, cone: &Cone) -> Vec<Vent> {
    let mut vents = Vec::new();
    let main = cone.has_lake().then(|| ([0.0; 2], cone.lake(), cone.crater * cone.pool, cone.deep.min(45.0)));
    let small = cone.vents.iter().filter(|vent| vent.lava);
    let small = small.map(|vent| (vent.out, vent.level(), vent.wide * 0.50, vent.deep));
    for (out, level, half, deep) in main.into_iter().chain(small) {
        let [x, z] = real_spot(here, cone.x + out[0], cone.z + out[1]);
        let at = [x, SEA_TOP + level, z];
        vents.push(Vent { at, wide: half * 0.8, tall: 34.0 + deep, puffs: LAKE_PUFFS });
    }
    let from = if cone.form == Form::Dome { 0.10 } else { 1.02 };
    for one in 0..VENTS {
        let luck = |salt| random(here.seed, salt, one, cone.x as i32);
        let turn = luck(5801) * TAU;
        let out = cone.crater * (from + if from < 1.0 { 0.45 } else { 0.22 } * luck(5802));
        let [x, z] = real_spot(here, cone.x + turn.cos() * out, cone.z + turn.sin() * out);
        let place = place_at(here.seed, x.floor() as i32, z.floor() as i32);
        if !place.lava {
            let at = [x, SEA_TOP + place.height, z];
            vents.push(Vent { at, wide: 0.5, tall: 6.0 + 7.0 * luck(5803), puffs: PUFFS });
        }
    }
    vents
}

fn real_spot(near: &At, x: f64, z: f64) -> [f64; 2] {
    let mut here = At { seed: near.seed, x, z };
    for _ in 0..24 {
        let there = bent(&here);
        here = here.moved((x - there.x) * 0.5, (z - there.z) * 0.5);
    }
    [here.x, here.z]
}

impl Vent {
    fn gas(&self, time: f64, camera: [f64; 3], color: u32) -> impl Iterator<Item = WorldQuad> {
        (0..self.puffs).filter_map(move |one| {
            let luck = |salt| random(self.at[0] as i64, salt, one, self.at[2] as i32);
            let life = (70.0 + 50.0 * luck(5811)) * (self.tall / 9.0).sqrt();
            let age = (time / life + luck(5812)).fract();
            let turn = luck(5813) * TAU;
            let out = self.wide * luck(5814).sqrt() + 0.10 * self.tall * age * luck(5815);
            let drift = 0.45 * self.tall * age * age;
            let at = [
                self.at[0] + turn.cos() * out + drift,
                self.at[1] + self.tall * age * (0.6 + 0.4 * luck(5816)),
                self.at[2] + turn.sin() * out + 0.4 * drift,
            ];
            let size = (0.12 + 0.035 * self.tall * (0.3 + age)) * (0.6 + 0.8 * luck(5817));
            let seen = step(0.0, 0.18, age) * (1.0 - age) * 0.42;
            facing(at, [size, size], camera, faded(color, seen))
        })
    }
}
