use super::land::{SHORE, range};
use super::noise::{At, even, mix_to, step};

const WARMTH_SIZE: f64 = 24000.0;
const RAIN_SIZE: f64 = 15000.0;
const START_REACH: f64 = 3500.0;
const WIND_FROM: [f64; 3] = [900.0, 1900.0, 3000.0];

pub struct Climate {
    pub warmth: f64,
    pub rain: f64,
}

// --------- 0 to 1: frozen, cold, mild, hot ---------

pub const FROZEN: f64 = 0.16;
pub const COLD: f64 = 0.36;
pub const HOT: f64 = 0.62;

pub fn warmth(at: &At) -> f64 {
    let warmth = even(at.noise(31, WARMTH_SIZE, 2));
    mix_to(warmth, 0.5, at.near_start(START_REACH))
}

// --------- 0 to 1: dry to wet ---------

pub fn rain(at: &At, continent: f64) -> f64 {
    let from_sea = 0.16 * (1.0 - step(SHORE, 0.56, continent));
    let mountains = WIND_FROM.map(|away| range(&at.moved(-away, 0.0)));
    let blocked = 0.34 * mountains.into_iter().fold(0.0, f64::max);
    let rain = even(at.noise(41, RAIN_SIZE, 2)) + from_sea - blocked;
    mix_to(rain, 0.62, at.near_start(START_REACH)).clamp(0.0, 1.0)
}
