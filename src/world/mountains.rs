use super::climate::{COLD, Climate, FROZEN, HOT};
use super::noise::{At, even, mix_to, step};

const LEDGE: f64 = 44.0;

// --------- blocks added on top of the land ---------

pub struct Parts {
    in_range: f64,
    alone: f64,
}

pub fn parts(at: &At, climate: &Climate, range: f64, flat: f64) -> Parts {
    let in_range = step(0.05, 0.75, range);
    let alone = lone_part(at, climate) * (1.0 - flat) * (1.0 - in_range);
    Parts { in_range, alone }
}

impl Parts {
    pub fn smooth_height(&self) -> f64 {
        95.0 * self.in_range + 50.0 * self.alone
    }
}

pub fn height(at: &At, climate: &Climate, parts: &Parts) -> f64 {
    let Parts { in_range, alone } = *parts;
    let mut height = 0.0;
    if in_range > 0.0 {
        height += (55.0 + 160.0 * peaks(at)) * in_range;
    }
    if alone > 0.0 {
        height += lone_mountain(at, climate) * alone;
    }
    cliffs(at, height)
}

// --------- sharp in some places, round in others ---------

fn peaks(at: &At) -> f64 {
    let sharp = at.patch(351, 2300.0, 0.38, 0.62);
    let ridges = at.crest(337, 720.0, 3) * 0.62 + at.crest(338, 170.0, 4) * 0.38;
    let domes = at.wide(352, 620.0, 3) * 0.8 + at.wide(353, 150.0, 3) * 0.2;
    mix_to(domes, ridges.powf(1.5), sharp)
}

fn cliffs(at: &At, height: f64) -> f64 {
    if height < 25.0 {
        return height;
    }
    let steep = at.patch(361, 520.0, 0.35, 0.60) * step(25.0, 50.0, height) * 0.85;
    if steep <= 0.0 {
        return height;
    }
    let shift = 34.0 * (at.wide(362, 210.0, 3) - 0.5);
    let level = (height + shift) / LEDGE;
    let wall = step(0.62, 0.86, level.fract());
    let ledge = (level.floor() + level.fract() * 0.25 + wall * 0.75) * LEDGE - shift;
    mix_to(height, ledge, steep)
}

// --------- single mountains away from the ranges ---------

fn lone_part(at: &At, climate: &Climate) -> f64 {
    let often = how_often(climate);
    let start = 1.0 - often * 0.62;
    step(start, start + 0.10, even(at.noise(521, 2100.0, 3))) * (1.0 - at.near_start(900.0))
}

fn how_often(climate: &Climate) -> f64 {
    let Climate { warmth, rain } = climate;
    let mild = mix_to(0.25, 0.42, step(0.42, 0.55, *rain));
    let hot_dry = mix_to(0.25, 0.12, step(0.26, 0.36, *rain));
    let hot = mix_to(hot_dry, 0.42, step(0.46, 0.56, *rain));
    let cold = mix_to(0.62, 0.45, step(FROZEN, FROZEN + 0.05, *warmth));
    let not_hot = mix_to(cold, mild, step(COLD - 0.03, COLD + 0.03, *warmth));
    mix_to(not_hot, hot, step(HOT - 0.03, HOT + 0.03, *warmth))
}

fn lone_mountain(at: &At, climate: &Climate) -> f64 {
    let hot = step(HOT - 0.04, HOT + 0.04, climate.warmth);
    let table = hot * (1.0 - step(0.26, 0.36, climate.rain));
    let towers = hot * step(0.48, 0.54, climate.rain) * (1.0 - step(0.64, 0.70, climate.rain));
    let plain = 1.0 - table - towers;
    let mut height = 0.0;
    if plain > 0.0 {
        let low = mix_to(45.0, 26.0, step(0.45, 0.55, climate.warmth) * (1.0 - hot));
        height += (low + 100.0 * peaks(at)) * plain;
    }
    if table > 0.0 {
        let top = at.patch(371, 330.0, 0.42, 0.52);
        height += (12.0 + 70.0 * top + 26.0 * at.patch(372, 210.0, 0.55, 0.63) * top) * table;
    }
    if towers > 0.0 {
        let rock = at.patch(373, 120.0, 0.52, 0.62);
        let tall = 45.0 + 65.0 * at.wide(374, 260.0, 2);
        height += (6.0 + tall * rock) * towers;
    }
    height
}
