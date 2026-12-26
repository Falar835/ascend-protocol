use super::climate::{HOT, Climate};
use super::land::SHORE;
use super::land_shape::Land;
use super::noise::{At, random, step};

pub const FLAT: f64 = 2.0;
const POLYGON: f64 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SaltGround {
    Salt { wet: bool },
    Dirt,
    CoarseDirt,
    Sand,
    Rock,
}

pub struct SaltSpot {
    pub height: f64,
    pub water: Option<f64>,
    pub ground: SaltGround,
}

// --------- one place on the flat ---------

pub fn salt_spot(at: &At, land: &Land, climate: &Climate, height: f64) -> SaltSpot {
    let inside = inside(land, climate);
    let away_from_river = step(0.9, 1.55, height);
    let level = step(0.25, 0.6, inside) * away_from_river;
    let ground = height + (FLAT - height) * level;
    let mut spot = SaltSpot { height: ground, water: None, ground: edge(at, land, inside) };
    if inside < 0.55 || away_from_river < 0.5 {
        return spot;
    }
    let deep_inside = step(0.55, 0.9, inside) * away_from_river;
    let island = at.patch(571, 330.0, 0.85, 0.99) * deep_inside;
    if island > 0.02 {
        let rough = 0.75 + 0.5 * at.wide(572, 22.0, 3);
        spot.height += 26.0 * island * rough;
        spot.ground = SaltGround::Rock;
        return spot;
    }
    let SaltGround::Salt { .. } = spot.ground else {
        return spot;
    };
    let pool = at.wide(561, 380.0, 3) * deep_inside;
    if pool > 0.64 {
        spot.height = FLAT - 1.0;
        spot.water = Some(FLAT);
    } else {
        spot.height += rough_salt(at) * step(0.62, 0.54, pool);
    }
    spot.ground = SaltGround::Salt { wet: pool > 0.605 };
    spot
}

// --------- 0 at the edge, 1 far inside ---------

fn inside(land: &Land, climate: &Climate) -> f64 {
    let from_sea = step(SHORE + 0.002, SHORE + 0.010, land.continent);
    let coast = step(0.5, 1.0, land.salt_coast);
    let dry = 1.0 - step(0.31, 0.36, climate.rain);
    let hot = step(HOT - 0.26, HOT - 0.22, climate.warmth);
    let basin = step(0.6, 1.0, land.basin) * dry * hot;
    from_sea * coast.max(basin)
}

// --------- salt breaks up into dirt near the edge ---------

fn edge(at: &At, land: &Land, inside: f64) -> SaltGround {
    let blotch = 0.65 * at.wide(581, 58.0, 3) + 0.35 * at.wide(582, 7.0, 2);
    let bare = step(0.85, 0.97, at.wide(584, 70.0, 3));
    let streak = at.crest(583, 90.0, 3);
    let needed = 0.08 + 0.86 * blotch + 0.18 * step(0.90, 0.98, streak) + 0.6 * bare;
    if inside > needed {
        return SaltGround::Salt { wet: false };
    }
    if land.continent < SHORE + 0.004 {
        return SaltGround::Sand;
    }
    match blotch > 0.5 {
        true => SaltGround::CoarseDirt,
        false => SaltGround::Dirt,
    }
}

// --------- rough salt, hard to walk on ---------

fn rough_salt(at: &At) -> f64 {
    let zone = at.patch(591, 460.0, 0.62, 0.72);
    if zone <= 0.0 {
        return 0.0;
    }
    let spikes = at.wide(592, 3.2, 2);
    3.4 * zone * step(0.58, 0.92, spikes)
}

// --------- ridges that join into polygons ---------

pub fn ridge(seed: i64, x: i32, z: i32) -> u8 {
    let [here, right, down, corner] =
        [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)].map(|(x, z)| polygon(seed, x, z));
    let north = here != right;
    let east = right != corner;
    let south = down != corner;
    let west = here != down;
    u8::from(north) | u8::from(east) << 1 | u8::from(south) << 2 | u8::from(west) << 3
}

fn polygon(seed: i64, x: i32, z: i32) -> [i32; 2] {
    let [x, z] = [f64::from(x) / POLYGON, f64::from(z) / (POLYGON * 0.87)];
    let [column, row] = [x.round() as i32, z.round() as i32];
    let away = |id: &[i32; 2]| {
        let shift = if id[1].rem_euclid(2) == 1 { 0.5 } else { 0.0 };
        let push = |salt| (random(seed, salt, id[0], id[1]) - 0.5) * 0.45;
        let [cell_x, cell_z] = [f64::from(id[0]) + shift + push(595), f64::from(id[1]) + push(596)];
        (x - cell_x).powi(2) + (z - cell_z).powi(2)
    };
    (0..15)
        .map(|near| [column - 2 + near % 5, row - 1 + near / 5])
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .unwrap_or([column, row])
}
