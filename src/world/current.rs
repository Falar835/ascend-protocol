use super::place::{dry, river_run};
use super::stream_bed::stream_run;
use crate::snow::air;
use mod_api::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub const SEA_Y: i32 = 62;
const SLOWEST: f64 = 0.04;
const DEEPEST: i32 = 14;
const PUSH: f64 = 2.6;
pub const FASTEST: f64 = 0.30;
const ITEM_RUNAWAY: f64 = 0.9;
const PLAYER: &str = "minecraft:player";
const ANIMAL_PUSH: f64 = 0.2;
const REMEMBERED: usize = 4000;

#[derive(Clone, Copy)]
pub struct Current {
    pub ahead: [f64; 2],
    pub speed: f64,
    pub top: i32,
}

// --------- which way the water of a column runs, kept per chunk ---------

type Chunk = Vec<Option<Current>>;
type Chunks = Mutex<HashMap<(i64, i32, i32), Arc<OnceLock<Chunk>>>>;

static CHUNKS: OnceLock<Chunks> = OnceLock::new();

pub fn current(x: i32, z: i32) -> Option<Current> {
    let seed = air::seed()?;
    let [column, row] = [x.div_euclid(16), z.div_euclid(16)];
    let slot = {
        let mut chunks = CHUNKS.get_or_init(Chunks::default).lock().unwrap();
        if chunks.len() > REMEMBERED {
            chunks.clear();
        }
        chunks.entry((seed, column, row)).or_default().clone()
    };
    let chunk = slot.get_or_init(|| {
        (0..256).map(|at| find(seed, column * 16 + at % 16, row * 16 + at / 16)).collect()
    });
    chunk[(z.rem_euclid(16) * 16 + x.rem_euclid(16)) as usize]
}

fn find(seed: i64, x: i32, z: i32) -> Option<Current> {
    if let Some((ahead, speed)) = river_run(seed, x, z) {
        return (speed > SLOWEST).then_some(Current { ahead, speed, top: SEA_Y });
    }
    let (ahead, speed, level) = stream_run(seed, x, z)?;
    let real = speed > SLOWEST && !dry(seed, x, z).water;
    real.then_some(Current { ahead, speed, top: SEA_Y + level.round() as i32 })
}

// --------- the water carries what is in it ---------
// --------- the top two layers push in beats: a steady push makes items speed up without end ---------

static TIME: AtomicI64 = AtomicI64::new(0);

pub fn tick() {
    TIME.fetch_add(1, Ordering::Relaxed);
}

fn beat(speed: f64) -> f64 {
    let every = (ITEM_RUNAWAY / (speed * FASTEST)).round().max(1.0);
    let rest = TIME.load(Ordering::Relaxed).rem_euclid(every as i64);
    if rest == 0 { every } else { 0.0 }
}

pub fn carry(event: &mut FluidFlowEvent<'_>) {
    if !matches!(event.fluid, "minecraft:water" | "minecraft:flowing_water") {
        return;
    }
    let BlockPos { x, y, z } = event.pos;
    if let Some(Current { ahead, speed, top }) = current(x, z)
        && (top - DEEPEST..=top).contains(&y)
    {
        let push = speed * PUSH * if y >= top - 1 { beat(speed) } else { 1.0 };
        event.flow[0] += ahead[0] * push;
        event.flow[2] += ahead[1] * push;
    }
}

// --------- beats are too weak for a swimming animal: the server carries it ---------

pub fn carry_animal(host: &mut dyn ServerHost, event: &EntityTickPostEvent<'_>) {
    let Some(animal) = host.entity(event.entity).filter(|_| event.kind != PLAYER) else {
        return;
    };
    if host.living(animal).is_none() {
        return;
    }
    let Some([x, y, z]) = animal.block_position(host) else {
        return;
    };
    let Some(Current { ahead, speed, .. }) = current(x, z).filter(|water| (water.top - DEEPEST..=water.top).contains(&y)) else {
        return;
    };
    if let Some([vx, vy, vz]) = animal.velocity(host) {
        let push = speed * FASTEST * ANIMAL_PUSH;
        animal.set_velocity(host, [vx + ahead[0] * push, vy, vz + ahead[1] * push]);
    }
}
