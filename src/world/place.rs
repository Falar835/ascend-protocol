use super::biomes::Biome::{self, *};
use super::climate::{COLD, Climate, FROZEN, HOT, rain, warmth};
use super::ice_land;
use super::land::{self, DEEP, REEF, SHORE, VolcanoField};
use super::land_shape::{Land, height};
use super::magma::Magma;
use super::noise::{At, layered, mix_to, step};
use super::rivers::{Rivers, rivers};
use super::river_bank::{Bank, river_bank};
use super::salt_flat::{SaltGround, salt_spot};
use super::stream_bed::{Bed, Face, bed};
use super::volcanoes::{VolcanoGround, volcano_spot};

const RAGGED: f64 = 900.0;

pub struct Place {
    pub biome: Biome,
    pub height: f64,
    pub warmth: f64,
    pub frozen_river: bool,
    pub water_level: f64,
    pub lava: bool,
    pub volcano: Option<VolcanoGround>,
    pub magma: Option<Magma>,
    pub salt: Option<SaltGround>,
    pub rock: f64,
    pub bridge: Option<f64>,
    pub blue_ice: bool,
    pub bank: Option<Bank>,
    pub face: Option<Face>,
}

const RUN: f64 = 10.0;
const COLDER_BY_BLOCK: f64 = 0.0018;
const SEA_Y: i32 = 62;

// --------- warmth of the air, colder higher up ---------

pub fn air_warmth(seed: i64, x: i32, y: i32, z: i32) -> f64 {
    let here = At { seed, x: f64::from(x), z: f64::from(z) };
    let at = here.moved(push(&here, 11), push(&here, 12));
    warmth(&at) - f64::from((y - SEA_Y).max(0)) * COLDER_BY_BLOCK
}

// --------- land first, then warmth and rain, then the biome ---------

pub fn place_at(seed: i64, x: i32, z: i32) -> Place {
    let (mut place, high) = without_streams(seed, x, z);
    let frozen = place.warmth < FROZEN + 0.06;
    if !frozen && !is_blocked(&place) {
        add_stream(&mut place, seed, x, z);
        if let Some(bank) = &mut place.bank {
            let damp = step(0.34, 0.52, high.rain) * step(COLD - 0.10, COLD, place.warmth);
            bank.moss = damp * (0.10 + 0.55 * bank.spray).min(0.6) * step(0.0, 0.2, bank.spray + bank.gorge * 0.03);
        }
    }
    place
}

fn add_stream(place: &mut Place, seed: i64, x: i32, z: i32) {
    let Some(Bed { height, water, bank, face }) = bed(seed, x, z, place.height) else {
        return;
    };
    if is_open_water(place) {
        if water == Some(0.0) {
            place.height = place.height.min(height);
        }
        return;
    }
    place.height = height;
    place.face = face;
    place.bank = Some(bank);
    if let Some(level) = water {
        place.biome = Freshwater;
        place.frozen_river = false;
        place.water_level = level;
    }
}

// --------- the land before any stream runs over it ---------

pub struct Dry {
    pub height: f64,
    pub mountain: f64,
    pub rain: f64,
    pub water: bool,
    pub blocked: bool,
}

pub fn dry(seed: i64, x: i32, z: i32) -> Dry {
    let (place, high) = without_streams(seed, x, z);
    Dry {
        height: place.height,
        mountain: high.mountain,
        rain: high.rain,
        water: is_open_water(&place),
        blocked: is_blocked(&place) || place.warmth < FROZEN + 0.06,
    }
}

fn is_blocked(place: &Place) -> bool {
    matches!(place.biome, PolarIce | Volcano | SaltFlat)
}

fn is_open_water(place: &Place) -> bool {
    matches!(place.biome, Freshwater | Ocean | DeepSea | CoralReef)
}

struct High {
    mountain: f64,
    rain: f64,
}

