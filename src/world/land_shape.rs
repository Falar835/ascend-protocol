use super::climate::{COLD, Climate, FROZEN, HOT};
use super::ice_land;
use super::land::{DEEP, REEF, SHORE};
use super::mountains;
use super::noise::{At, layered, mix_to, step};
use super::rivers::Rivers;

const COAST_TOP: f64 = 3.0;
const SEA_FLOOR: [(f64, f64); 8] = [
    (0.0, 57.0),
    (0.385, 54.0),
    (DEEP, 40.0),
    (0.42, 31.0),
    (REEF, 16.0),
    (0.475, 10.0),
    (0.49, 5.0),
    (SHORE, 0.0),
];

pub struct Land {
    pub continent: f64,
    pub range: f64,
    pub basin: f64,
    pub mangrove: f64,
    pub salt_coast: f64,
    pub volcano: f64,
    pub rocky_coast: f64,
}

pub struct Ground {
    pub height: f64,
    pub mountain: f64,
    pub rock: f64,
    pub bridge: Option<f64>,
}

impl Ground {
    fn plain(height: f64) -> Self {
        Self { height, mountain: 0.0, rock: 0.0, bridge: None }
    }
}

// --------- blocks above the water, minus when under it ---------

pub fn height(at: &At, land: &Land, climate: &Climate, rivers: &Rivers) -> Ground {
    if land.continent < SHORE {
        return Ground::plain(-sea_depth(at, land.continent));
    }
    let flat = land.basin.max(land.mangrove).max(land.salt_coast);
    let hills = hills(at, climate);
    let low = mix_to(hills, basin_floor(at, climate), land.basin);
    let calm = 1.0 - step(0.0, 0.12, land.volcano);
    let parts = mountains::parts(at, climate, land.range, flat);
    let mountains = mountains::height(at, climate, &parts);
    let ground = low * mix_to(0.6, 1.0, calm) + mountains * calm;
    let beach = step(SHORE, 0.502, land.continent) * COAST_TOP;
    let cliff = step(SHORE, SHORE + 0.0008, land.continent) * (9.0 + 32.0 * at.wide(542, 260.0, 4));
    let shore = mix_to(beach, cliff, land.rocky_coast);
    let ground = mix_to(ground, ground.max(shore * 0.8), land.rocky_coast);
    let inland = step(0.500, 0.535, land.continent);
    let mut height = mix_to(shore, ground, inland);
    height = mix_to(height, 1.6, land.salt_coast);
    let channels = 1.4 - 3.4 * at.patch(301, 45.0, 0.5, 0.62);
    height = mix_to(height, channels, land.mangrove);
    let mountain = parts.smooth_height() * inland * step(0.9, 1.0, calm);
    let rock = ice_land::rock_top(at, climate, mountain) * (1.0 - rivers.nearness(height));
    if rock > 0.0 {
        height += ice_land::rock_height(at, rock);
    }
    let mut ground = Ground::plain(rivers.carve(height));
    ground.mountain = mountain;
    ground.rock = rock;
    if rock > 0.0 || rivers.nearness(height) > 0.3 {
        return ground;
    }
    if let Some(crack) = ice_land::crack(at, climate, ground.height, mountain, land.continent) {
        ground.bridge = Some(ground.height).filter(|_| crack.bridged);
        ground.height -= crack.deep;
    }
    ground
}

fn sea_depth(at: &At, land: f64) -> f64 {
    let next = SEA_FLOOR.iter().position(|(level, _)| *level > land).unwrap_or(1).max(1);
    let [(from, deep), (to, shallow)] = [SEA_FLOOR[next - 1], SEA_FLOOR[next]];
    let depth = mix_to(deep, shallow, (land - from) / (to - from));
    let bumps = (at.wide(302, 120.0, 3) - 0.5) * (depth * 0.3).min(7.0);
    (depth + bumps).clamp(0.0, 60.0)
}

// --------- low land ---------

fn hills(at: &At, climate: &Climate) -> f64 {
    let Climate { warmth, rain } = climate;
    let hot = step(HOT - 0.04, HOT + 0.04, *warmth);
    let desert = hot * (1.0 - step(0.26, 0.36, *rain));
    let frozen = 1.0 - step(FROZEN - 0.02, FROZEN + 0.03, *warmth);
    let tall = mix_to(9.0, 30.0, step(0.30, 0.62, *rain));
    let tall = mix_to(tall, 30.0, frozen);
    let start = mix_to(3.0, 16.0, frozen);
    let shape = mix_to(at.wide(317, 190.0, 4), at.wide(321, 420.0, 4), frozen);
    let bumps = 2.4 * (at.wide(341, 26.0, 2) - 0.5) * (1.0 - 0.6 * frozen);
    let mut height = start + tall * shape + bumps;
    if desert > 0.0 {
        height = mix_to(height, dunes(at), desert);
    }
    let savanna = hot * step(0.30, 0.36, *rain) * (1.0 - step(0.46, 0.52, *rain));
    height + 20.0 * savanna * at.patch(332, 170.0, 0.80, 0.90)
}

fn dunes(at: &At) -> f64 {
    let along = layered(at.seed, 334, at.x / 70.0, at.z / 260.0, 2);
    let crest = 1.0 - (2.0 * along - 1.0).abs();
    5.0 + 8.0 * at.wide(333, 700.0, 2) + 12.0 * crest * crest
}

fn basin_floor(at: &At, climate: &Climate) -> f64 {
    let wet = step(0.36, 0.50, climate.rain);
    let pools = 4.0 * at.patch(312, 55.0, 0.56, 0.68);
    let marsh = 1.2 + 2.6 * at.wide(311, 260.0, 3) - pools;
    let cold = 1.0 - step(COLD - 0.03, COLD + 0.03, climate.warmth);
    mix_to(1.6, marsh, wet.max(0.6 * cold))
}
