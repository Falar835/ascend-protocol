use super::climate::{Climate, FROZEN};
use super::land::range;
use super::mountains;
use super::noise::{At, layered, mix_to, step};

const CRACK_LINES: f64 = 7.0;
const CRACK_BEND: f64 = 190.0;
const WIND_SHADOW: [f64; 5] = [14.0, 26.0, 38.0, 50.0, 62.0];
const MOUNTAIN_SHADOW: f64 = 200.0;

// --------- cracks near mountains and the coast, some under a snow bridge ---------

pub struct Crack {
    pub deep: f64,
    pub bridged: bool,
}

pub fn crack(at: &At, climate: &Climate, height: f64, mountain: f64, continent: f64) -> Option<Crack> {
    if climate.warmth > FROZEN - 0.02 || !(12.0..80.0).contains(&height) {
        return None;
    }
    let flank = step(3.0, 10.0, mountain) * (1.0 - step(45.0, 70.0, mountain));
    let coast = 1.0 - step(0.522, 0.534, continent);
    let zone = flank.max(coast) * at.patch(382, 260.0, 0.50, 0.62);
    if zone <= 0.05 {
        return None;
    }
    let field = |x: f64, z: f64| at.moved(x, z).noise(381, CRACK_BEND, 1) * CRACK_LINES;
    let here = field(0.0, 0.0);
    let steepness = (field(1.0, 0.0) - here).hypot(field(0.0, 1.0) - here).max(0.012);
    let away = (here.fract() - 0.5).abs() / steepness;
    let length = step(0.42, 0.66, at.wide(383, 55.0, 2));
    let half_width = 2.4 * zone * length;
    if half_width < 0.5 || away > half_width {
        return None;
    }
    let deep = (height - 4.0).min(26.0) * step(0.0, 0.35, 1.0 - away / half_width).max(0.6);
    let bridged = half_width < 1.0 || at.wide(384, 24.0, 2) > 0.42;
    Some(Crack { deep, bridged })
}

// --------- rock tops standing out of the ice ---------

pub fn rock_top(at: &At, climate: &Climate, mountain: f64) -> f64 {
    if climate.warmth > FROZEN - 0.01 {
        return 0.0;
    }
    let flank = step(3.0, 12.0, mountain) * (1.0 - step(50.0, 75.0, mountain));
    if flank <= 0.0 { 0.0 } else { flank * rock_shape(at) }
}

fn rock_shape(at: &At) -> f64 {
    at.patch(611, 115.0, 0.72, 1.0)
}

pub fn rock_height(at: &At, rock: f64) -> f64 {
    let bare = step(0.42, 1.0, rock);
    3.0 * step(0.0, 0.40, rock) * at.wide(613, 7.0, 2) + 34.0 * bare * (0.65 + 0.7 * at.wide(612, 20.0, 3))
}

// --------- blue ice behind mountains and rock tops, the wind takes the snow ---------

pub fn blue_ice(here: &At, at: &At, climate: &Climate, mountain: f64) -> bool {
    if climate.warmth > FROZEN - 0.02 || mountain > 60.0 {
        return false;
    }
    let near = step(3.0, 12.0, mountain);
    let rock = WIND_SHADOW.map(|away| rock_shape(&here.moved(-away, 0.0)));
    let behind_rock = near * step(0.42, 1.0, rock.into_iter().fold(0.0, f64::max));
    let upwind = [here, at].map(|place| place.moved(-MOUNTAIN_SHADOW, 0.0));
    let parts = mountains::parts(&upwind[0], climate, range(&upwind[1]), 0.0);
    let drop = step(18.0, 45.0, parts.smooth_height() - mountain);
    let shadow = behind_rock.max(drop * here.patch(621, 240.0, 0.66, 0.84));
    shadow > 0.30 + 0.6 * layered(here.seed, 622, here.x / 46.0, here.z / 15.0, 3)
}

// --------- edge of the ice: gravel, then patches of snow, then all snow ---------

pub fn is_windswept(seed: i64, x: i32, z: i32, warmth: f64) -> bool {
    if !(0.126..0.196).contains(&warmth) {
        return false;
    }
    let snow = step(0.156, 0.126, warmth).max(step(0.176, 0.196, warmth));
    let at = At { seed, x: f64::from(x), z: f64::from(z) };
    let patches = 0.6 * at.wide(631, 48.0, 3) + 0.4 * at.wide(632, 11.0, 2);
    patches > mix_to(0.36, 0.95, snow)
}

pub fn ice_depth(warmth: f64) -> i32 {
    (26.0 * step(FROZEN, 0.115, warmth)) as i32
}

// --------- snow ridges along the wind, 0 low to 1 crest ---------

pub fn wind_ridges(seed: i64, x: i32, z: i32) -> Option<f64> {
    let at = At { seed, x: f64::from(x), z: f64::from(z) };
    if at.wide(641, 340.0, 2) < 0.40 {
        return None;
    }
    let bend = 5.0 * at.noise(642, 60.0, 2);
    let line = layered(seed, 643, at.x / 26.0, (at.z + bend) / 4.5, 2);
    Some((1.0 - (2.0 * line - 1.0).abs() * 1.9).clamp(0.0, 1.0))
}
