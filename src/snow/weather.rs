use super::air::{self, Depth};
use super::snow_blocks::{self, FULL, Pile};
use crate::ground::{placed_items, surface::Surface};
use crate::world::climate::FROZEN;
use crate::world::ice_land;
use crate::world::noise::{layered, random};
use mod_api::*;

const OVERWORLD: &str = "minecraft:overworld";
const REACH: f64 = 72.0;
const COLUMNS: i32 = 10;
const STORM_COLUMNS: i32 = 30;
const WARM_LIGHT: i32 = 11;
const BLUE_ICE: &str = "minecraft:blue_ice";
const DAY: i64 = 24000;
const DAYLIGHT: i64 = 12000;
const NEAR: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
const AROUND: [(i32, i32); 5] = [(0, 0), (6, 0), (-6, 0), (0, 6), (0, -6)];

struct Sky {
    seed: i64,
    time: i64,
    falling: bool,
    storm: bool,
    sun: bool,
}

// --------- every tick ---------

pub fn tick(host: &mut dyn ServerHost, players: &[u128]) {
    for uuid in players {
        let Some(player) = host.player(*uuid) else {
            continue;
        };
        let entity = player.entity();
        let Some(level) = entity.level(host) else {
            continue;
        };
        let Some(at) = entity.block_position(host) else {
            continue;
        };
        if player.dimension(host).is_none_or(|id| id.to_string() != OVERWORLD) {
            continue;
        }
        let Some(sky) = sky(host, level) else {
            continue;
        };
        air::remember_seed(Some(sky.seed));
        for number in 0..if sky.storm { STORM_COLUMNS } else { COLUMNS } {
            let pick = |salt| random(sky.time, salt, number, *uuid as i32);
            let place = |salt, from: i32| from + ((pick(salt) * 2.0 - 1.0) * REACH) as i32;
            visit(host, level, &sky, place(911, at[0]), place(912, at[2]), pick(913));
        }
    }
}

fn sky(host: &dyn Host, level: LevelRef) -> Option<Sky> {
    let seed = level.seed(host)?;
    let time = level.game_time(host)?;
    let falling = level.is_raining(host)?;
    let day = level.day_time(host)?.rem_euclid(DAY) < DAYLIGHT;
    let storm = falling && air::is_storm(seed, time);
    Some(Sky { seed, time, falling, storm, sun: day && !falling })
}

// --------- one column ---------

fn visit(host: &mut dyn ServerHost, level: LevelRef, sky: &Sky, x: i32, z: i32, luck: f64) {
    let Some((x, z)) = settle_spot(host, level, sky, x, z) else {
        return;
    };
    let around = AROUND.map(|(dx, dz)| (x + dx, z + dz));
    let tops = host.surface_heights(OVERWORLD, &around, Heightmap::MotionBlocking);
    let ground = host.surface_heights(OVERWORLD, &around[..1], Heightmap::MotionBlockingNoLeaves);
    let (Ok(tops), Ok(ground)) = (tops, ground) else {
        return;
    };
    let (Some(top), Some(ground)) = (tops[0], ground[0]) else {
        return;
    };
    let sides: Vec<i32> = tops[1..].iter().flatten().copied().collect();
    let average = sides.iter().sum::<i32>() as f64 / sides.len().max(1) as f64;
    let hollow = (average - f64::from(top)).clamp(-2.0, 2.0) * 0.75;
    change(host, level, sky, [x, top, z], hollow, 1.0, luck);
    if ground < top {
        change(host, level, sky, [x, ground, z], 0.0, 0.5, luck);
    }
}

// --------- snow slides to the lowest neighbour, the sun takes the highest ---------

fn settle_spot(
    host: &dyn ServerHost,
    level: LevelRef,
    sky: &Sky,
    x: i32,
    z: i32,
) -> Option<(i32, i32)> {
    let near = NEAR.map(|(dx, dz)| (x + dx, z + dz));
    let tops = host.surface_heights(OVERWORLD, &near, Heightmap::MotionBlocking).ok()?;
    let own = tops[0]?;
    let mut best = (near[0], snow_top(host, level, near[0], own));
    for (place, top) in near.into_iter().zip(tops).skip(1) {
        let Some(top) = top.filter(|top| (top - own).abs() <= 1) else {
            continue;
        };
        let height = snow_top(host, level, place, top);
        let better = if sky.falling { height < best.1 } else { height > best.1 };
        if better {
            best = (place, height);
        }
    }
    Some(best.0)
}

