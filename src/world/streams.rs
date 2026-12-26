use super::noise::{At, mix_to, random, step};
use super::place::{Dry, dry};
use super::stream_levels::{Fall, levels};
use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

const CELL: i32 = 700;
const REACH: i32 = 1300;
const GRID: i32 = 10;
const MOST_NODES: usize = 4500;
const TRIES: i32 = 14;
const LEAST_DROP: f64 = 18.0;
const DEEPEST_CUT: f64 = 14.0;
const APART: f64 = 70.0;
const TILE: i32 = 32;
const AROUND: f64 = 44.0;
const REMEMBERED: usize = 6000;
pub const GAP: f64 = 2.0;

#[derive(Clone, Copy)]
pub struct Pond {
    pub x: f64,
    pub z: f64,
    pub radius: f64,
    pub level: f64,
}

#[derive(Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub z: f64,
    pub level: f64,
    pub half: f64,
    pub deep: f64,
    pub spray: f64,
}

pub struct Stream {
    pub points: Vec<Point>,
    pub falls: Vec<Fall>,
    pub spring: Pond,
    pub lake: Option<Pond>,
    luck: f64,
    from: [f64; 2],
    to: [f64; 2],
}

// --------- every cell of the map may hold one spring ---------

type Key = (i64, i32, i32);
type Found = Option<Arc<Stream>>;
type Cells = Mutex<HashMap<Key, Arc<OnceLock<Found>>>>;

static TRACED: OnceLock<Cells> = OnceLock::new();
static KEPT: OnceLock<Cells> = OnceLock::new();

fn once(cells: &OnceLock<Cells>, key: Key, make: impl FnOnce() -> Found) -> Found {
    let slot = {
        let mut cells = cells.get_or_init(Cells::default).lock().unwrap();
        if cells.len() > REMEMBERED {
            cells.clear();
        }
        cells.entry(key).or_default().clone()
    };
    slot.get_or_init(make).clone()
}

fn traced((seed, column, row): Key) -> Found {
    once(&TRACED, (seed, column, row), || trace(seed, column, row).map(Arc::new))
}

// --------- two streams in one valley: only one stays ---------

fn kept((seed, column, row): Key) -> Found {
    let stream = traced((seed, column, row))?;
    once(&KEPT, (seed, column, row), || {
        let reach = 2 * REACH / CELL + 1;
        let around = (-reach..=reach).flat_map(|x| (-reach..=reach).map(move |z| (x, z)));
        let crowded = around
            .filter(|away| *away != (0, 0))
            .filter_map(|(x, z)| traced((seed, column + x, row + z)))
            .any(|other| other.luck > stream.luck && other.is_close(&stream));
        (!crowded).then_some(stream)
    })
}

impl Stream {
    fn touches(&self, from: [f64; 2], to: [f64; 2], away: f64) -> bool {
        (0..2).all(|axis| self.from[axis] - away < to[axis] && self.to[axis] + away > from[axis])
    }

    fn is_close(&self, other: &Stream) -> bool {
        let near = |a: &Point, b: &Point| (a.x - b.x).hypot(a.z - b.z) < APART;
        self.touches(other.from, other.to, APART)
            && self.points.iter().step_by(8).any(|a| other.points.iter().step_by(8).any(|b| near(a, b)))
    }
}

// --------- streams beside a place ---------

pub struct Near {
    pub stream: Arc<Stream>,
    pub first: usize,
    pub last: usize,
}

type Tiles = HashMap<Key, Rc<Vec<Near>>>;

thread_local! {
    static TILES: RefCell<Tiles> = RefCell::default();
}

pub fn near(seed: i64, x: i32, z: i32) -> Rc<Vec<Near>> {
    let key = (seed, x.div_euclid(TILE), z.div_euclid(TILE));
    if let Some(known) = TILES.with_borrow(|tiles| tiles.get(&key).cloned()) {
        return known;
    }
    let found = Rc::new(in_tile(key));
    TILES.with_borrow_mut(|tiles| {
        if tiles.len() > REMEMBERED {
            tiles.clear();
        }
        tiles.insert(key, found.clone());
    });
    found
}

