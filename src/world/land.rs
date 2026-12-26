use super::noise::{At, random, step};

// --------- sizes in blocks, sea levels ---------

const CONTINENT: f64 = 14000.0;
const RANGE: f64 = 15000.0;
const BASIN: f64 = 5200.0;
const VOLCANO_GAP: f64 = 9000.0;
pub const DEEP: f64 = 0.40;
pub const REEF: f64 = 0.455;
pub const SHORE: f64 = 0.495;

// --------- continents, 0 deep sea to 1 far inland ---------

pub fn continent(at: &At) -> f64 {
    at.noise(21, CONTINENT, 3) + 0.03 + 0.25 * at.near_start(5600.0)
}

// --------- mountain ranges, 0 to 1 ---------

pub fn range(at: &At) -> f64 {
    let line = 1.0 - (at.noise(501, RANGE, 3) - 0.5).abs() / 0.055;
    if line <= 0.0 {
        return 0.0;
    }
    let broken = step(0.42, 0.56, at.noise(502, 17000.0, 2));
    line * broken * (1.0 - 0.95 * at.near_start(2600.0))
}

// --------- low land without a way out, 0 to 1 ---------

pub fn basin(at: &At, range: f64) -> f64 {
    step(0.60, 0.68, at.noise(511, BASIN, 2)) * (1.0 - step(0.0, 0.25, range))
}

// --------- volcano fields, above 0 inside ---------

pub struct VolcanoField {
    pub inside: f64,
    pub x: f64,
    pub z: f64,
    pub reach: f64,
    pub id: [i32; 2],
}

pub fn volcano_field(at: &At) -> Option<VolcanoField> {
    let [column, row] = [at.x, at.z].map(|place| (place / VOLCANO_GAP).round() as i32);
    let mut best: Option<VolcanoField> = None;
    for id in (0..9).map(|near| [column - 1 + near / 3, row - 1 + near % 3]) {
        let luck = |salt| random(at.seed, salt, id[0], id[1]);
        let place = |salt, cell: i32| (f64::from(cell) + (luck(salt) - 0.5) * 0.8) * VOLCANO_GAP;
        let [x, z] = [place(601, id[0]), place(602, id[1])];
        let reach = 1500.0 + 900.0 * luck(605);
        let inside = 1.0 - (at.x - x).hypot(at.z - z) / reach;
        let better = best.as_ref().is_none_or(|known| inside > known.inside);
        if inside <= 0.0 || !better || id == [0, 0] || luck(604) > 0.75 {
            continue;
        }
        let centre = At { seed: at.seed, x, z };
        if continent(&centre) > 0.515 && range(&centre) > luck(603) * 1.2 - 0.33 {
            best = Some(VolcanoField { inside, x, z, reach, id });
        }
    }
    best
}