fn snow_top(host: &dyn Host, level: LevelRef, (x, z): (i32, i32), top: i32) -> i32 {
    let found = [top + 1, top, top - 1]
        .into_iter()
        .find_map(|y| snow_blocks::pile_at(host, level, [x, y, z]).map(|pile| (y, pile.layers)));
    found.map_or(top * 8, |(y, layers)| y * 8 + i32::from(layers))
}

fn change(
    host: &mut dyn ServerHost,
    level: LevelRef,
    sky: &Sky,
    [x, y, z]: [i32; 3],
    hollow: f64,
    share: f64,
    luck: f64,
) {
    let Some(pos) = [y + 1, y, y - 1]
        .map(|y| [x, y, z])
        .into_iter()
        .find(|pos| snow_blocks::pile_at(host, level, *pos).is_some() || covers(host, level, *pos))
        .or_else(|| can_start(host, level, [x, y, z]).then_some([x, y, z]))
    else {
        return;
    };
    let warmth = air::warmth_at(sky.seed, pos);
    let Depth { mut least, mut most } = air::depth(warmth);
    let mut drift = (layered(sky.seed, 905, f64::from(x) / 9.0, f64::from(z) / 5.0, 2) - 0.5) * 4.0;
    let low_warmth = air::warmth_at(sky.seed, [x, 0, z]);
    if low_warmth < FROZEN && let Some(crest) = ice_land::wind_ridges(sky.seed, x, z) {
        [least, most, drift] = [least.min(1.0 + 6.4 * crest), 1.0 + 6.4 * crest, 0.0];
    }
    if ice_land::is_windswept(sky.seed, x, z, low_warmth) {
        [least, most] = [0.0, most.min(2.0)];
    }
    if on_blue_ice(host, level, pos) {
        [least, most, drift] = [1.0, 1.0, -4.0];
    }
    let most = if most < 0.5 { 0.0 } else { ((most + drift + hollow) * share).clamp(1.0, 8.0) };
    let least = (least * share).min(most);
    let warm = level.brightness(host, LightLayer::Block, pos).unwrap_or(0) >= WARM_LIGHT;
    let snowing = sky.falling && air::is_snowing(sky.seed, warmth, sky.time);
    let before = read(host, level, pos);
    let after = next(before, Rates { least, most, warm, snowing, sky, luck });
    if after != before {
        write(host, level, pos, after);
    }
}

struct Rates<'a> {
    least: f64,
    most: f64,
    warm: bool,
    snowing: bool,
    sky: &'a Sky,
    luck: f64,
}

// --------- pile up, settle, melt ---------

fn next(pile: Pile, rates: Rates<'_>) -> Pile {
    let Pile { layers, old } = pile;
    let less = Pile { layers: layers.saturating_sub(1), old };
    if rates.warm {
        return less;
    }
    if rates.snowing {
        let room = layers < FULL && f64::from(layers) + 0.5 < rates.most;
        return if room { Pile { layers: layers + 1, old: false } } else { pile };
    }
    if layers == 0 {
        return pile;
    }
    if !old && layers >= 3 && rates.luck < 0.3 {
        return Pile { layers: layers - layers.div_ceil(3).min(layers / 2), old: true };
    }
    let melt = match rates.sky {
        sky if sky.falling => 0.6,
        sky if sky.sun => 0.3,
        _ => 0.04,
    };
    let lasting = f64::from(layers) <= rates.least.round();
    if !lasting && rates.luck > 1.0 - melt { less } else { pile }
}

// --------- snow lies on the ground or over placed items ---------

fn covers(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let state = level.block_state(host, pos);
    state.is_some_and(|state| Surface::of(host, state) == Some(Surface::Ground))
}

fn on_blue_ice(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    let below = level.block_state(host, [x, y - 1, z]);
    below.is_some_and(|state| Some(state.block()) == host.block_key(BLUE_ICE))
}

fn can_start(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let [x, y, z] = pos;
    let below = [x, y - 1, z];
    let air = level.block_state(host, pos).is_some_and(|s| host.block_states().is_air(s) == Some(true));
    let held = level.block_face_sturdy(host, below, BlockFace::Up, SupportType::Full);
    air && held == Some(true) && !on_blue_ice(host, level, pos)
}

fn read(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Pile {
    snow_blocks::pile_at(host, level, pos).unwrap_or_else(|| Pile {
        layers: placed_items::snow_on(host, level, pos).unwrap_or(0),
        old: false,
    })
}

fn write(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], pile: Pile) {
    match placed_items::snow_on(host, level, pos) {
        Some(_) => placed_items::set_snow(host, level, pos, pile.layers),
        None => snow_blocks::put(host, level, pos, pile),
    }
}