fn in_tile((seed, column, row): Key) -> Vec<Near> {
    let from = [column, row].map(|at| f64::from(at * TILE));
    let to = from.map(|at| at + f64::from(TILE));
    let inside = |point: &Point| {
        let [x, z] = [point.x, point.z];
        x > from[0] - AROUND && x < to[0] + AROUND && z > from[1] - AROUND && z < to[1] + AROUND
    };
    all_near(seed, from, to)
        .filter_map(|stream| {
            let first = stream.points.iter().position(inside)?;
            let last = stream.points.iter().rposition(inside)?;
            Some(Near { stream, first, last })
        })
        .collect()
}

pub fn all_near(seed: i64, from: [f64; 2], to: [f64; 2]) -> impl Iterator<Item = Arc<Stream>> {
    let cell = |at: f64, away: i32| (at as i32 + away).div_euclid(CELL);
    let columns = cell(from[0], -REACH)..=cell(to[0], REACH);
    let rows = cell(from[1], -REACH)..=cell(to[1], REACH);
    columns
        .flat_map(move |column| rows.clone().map(move |row| (seed, column, row)))
        .filter(move |key| traced(*key).is_some_and(|stream| stream.touches(from, to, AROUND)))
        .filter_map(kept)
}

// --------- the spring: a hollow high on a wet mountain ---------

fn spring(seed: i64, column: i32, row: i32) -> Option<([i32; 2], f64)> {
    let place = |salt, cell: i32, try_: i32| {
        cell * CELL + (random(seed, salt + try_ as u64 * 7, column, row) * f64::from(CELL)) as i32
    };
    let mut best: Option<([i32; 2], f64, f64)> = None;
    for try_ in 0..TRIES {
        let [x, z] = [place(5511, column, try_), place(5512, row, try_)];
        let here = dry(seed, x, z);
        let wanted = 0.16 + 0.10 * random(seed, 5513, column, row);
        if here.blocked || here.water || here.mountain < 14.0 || here.height < 26.0 || here.rain < wanted {
            continue;
        }
        let ring = [(26, 0), (18, 18), (0, 26), (-18, 18), (-26, 0), (-18, -18), (0, -26), (18, -18)]
            .map(|(dx, dz)| dry(seed, x + dx, z + dz).height);
        let lowest = ring.into_iter().fold(here.height, f64::min);
        let highest = ring.into_iter().fold(here.height, f64::max);
        let score = 0.25 * here.height.min(120.0) - (here.height - lowest) - 0.3 * (highest - here.height);
        if best.is_none_or(|(_, known, _)| score > known) {
            best = Some(([x, z], score, lowest));
        }
    }
    best.map(|(at, _, lowest)| (at, lowest))
}

// --------- always to the lowest ground beside it, until there is water ---------

struct Way {
    nodes: Vec<[i32; 2]>,
    reached: bool,
}

fn lowest_way(seed: i64, start: [i32; 2]) -> Way {
    let ground = |node: [i32; 2]| dry(seed, start[0] + node[0] * GRID, start[1] + node[1] * GRID);
    let mut from: HashMap<[i32; 2], [i32; 2]> = HashMap::from([([0, 0], [0, 0])]);
    let mut open = BinaryHeap::from([(Reverse(0i64), [0i32, 0i32], false)]);
    let mut lowest = (i64::MAX, [0, 0]);
    let mut end = None;
    while let Some((Reverse(height), node, water)) = open.pop() {
        if water {
            end = Some(node);
            break;
        }
        if node != [0, 0] && height < lowest.0 {
            lowest = (height, node);
        }
        if from.len() > MOST_NODES {
            break;
        }
        for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
            let next = [node[0] + dx, node[1] + dz];
            let far = next.iter().any(|at| (at * GRID).abs() > REACH - 60);
            if far || from.contains_key(&next) {
                continue;
            }
            let Dry { height, water, blocked, .. } = ground(next);
            from.insert(next, node);
            if !blocked {
                open.push((Reverse((height * 1000.0) as i64), next, water));
            }
        }
    }
    let mut node = end.unwrap_or(lowest.1);
    let mut nodes = vec![node];
    while node != [0, 0] {
        node = from[&node];
        nodes.push(node);
    }
    nodes.reverse();
    Way { nodes, reached: end.is_some() }
}

// --------- a soft line with a point every two blocks ---------

