use super::biomes::{Biome, IDS};
use super::ground_layers::{Blocks, Column, Layers, SEA_Y};
use super::place::{Place, place_at};
use crate::volcano::scoria::{DARK, SHADE};
use mod_api::*;
use std::cell::RefCell;

const NAME: &str = "ascend";
const CAVE_BELOW: i32 = 32;
const CAVE_ROOF: i32 = 20;
const TOP_Y: i32 = 300;
const REMEMBERED: usize = 256;
const TIP: i32 = 4;

pub fn register(registrar: &mut dyn Registrar) {
    let blocks = Blocks::find(registrar);
    registrar.register_chunk_generator(NAME, Ground { blocks });
    registrar.register_biome_source(NAME, Biomes);
}

// --------- biomes ---------

struct Biomes;

impl BiomeSource for Biomes {
    fn possible_biomes(&self) -> Vec<String> {
        IDS.map(String::from).to_vec()
    }

    fn noise_biome(&self, quart: [i32; 3], seed: i64) -> u16 {
        let [x, y, z] = quart.map(|at| at * 4);
        let (biome, cave_below) = remembered(seed, x, z);
        if y < cave_below { Biome::Cave as u16 } else { biome as u16 }
    }
}

type Memory = Vec<Option<((i64, i32, i32), (Biome, i32))>>;

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::new(vec![None; REMEMBERED]);
}

fn remembered(seed: i64, x: i32, z: i32) -> (Biome, i32) {
    let place = (seed, x, z);
    let slot = ((x >> 2) & 15 | ((z >> 2) & 15) << 4) as usize;
    MEMORY.with_borrow_mut(|memory| match memory[slot] {
        Some((known, answer)) if known == place => answer,
        _ => {
            let place = place_at(seed, x, z);
            let answer = (place.biome, CAVE_BELOW.min(floor_of(&place) - CAVE_ROOF));
            memory[slot] = Some(((seed, x, z), answer));
            answer
        }
    })
}

fn floor_of(place: &Place) -> i32 {
    (SEA_Y + place.height.round() as i32).min(TOP_Y)
}

// --------- ground ---------

struct Ground {
    blocks: Blocks,
}

impl ChunkGenerator for Ground {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let seed = chunk.seed();
        for column in columns(seed, chunk.pos().x * 16, chunk.pos().z * 16) {
            self.fill(chunk, seed, &column);
        }
    }

    // --------- plants, trees, sticks, pebbles ---------

    fn vanilla_stages(&self) -> VanillaStages {
        VanillaStages { surface: false, carvers: false, structures: false, features: true }
    }

    // --------- animals ---------

    fn vanilla_mobs_at(&self, _: &str, _: i64, _: ChunkPos) -> bool {
        false
    }
}

impl Ground {
    fn salt(
        &self,
        chunk: &mut dyn ChunkAccess,
        seed: i64,
        column: &Column,
        y: i32,
    ) -> BlockState {
        let (ridge, wet) = column.salt_look(seed, y).unwrap_or_default();
        let wet = if wet { "true" } else { "false" };
        chunk.state_with(self.blocks.salt(), &[("ridge", &ridge), ("wet", wet)])
    }

    fn falling(&self, chunk: &mut dyn ChunkAccess, column: &Column, y: i32) -> BlockState {
        let level = if y == column.fall_from { "1" } else { "8" };
        chunk.state_with(self.blocks.water(), &[("level", level)])
    }

    fn fill(&self, chunk: &mut dyn ChunkAccess, seed: i64, column: &Column) {
        let bottom = chunk.min_y();
        let layers = column.layers(&self.blocks, seed);
        let mut last: Option<(BlockKey, BlockState)> = None;
        for y in bottom..=layers.top(column) {
            let block = match y == bottom {
                true => Layers::bottom(&self.blocks),
                false => layers.block(&self.blocks, column, seed, y),
            };
            let state = match last {
                Some((known, state)) if known == block && y < column.floor - 4 => state,
                _ if block == self.blocks.scoria() && column.is_dark_scoria(y) => {
                    chunk.state_with(block, &[(SHADE, DARK)])
                }
                _ if column.salt_look(seed, y).is_some() => self.salt(chunk, seed, column, y),
                _ if y > column.floor.max(column.water) && y <= column.fall_from => self.falling(chunk, column, y),
                _ => chunk.state(block),
            };
            last = Some((block, state));
            chunk.set_block([column.x, y, column.z], state);
        }
        let snow = column.snow_layers(&layers, seed);
        if snow > 0 {
            let looks = [("layers", &*snow.to_string()), ("old", "true")];
            let state = chunk.state_with(self.blocks.snow_layers(), &looks);
            chunk.set_block([column.x, column.snow_y(&layers), column.z], state);
        }
    }
}

fn surface_of(place: &Place) -> i32 {
    let bridge = place.bridge.map_or(i32::MIN, |top| SEA_Y + top.round() as i32);
    floor_of(place).max(bridge)
}

fn water_of(place: &Place) -> (i32, bool) {
    let level = SEA_Y + place.water_level.round() as i32;
    (level, place.biome == Biome::Freshwater)
}

fn fall_onto(waters: &[(i32, bool)], here: usize, sides: [usize; 4]) -> i32 {
    let highest = sides.iter().filter(|side| waters[**side].1).map(|side| waters[*side].0).max();
    highest.filter(|level| *level > waters[here].0).unwrap_or(i32::MIN)
}

// --------- beside a fall: a thin tip of rock, held on one side at most, has broken off ---------

fn without_tip(place: &Place, floor: i32, mut sides: [i32; 4]) -> i32 {
    if place.face.is_none() || place.biome == Biome::Freshwater {
        return floor;
    }
    sides.sort();
    if floor - sides[2] > TIP { sides[2] } else { floor }
}

fn columns(seed: i64, west: i32, north: i32) -> Vec<Column> {
    let mut around: Vec<Option<Place>> = (0..18 * 18)
        .map(|at| Some(place_at(seed, west - 1 + at % 18, north - 1 + at / 18)))
        .collect();
    let floors: Vec<i32> = around.iter().flatten().map(floor_of).collect();
    let waters: Vec<(i32, bool)> = around.iter().flatten().map(water_of).collect();
    let surfaces: Vec<i32> = around.iter().flatten().map(surface_of).collect();
    let slot = |x: i32, z: i32| ((z + 1) * 18 + x + 1) as usize;
    let slope = |a: usize, b: usize| surfaces[a].abs_diff(surfaces[b]) as i32;
    (0..256)
        .filter_map(|at| {
            let [x, z] = [at % 16, at / 16];
            let along_x = slope(slot(x - 1, z), slot(x + 1, z));
            let along_z = slope(slot(x, z - 1), slot(x, z + 1));
            let sides = [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)].map(|(x, z)| slot(x, z));
            let place = around[slot(x, z)].take()?;
            Some(Column {
                x: west + x,
                z: north + z,
                floor: without_tip(&place, floors[slot(x, z)], sides.map(|side| floors[side])),
                water: waters[slot(x, z)].0,
                fall_from: fall_onto(&waters, slot(x, z), sides),
                drop: along_x.max(along_z),
                place,
            })
        })
        .collect()
}
