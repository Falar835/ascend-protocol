use super::noise::{At, mix_to, random, step};
use super::river_bank::Bank;
use super::streams::{GAP, Near, Point, Pond, Stream, near, wobble};
use std::sync::Arc;

const FAR: f64 = 26.0;
const LEDGE: f64 = 4.0;
const STEEP: f64 = 8.0;
pub const HOLLOW_SIDE: f64 = 2.5;
const OPEN_MIDDLE: f64 = 0.5;
const DAM_WIDTH: f64 = 2.5;
const DAM_HEIGHT: f64 = 6.0;

pub struct Bed {
    pub height: f64,
    pub water: Option<f64>,
    pub bank: Bank,
    pub face: Option<Face>,
}

// --------- the wall behind falling water ---------

#[derive(Clone, Copy)]
pub struct Face {
    pub back: f64,
    pub away: f64,
    pub foot: f64,
    pub top: f64,
    pub roof: f64,
}

struct Spot {
    away: f64,
    along: f64,
    half: f64,
    level: f64,
    deep: f64,
    spray: f64,
    pond: bool,
}

// --------- the closest place on any stream ---------

pub fn bed(seed: i64, x: i32, z: i32, height: f64) -> Option<Bed> {
    let real = At { seed, x: f64::from(x), z: f64::from(z) };
    let (spot, stream) = closest(&real)?;
    (spot.away < FAR).then(|| cut(&real, &spot, &stream, height))
}

fn closest(real: &At) -> Option<(Spot, Arc<Stream>)> {
    let streams = near(real.seed, real.x as i32, real.z as i32);
    if streams.is_empty() {
        return None;
    }
    let at = wobble(real);
    let spots = streams.iter().filter_map(|near| Some((spot(near, &at)?, near)));
    let (spot, near) = spots.min_by(|(a, _), (b, _)| a.away.total_cmp(&b.away))?;
    Some((spot, near.stream.clone()))
}

// --------- which way the stream runs here, how fast, and its level ---------

pub fn stream_run(seed: i64, x: i32, z: i32) -> Option<([f64; 2], f64, f64)> {
    let real = At { seed, x: f64::from(x), z: f64::from(z) };
    let (spot, stream) = closest(&real)?;
    if spot.away >= 0.0 || spot.pond {
        return None;
    }
    let points = &stream.points;
    let point = |at: f64| &points[(at.max(0.0) as usize).min(points.len() - 1)];
    let [before, after] = [point(spot.along - 2.0), point(spot.along + 2.0)];
    let [dx, dz] = [after.x - before.x, after.z - before.z];
    let bent = |x: f64, z: f64| {
        let [a, b] = [wobble(&real.moved(-x, -z)), wobble(&real.moved(x, z))];
        [(b.x - a.x) / 2.0, (b.z - a.z) / 2.0]
    };
    let [[xx, xz], [zx, zz]] = [bent(1.0, 0.0), bent(0.0, 1.0)];
    let turn = xx * zz - xz * zx;
    let [ahead_x, ahead_z] = match turn > 0.15 {
        true => [(dx * zz - dz * zx) / turn, (dz * xx - dx * xz) / turn],
        false => [dx, dz],
    };
    let long = ahead_x.hypot(ahead_z).max(0.01);
    let drop = point(spot.along - STEEP).level - point(spot.along + STEEP).level;
    let slope = drop / (2.0 * STEEP * GAP);
    let side = (1.0 + spot.away / spot.half).clamp(0.0, 1.0);
    let speed = (0.26 + 1.5 * slope + 0.40 * spot.spray).min(1.0) * (1.0 - 0.5 * side * side);
    Some(([ahead_x / long, ahead_z / long], speed, spot.level))
}

fn spot(near: &Near, at: &At) -> Option<Spot> {
    let points = &near.stream.points;
    let far = |point: &Point| (point.x - at.x).powi(2) + (point.z - at.z).powi(2);
    let closest = (near.first..=near.last).min_by(|a, b| far(&points[*a]).total_cmp(&far(&points[*b])))?;
    let [before, after] = [closest.saturating_sub(1), (closest + 1).min(points.len() - 1)];
    let [dx, dz] = [points[after].x - points[before].x, points[after].z - points[before].z];
    let long = dx.hypot(dz).max(0.01);
    let ahead = ((at.x - points[closest].x) * dx + (at.z - points[closest].z) * dz) / long;
    let middle = ((at.x - points[closest].x) * dz - (at.z - points[closest].z) * dx).abs() / long;
    let distance = middle.hypot((ahead.abs() - GAP).max(0.0));
    let along = closest as f64 + ahead / GAP;
    let late = (along - 0.22 * (distance - 1.0).clamp(0.0, 12.0)).max(0.0);
    let point = points[(late as usize).min(points.len() - 1)];
    let mut spot = Spot {
        away: distance - point.half,
        along: late,
        half: point.half,
        level: point.level,
        deep: point.deep,
        spray: point.spray,
        pond: false,
    };
    let spring = Some(near.stream.spring).filter(|_| closest < 24);
    let lake = near.stream.lake.filter(|_| closest + 24 > points.len());
    for (pond, is_spring) in spring.map(|pond| (pond, true)).into_iter().chain(lake.map(|pond| (pond, false))) {
        spot.join(&pond, at, is_spring);
    }
    Some(spot)
}

