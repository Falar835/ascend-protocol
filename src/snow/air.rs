use crate::world::noise::random;
use crate::world::place::air_warmth;
use std::sync::atomic::{AtomicI64, Ordering};

const UNKNOWN: i64 = i64::MIN;
const SPELL_TICKS: i64 = 12000;
const STORM_CHANCE: f64 = 0.2;
const SNOW_CHANCE: [(f64, f64); 5] =
    [(0.16, 1.0), (0.25, 0.85), (0.36, 0.60), (0.50, 0.10), (0.62, 0.0)];
const LEAST: [(f64, f64); 4] = [(0.16, 4.0), (0.25, 1.5), (0.36, 0.0), (0.62, 0.0)];
const MOST: [(f64, f64); 5] = [(0.16, 8.0), (0.25, 6.0), (0.36, 4.0), (0.50, 2.0), (0.60, 0.0)];

static SEED: AtomicI64 = AtomicI64::new(UNKNOWN);

// --------- the world's seed, shared with the screen ---------

pub fn remember_seed(seed: Option<i64>) {
    SEED.store(seed.unwrap_or(UNKNOWN), Ordering::Relaxed);
}

pub fn seed() -> Option<i64> {
    Some(SEED.load(Ordering::Relaxed)).filter(|seed| *seed != UNKNOWN)
}

// --------- rain or snow ---------

pub fn is_snowing(seed: i64, warmth: f64, time: i64) -> bool {
    random(seed, 901, spell(time), 0) < on_line(&SNOW_CHANCE, warmth)
}

pub fn is_storm(seed: i64, time: i64) -> bool {
    random(seed, 902, spell(time), 0) < STORM_CHANCE
}

fn spell(time: i64) -> i32 {
    time.div_euclid(SPELL_TICKS) as i32
}

// --------- layers of snow a place keeps ---------

pub struct Depth {
    pub least: f64,
    pub most: f64,
}

pub fn depth(warmth: f64) -> Depth {
    Depth { least: on_line(&LEAST, warmth), most: on_line(&MOST, warmth) }
}

pub fn warmth_at(seed: i64, [x, y, z]: [i32; 3]) -> f64 {
    air_warmth(seed, x, y, z)
}

fn on_line(line: &[(f64, f64)], at: f64) -> f64 {
    let Some(next) = line.iter().position(|(point, _)| *point > at) else {
        return line[line.len() - 1].1;
    };
    if next == 0 {
        return line[0].1;
    }
    let [(from, low), (to, high)] = [line[next - 1], line[next]];
    low + (high - low) * (at - from) / (to - from)
}