fn without_streams(seed: i64, x: i32, z: i32) -> (Place, High) {
    let here = At { seed, x: f64::from(x), z: f64::from(z) };
    let at = here.moved(push(&here, 11), push(&here, 12));
    let continent = land::continent(&at);
    let warmth = warmth(&at);
    let mut place = Place {
        biome: sea(continent, warmth),
        height: 0.0,
        warmth,
        frozen_river: false,
        water_level: 0.0,
        lava: false,
        volcano: None,
        magma: None,
        salt: None,
        rock: 0.0,
        bridge: None,
        blue_ice: false,
        bank: None,
        face: None,
    };
    let climate = Climate { warmth, rain: rain(&at, continent) };
    let range = land::range(&at);
    let basin = land::basin(&at, range);
    let volcano = land::volcano_field(&at);
    let inside = volcano.as_ref().map_or(0.0, |field| field.inside);
    let rivers = rivers(&at, climate.rain, range, inside);
    let mut land = Land {
        continent,
        range,
        basin,
        mangrove: mangrove(&at, continent, &climate),
        salt_coast: salt_coast(&at, continent, &climate, range),
        volcano: inside,
        rocky_coast: 0.0,
    };
    land.rocky_coast = rocky_coast(&at, &land);
    let ground = height(&here, &land, &climate, &rivers);
    place.height = ground.height;
    if continent >= SHORE {
        place.biome = on_land(&land, &climate, &rivers, volcano.as_ref(), place.height);
        place.frozen_river = place.biome == Freshwater && is_frozen(&here, warmth);
        if matches!(climate.warmth, FROZEN..) && inside <= 0.0
            && let Some((height, bank)) = river_bank(&here, &rivers, place.height, |x, z| {
                river_line(&here.moved(x, z), climate.rain, range)
            })
        {
            place.height = height;
            place.bank = Some(bank);
        }
        if place.biome == PolarIce {
            place.rock = ground.rock;
            place.bridge = ground.bridge;
            place.blue_ice = ice_land::blue_ice(&here, &at, &climate, ground.mountain);
        }
        if place.biome == Volcano && let Some(field) = &volcano {
            add_volcano(&mut place, &at, field, continent);
        }
        if place.biome == SaltFlat {
            let spot = salt_spot(&here, &land, &climate, place.height);
            place.height = spot.height;
            place.water_level = spot.water.unwrap_or(0.0);
            place.salt = Some(spot.ground);
        }
    }
    (place, High { mountain: ground.mountain, rain: climate.rain })
}

// --------- which way a river runs here and how fast, slower where it is wide ---------

pub fn river_run(seed: i64, x: i32, z: i32) -> Option<([f64; 2], f64)> {
    let here = At { seed, x: f64::from(x), z: f64::from(z) };
    let at = here.moved(push(&here, 11), push(&here, 12));
    let continent = land::continent(&at);
    if continent < SHORE {
        return None;
    }
    let [rain, range] = [rain(&at, continent), land::range(&at)];
    let field = land::volcano_field(&at).map_or(0.0, |field| field.inside);
    let rivers = rivers(&at, rain, range, field);
    if !rivers.inside() {
        return None;
    }
    let river = rivers.closest()?;
    let look = |x, z| river_line(&here.moved(x, z), rain, range).side(river);
    let over_x = (look(RUN, 0.0) - look(-RUN, 0.0)) / (2.0 * RUN);
    let over_z = (look(0.0, RUN) - look(0.0, -RUN)) / (2.0 * RUN);
    let steep = over_x.hypot(over_z).max(1e-7);
    let half = rivers.width(river) / steep;
    let side = (rivers.side(river).abs() / rivers.width(river)).min(1.0);
    let narrow = mix_to(0.46, 0.17, step(8.0, 70.0, half)) * (1.0 - step(130.0, 230.0, half));
    let mouth = step(SHORE, SHORE + 0.008, continent);
    Some(([-over_z / steep, over_x / steep], narrow * mouth * (1.0 - 0.6 * side * side)))
}

fn river_line(here: &At, rain: f64, range: f64) -> Rivers {
    rivers(&here.moved(push(here, 11), push(here, 12)), rain, range, 0.0)
}