impl Spot {
    fn join(&mut self, pond: &Pond, at: &At, is_spring: bool) {
        let away = (pond.x - at.x).hypot(pond.z - at.z) - pond.radius;
        let own = if is_spring { self.level >= pond.level } else { self.level <= pond.level };
        if away < self.away && (own || away < 0.0) {
            *self = Spot { away, half: pond.radius, level: pond.level, deep: 1.0 + pond.radius * 0.3, spray: 0.0, along: self.along, pond: true };
        }
    }
}

// --------- bed, banks, the cliff of a fall and the hollow behind its water ---------

fn cut(at: &At, spot: &Spot, stream: &Stream, height: f64) -> Bed {
    let Spot { away, level, spray, .. } = *spot;
    let fall = stream.falls.iter().find(|fall| {
        let before = fall.at as f64 - spot.along;
        before > 0.0 && before < 2.6
    });
    let beach = step(0.45, 0.60, at.wide(5541, 34.0, 2));
    let gorge = (height - level - 1.0).max(0.0);
    let bank = Bank { away, beach, gorge, spray, stone: false, moss: 0.0 };
    let face = fall.map(|fall| {
        let tall = fall.top - fall.foot;
        let part = 0.35 + 0.3 * at.wide(5542, 5.0, 2);
        let behind = tall >= 7.0 && away < HOLLOW_SIDE;
        let roof = if behind { fall.foot + tall * part } else { fall.foot };
        Face { back: (fall.at as f64 - spot.along) * GAP, away, foot: fall.foot, top: fall.top, roof }
    });
    let rock = boulder(at, spot, fall.is_some());
    if let Some(tall) = rock {
        return Bed { height: (level + tall).round(), water: None, bank: Bank { stone: true, ..bank }, face };
    }
    if away < 0.0 {
        let side = (1.0 + away / spot.half).clamp(0.0, 1.0);
        let bed = level - 0.7 - spot.deep * (1.0 - side * side);
        return Bed { height: bed, water: Some(level), bank, face };
    }
    let low = level + 0.6 + away * mix_to(0.9, 0.22, beach);
    let wide = mix_to(0.6, 4.0, beach * (1.0 - 0.6 * step(2.0, 9.0, gorge)));
    let climb = (away - wide).max(0.0);
    let ledges = LEDGE * (0.6 + 0.8 * at.wide(5543, 23.0, 2));
    let slope = climb * mix_to(1.0, 2.6, step(2.0, 10.0, gorge));
    let shelf = (slope / ledges).floor() * ledges + ledges * step(0.45, 0.85, (slope / ledges).fract());
    let wall = low.min(level + 0.6 + 0.3 * wide) + mix_to(slope, shelf, step(3.0, 9.0, gorge));
    let dam = level + 1.0 - (away - 2.0).max(0.0) * 1.2;
    let needed = away < DAM_WIDTH || dam - height < DAM_HEIGHT;
    let dam = if needed { dam } else { f64::MIN };
    Bed { height: height.min(wall).max(dam), water: None, bank, face }
}

// --------- rocks stand at a brink and in the pool below, the middle stays open ---------

fn boulder(at: &At, spot: &Spot, brink: bool) -> Option<f64> {
    let often = if brink { 0.35 } else { 0.05 + 0.40 * spot.spray };
    let near = spot.away > -OPEN_MIDDLE * spot.half && spot.away < if brink { 0.0 } else { 3.5 };
    let size = 4.0;
    let [cell_x, cell_z] = [at.x, at.z].map(|place| (place / size).floor() as i32);
    if !near || spot.spray <= 0.0 && spot.half > 5.0 || random(at.seed, 5545, cell_x, cell_z) > often {
        return None;
    }
    let middle = |cell: i32, salt| (f64::from(cell) + 0.3 + 0.4 * random(at.seed, salt, cell_x, cell_z)) * size;
    let away = (at.x - middle(cell_x, 5546)).hypot(at.z - middle(cell_z, 5547));
    let radius = 0.7 + 1.2 * random(at.seed, 5548, cell_x, cell_z);
    (away < radius).then(|| if brink { 1.0 } else { 1.0 + ((radius - away) * 0.9).floor() })
}
