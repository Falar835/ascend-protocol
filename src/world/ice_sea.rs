use super::noise::{At, mix_to, random, step};

const FLOE: f64 = 54.0;
const SMALL_FLOE: f64 = 10.0;
const BERG_GAP: f64 = 230.0;
const SHELF_DEPTH: f64 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IceKind {
    Shelf,
    Floe,
    Ridge,
    Thin,
    Berg,
}

#[derive(Clone, Copy)]
pub struct SeaIce {
    pub kind: IceKind,
    pub above: i32,
    pub below: i32,
}

// --------- one place on the sea, depth in blocks ---------

pub fn sea_ice(seed: i64, x: i32, z: i32, warmth: f64, depth: f64) -> Option<SeaIce> {
    let at = At { seed, x: f64::from(x), z: f64::from(z) };
    iceberg(&at, warmth, depth).or_else(|| shelf(&at, warmth, depth)).or_else(|| pack(&at, warmth))
}

// --------- thick ice still joined to the land ---------

fn shelf(at: &At, warmth: f64, depth: f64) -> Option<SeaIce> {
    let reach = SHELF_DEPTH + 7.0 * (at.wide(651, 150.0, 4) - 0.5);
    if warmth > 0.140 || depth > reach {
        return None;
    }
    let above = 2 + (at.noise(403, 60.0, 3) * 4.0) as i32;
    Some(SeaIce { kind: IceKind::Shelf, above, below: 40 })
}

// --------- floating plates with open water between them ---------

fn pack(at: &At, warmth: f64) -> Option<SeaIce> {
    if warmth > 0.190 {
        return None;
    }
    let bent = at.moved(7.0 * at.noise(652, 15.0, 2), 7.0 * at.noise(653, 15.0, 2));
    let edge = 0.130 + 0.022 * (at.noise(654, 240.0, 3) - 0.5);
    if warmth > edge {
        return small_plate(&bent, step(0.190, edge, warmth));
    }
    let cell = cell(&bent, 655, FLOE);
    let gap = 0.5 + 8.0 * at.patch(656, 260.0, 0.56, 0.82);
    if cell.edge < gap {
        return (gap < 1.0 || cell.edge > gap - 1.6).then_some(plate(IceKind::Thin));
    }
    let pushed = gap < 1.0 && random(at.seed, 657, cell.id[0] + cell.rival[0], cell.id[1] + cell.rival[1]) < 0.42;
    if pushed && cell.edge < 4.0 {
        return Some(ridge(at, cell.edge));
    }
    Some(plate(IceKind::Floe))
}

fn plate(kind: IceKind) -> SeaIce {
    SeaIce { kind, above: 0, below: if kind == IceKind::Floe { 1 } else { 0 } }
}

fn small_plate(at: &At, cover: f64) -> Option<SeaIce> {
    let cell = cell(at, 658, SMALL_FLOE);
    let there = random(at.seed, 659, cell.id[0], cell.id[1]) < 0.12 + 0.85 * cover;
    let round = SMALL_FLOE * mix_to(0.34, 0.62, cover);
    let solid = random(at.seed, 660, cell.id[0], cell.id[1]) < cover * 1.3 - 0.55;
    let kind = if solid { IceKind::Floe } else { IceKind::Thin };
    (there && cell.edge > 0.7 && cell.away < round).then_some(plate(kind))
}

// --------- plates pushed together, 4 times deeper than high ---------

fn ridge(at: &At, edge: f64) -> SeaIce {
    let tall = 1.2 + 3.4 * at.wide(661, 26.0, 2);
    let rough = 0.45 + 0.75 * random(at.seed, 662, at.x as i32, at.z as i32);
    let above = (tall * (1.0 - edge / 4.6) * rough).round().clamp(0.0, 4.0) as i32;
    let below = (tall * 4.0 * (1.0 - edge / 5.0)).round() as i32;
    SeaIce { kind: IceKind::Ridge, above, below: below.max(1) }
}

// --------- icebergs, 9 parts of 10 under water ---------

fn iceberg(at: &At, warmth: f64, depth: f64) -> Option<SeaIce> {
    if !(0.02..0.26).contains(&warmth) || depth < 14.0 {
        return None;
    }
    let cell = cell(at, 671, BERG_GAP);
    let luck = |salt| random(at.seed, salt, cell.id[0], cell.id[1]);
    if luck(672) > 0.26 {
        return None;
    }
    let flat = luck(674) < 0.45;
    let [bend, size] = if flat { [1.5, 58.0] } else { [0.8, 20.0] };
    let away = cell.away * (1.0 + bend * (at.noise(673, size, 3) - 0.5));
    let radius = if flat { 32.0 + 42.0 * luck(675) } else { 13.0 + 15.0 * luck(675) };
    let draft = depth.min(if flat { 58.0 } else { 26.0 + 28.0 * luck(676) });
    if flat {
        let below = draft * (1.0 - 0.25 * (away / radius).powi(4));
        let above = (draft / 7.0).round() as i32;
        return (away < radius).then_some(SeaIce { kind: IceKind::Berg, above, below: below as i32 });
    }
    let part = away / radius;
    if part > 1.0 {
        return None;
    }
    let below = draft * (1.0 - part.powi(3));
    let top = 1.0 - part / 0.72;
    if top <= 0.0 {
        return (below > 3.0).then_some(SeaIce { kind: IceKind::Berg, above: -2, below: below as i32 });
    }
    let spires = 0.45 + 1.1 * at.crest(677, 21.0, 2);
    let above = draft * 0.5 * top.powf(1.2) * spires;
    Some(SeaIce { kind: IceKind::Berg, above: above.min(draft * 0.5) as i32, below: below as i32 })
}

// --------- plates split like dried mud ---------

struct Cell {
    id: [i32; 2],
    rival: [i32; 2],
    away: f64,
    edge: f64,
}

fn cell(at: &At, salt: u64, size: f64) -> Cell {
    let [column, row] = [at.x, at.z].map(|place| (place / size).round() as i32);
    let middle = |id: [i32; 2]| {
        let push = |salt| (random(at.seed, salt, id[0], id[1]) - 0.5) * 0.7;
        [(f64::from(id[0]) + push(salt)) * size, (f64::from(id[1]) + push(salt + 5000)) * size]
    };
    let near: [([i32; 2], [f64; 2]); 25] = std::array::from_fn(|number| {
        let id = [column - 2 + number as i32 / 5, row - 2 + number as i32 % 5];
        (id, middle(id))
    });
    let away = |[x, z]: [f64; 2]| (at.x - x).hypot(at.z - z);
    let own = near.iter().fold(near[0], |best, next| if away(next.1) < away(best.1) { *next } else { best });
    let mut found = Cell { id: own.0, rival: own.0, away: away(own.1), edge: f64::MAX };
    for (id, place) in near.into_iter().filter(|(id, _)| *id != own.0) {
        let apart = (place[0] - own.1[0]).hypot(place[1] - own.1[1]).max(0.01);
        let edge = (away(place).powi(2) - found.away.powi(2)) / (2.0 * apart);
        if edge < found.edge {
            found.edge = edge;
            found.rival = id;
        }
    }
    found
}