fn line(start: [i32; 2], nodes: &[[i32; 2]]) -> Vec<[f64; 2]> {
    let mut line: Vec<[f64; 2]> =
        nodes.iter().map(|node| [0, 1].map(|axis| f64::from(start[axis] + node[axis] * GRID))).collect();
    for _ in 0..3 {
        let old = line.clone();
        for at in 1..old.len().saturating_sub(1) {
            line[at] = [0, 1].map(|axis| (old[at - 1][axis] + 2.0 * old[at][axis] + old[at + 1][axis]) / 4.0);
        }
    }
    let mut points = vec![line[0]];
    let mut left = GAP;
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        while left <= long {
            points.push([0, 1].map(|axis| mix_to(a[axis], b[axis], left / long)));
            left += GAP;
        }
        left -= long;
    }
    points
}

fn trace(seed: i64, column: i32, row: i32) -> Option<Stream> {
    let (start, lowest) = spring(seed, column, row)?;
    let luck = random(seed, 5514, column, row);
    let way = lowest_way(seed, start);
    let mut line = line(start, &way.nodes);
    if line.len() < 24 {
        return None;
    }
    let half = |at: usize| 2.0 + 3.0 * step(0.0, 350.0, at as f64) + 0.8 * luck;
    let ground: Vec<[f64; 2]> = (0..line.len()).map(|at| across(seed, &line, at, half(at) + 3.0)).collect();
    let mut water = Vec::with_capacity(line.len());
    let mut low = lowest - 1.2;
    for [_, side] in &ground {
        low = low.min(side - 1.2);
        water.push(low.max(0.0));
    }
    let too_deep = (0..line.len()).find(|at| ground[*at][0] - water[*at] > DEEPEST_CUT);
    let end = match too_deep {
        Some(cut) => water.iter().position(|level| *level <= water[cut] + 0.01)?,
        None => line.len() - 1,
    };
    if end < 24 || water[0] - water[end] < LEAST_DROP {
        return None;
    }
    line.truncate(end + 1);
    water.truncate(end + 1);
    let last = line[end];
    let ends_in_water = way.reached && too_deep.is_none();
    let lake = (!ends_in_water).then(|| pond_at(seed, last, 11.0 + 9.0 * luck, water[end]));
    if let Some(lake) = lake {
        water.iter_mut().for_each(|level| *level = level.max(lake.level));
    }
    let spring = Pond { x: line[0][0], z: line[0][1], radius: 7.0 + 6.0 * random(seed, 5515, column, row), level: 0.0 };
    let run = levels(seed, &line, &water, spring.radius);
    let points: Vec<Point> = (0..line.len())
        .map(|at| Point {
            x: line[at][0],
            z: line[at][1],
            level: run.levels[at],
            half: half(at) + run.wider[at],
            deep: 0.8 + 0.5 * half(at) + run.deeper[at],
            spray: run.spray[at],
        })
        .collect();
    let edge = |axis: usize, pick: fn(f64, f64) -> f64| line.iter().map(|at| at[axis]).reduce(pick).unwrap();
    Some(Stream {
        spring: Pond { level: run.levels[0], ..spring },
        lake,
        falls: run.falls,
        luck,
        from: [edge(0, f64::min), edge(1, f64::min)],
        to: [edge(0, f64::max), edge(1, f64::max)],
        points,
    })
}

fn pond_at(seed: i64, at: [f64; 2], radius: f64, level: f64) -> Pond {
    let ring = (0..12).map(|part| {
        let turn = f64::from(part) * std::f64::consts::TAU / 12.0;
        let [x, z] = [at[0] + turn.cos() * (radius + 4.0), at[1] + turn.sin() * (radius + 4.0)];
        dry(seed, x as i32, z as i32).height
    });
    let level = ring.fold(level, |low, height| low.min(height - 1.2)).max(0.0).floor();
    Pond { x: at[0], z: at[1], radius, level }
}

fn across(seed: i64, line: &[[f64; 2]], at: usize, away: f64) -> [f64; 2] {
    let [before, after] = [line[at.saturating_sub(2)], line[(at + 2).min(line.len() - 1)]];
    let [dx, dz] = [after[0] - before[0], after[1] - before[1]];
    let long = dx.hypot(dz).max(0.01);
    let height = |side: f64| {
        let [x, z] = [line[at][0] - dz / long * side, line[at][1] + dx / long * side];
        dry(seed, x.round() as i32, z.round() as i32).height
    };
    let middle = height(0.0);
    [middle, middle.min(height(away)).min(height(-away))]
}

pub fn wobble(at: &At) -> At {
    at.moved(7.0 * (at.noise(5516, 19.0, 2) - 0.5), 7.0 * (at.noise(5517, 19.0, 2) - 0.5))
}