fn add_volcano(place: &mut Place, at: &At, field: &VolcanoField, continent: f64) {
    let spot = volcano_spot(at, field);
    let part = step(0.0, 0.12, field.inside) * step(0.505, 0.530, continent);
    place.height = mix_to(place.height, spot.height, part);
    place.magma = spot.magma.filter(|_| part >= 1.0);
    place.volcano = Some(match spot.ground {
        VolcanoGround::Lava { .. } if part < 1.0 => VolcanoGround::Rock,
        ground => ground,
    });
    if let Some(level) = spot.lava.filter(|_| part >= 1.0) {
        place.lava = true;
        place.water_level = level;
    }
}

pub fn bent(here: &At) -> At {
    here.moved(push(here, 11), push(here, 12))
}

fn push(at: &At, salt: u64) -> f64 {
    (layered(at.seed, salt, at.x / RAGGED, at.z / RAGGED, 5) - 0.5) * RAGGED
}

fn is_frozen(at: &At, warmth: f64) -> bool {
    let ice = at.wide(422, 420.0, 2);
    warmth < 0.30 && ice > step(0.05, 0.30, warmth) * 0.55 + 0.18
}

// --------- coasts ---------

fn mangrove(at: &At, continent: f64, climate: &Climate) -> f64 {
    let near = 1.0 - step(0.510, 0.516, continent);
    let warm_wet = step(HOT, HOT + 0.02, climate.warmth) * step(0.48, 0.52, climate.rain);
    near * warm_wet * step(0.43, 0.47, at.noise(51, 4000.0, 1))
}

fn salt_coast(at: &At, continent: f64, climate: &Climate, range: f64) -> f64 {
    let near = 1.0 - step(0.516, 0.524, continent);
    let warm_dry = step(HOT, HOT + 0.02, climate.warmth) * (1.0 - step(0.40, 0.44, climate.rain));
    near * warm_dry * (1.0 - step(0.0, 0.1, range)) * step(0.48, 0.52, at.noise(531, 3800.0, 2))
}

fn rocky_coast(at: &At, land: &Land) -> f64 {
    let soft = land.mangrove.max(land.salt_coast);
    step(0.50, 0.54, at.noise(541, 2600.0, 2)) * (1.0 - soft)
}

// --------- biome ---------

fn sea(continent: f64, warmth: f64) -> Biome {
    match continent {
        ..DEEP => DeepSea,
        _ if warmth < FROZEN => PolarIce,
        REEF.. if warmth > 0.66 => CoralReef,
        _ => Ocean,
    }
}

fn on_land(
    land: &Land,
    climate: &Climate,
    rivers: &Rivers,
    volcano: Option<&VolcanoField>,
    height: f64,
) -> Biome {
    if rivers.inside() {
        return Freshwater;
    }
    if volcano.is_some() && land.continent > 0.505 {
        return Volcano;
    }
    match climate.warmth {
        ..FROZEN => PolarIce,
        _ if land.salt_coast > 0.5 => SaltFlat,
        _ if land.mangrove > 0.5 => Mangrove,
        _ if land.continent < 0.502 && land.rocky_coast < 0.5 => Coast,
        _ if land.range > 0.32 => Alpine,
        _ if land.basin > 0.6 => in_basin(climate),
        _ => by_climate(climate, height),
    }
}

fn in_basin(climate: &Climate) -> Biome {
    match (climate.warmth, climate.rain) {
        (..COLD, ..0.36) => ColdDesert,
        (..COLD, _) => Tundra,
        (_, ..0.36) => SaltFlat,
        (_, 0.50..) => Wetland,
        (..HOT, _) => Grassland,
        _ => Savanna,
    }
}

fn by_climate(climate: &Climate, height: f64) -> Biome {
    let warmth = climate.warmth - (height - 60.0).max(0.0) * 0.0004;
    match (warmth, climate.rain) {
        (..COLD, ..0.36) => ColdDesert,
        (..0.25, _) => Tundra,
        (..COLD, ..0.46) => Tundra,
        (..COLD, _) => Taiga,
        (..HOT, ..0.36) => Grassland,
        (0.50..HOT, ..0.52) => Chaparral,
        (..HOT, ..0.52) => Grassland,
        (..HOT, _) => TemperateForest,
        (_, ..0.32) => Desert,
        (_, ..0.52) => Savanna,
        (_, ..0.68) => TropicalDryForest,
        _ => Rainforest,
    }
}
