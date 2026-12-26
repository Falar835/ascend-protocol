use crate::trees::falling::TAG;
use crate::trees::tilt::Hinge;
use crate::trees::tree::{Part, Pos};
use mod_api::*;

const LEAVES: &str = "minecraft:leaves";
const THUD_SOUND: &str = "minecraft:entity.generic.explode";
const WOOD_SOUND: &str = "minecraft:block.wood.fall";
const LOG_EVERY: usize = 2;
const LEAF_EVERY: usize = 12;
const PICKUP_DELAY: u32 = 10;
const HIGHEST_LIFT: i32 = 8;

// --------- ground ---------

pub fn is_ground(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let states = host.block_states();
    states.is_air(state) != Some(true)
        && states.replaceable(state) != Some(true)
        && host.block_in_tag(state.block(), LEAVES) != Some(true)
}

// --------- hitting the ground ---------

pub fn hit(host: &mut dyn ServerHost, level: LevelRef, hinge: &Hinge, parts: &[Part], angle: f64) {
    let (logs, leaves): (Vec<&Part>, Vec<&Part>) = parts.iter().partition(|part| part.log);
    let spots = logs.iter().step_by(LOG_EVERY).chain(leaves.iter().step_by(LEAF_EVERY));
    for part in spots {
        let pos = hinge.centre(part.pos, angle).map(|v| v.floor() as i32);
        let _ = level.block_break_effect(host, pos, part.state);
    }
    level.play_sound(host, THUD_SOUND, hinge.at, SoundSource::Blocks, 0.35, 0.5);
    level.play_sound(host, WOOD_SOUND, hinge.at, SoundSource::Blocks, 3.0, 0.5);
}

// --------- drops ---------

pub fn scatter(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hinge: &Hinge,
    drops: Vec<(Pos, ItemStack)>,
    angle: f64,
) {
    for (pos, stack) in drops {
        let [x, y, z] = lift(host, level, hinge.centre(pos, angle));
        let _ = level.spawn_item(host, x, y, z, stack, PICKUP_DELAY);
    }
}

fn lift(host: &dyn Host, level: LevelRef, at: [f64; 3]) -> [f64; 3] {
    let pos = at.map(|v| v.floor() as i32);
    let free = (0..HIGHEST_LIFT).find(|up| !is_ground(host, level, [pos[0], pos[1] + up, pos[2]]));
    [at[0], at[1] + f64::from(free.unwrap_or(0)), at[2]]
}

// --------- leftovers ---------

pub fn clean_leftovers(host: &mut dyn ServerHost, player: u128) {
    let Some(player) = host.player(player) else {
        return;
    };
    let line = format!("kill @e[tag={TAG}]");
    player.entity().run_command_silent(host, &line, PermissionLevel::Gamemasters);
}
