use crate::ground::hold::Amount;
use crate::ground::pile::{Pile, Placed, SPOTS, spot_at, turn_from};
use crate::ground::placed_items::BLOCK;
use crate::ground::room;
use crate::ground::surface::Surface;
use crate::inventory::inventory;
use crate::network::{self, Order};
use mod_api::*;

const REACH: f64 = 6.0;
const MOST_AT_ONCE: usize = 64;
const DROP_HEIGHT: f64 = 0.3;
const DROP_DELAY: u32 = 10;
const TOP: [i32; 3] = [0, 1, 0];
const PLACE_SOUND: &str = "minecraft:entity.item_frame.add_item";
const TAKE_SOUND: &str = "minecraft:entity.item.pickup";

// --------- aiming ---------

pub fn request(host: &mut dyn ClientHost, amount: Amount) {
    if let Some((pos, spot)) = aimed_spot(host) {
        network::send(host, Order::Place { pos, spot: spot as u32, amount });
    }
}

fn aimed_spot(host: &dyn ClientHost) -> Option<([i32; 3], usize)> {
    let CrosshairTarget::Block { pos, state, hit } = host.crosshair_target()? else {
        return None;
    };
    let pos = [pos.x, pos.y, pos.z];
    let inside = match Surface::of(host, state) {
        Some(Surface::Ground) => true,
        Some(Surface::Table) => hit.face == TOP,
        None => host.block_states().replaceable(state) == Some(true),
    };
    let pos = match inside {
        true => pos,
        false if hit.face == TOP => above(pos),
        false => return None,
    };
    Some((pos, spot_at(pos, hit.point)))
}

fn above([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}

fn below([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y - 1, z]
}

// --------- server rules ---------

pub fn may_touch(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> bool {
    player.may_build(host) == Some(true)
        && player.may_interact(host, pos) == Some(true)
        && in_reach(host, player, pos)
}

fn in_reach(host: &dyn Host, player: PlayerRef, pos: [i32; 3]) -> bool {
    let Some(eye) = player.entity().eye_position(host) else {
        return false;
    };
    let gaps = [0, 1, 2].map(|axis| {
        let near = f64::from(pos[axis]);
        eye[axis] - eye[axis].clamp(near, near + 1.0)
    });
    gaps.iter().map(|gap| gap * gap).sum::<f64>() <= REACH * REACH
}

fn is_free(host: &dyn Host, level: LevelRef, pos: [i32; 3], state: BlockState) -> bool {
    let empty = host.block_states().is_air(state) == Some(true)
        || host.block_states().replaceable(state) == Some(true);
    let dry = level.fluid_state(host, pos).is_none_or(|fluid| fluid.is_empty());
    let held_up = level.block_face_sturdy(host, below(pos), BlockFace::Up, SupportType::Full);
    empty && dry && held_up == Some(true)
}

pub fn pile_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Pile> {
    Pile::decode(&host.block_entity(level, pos)?.data(host)?)
}

pub fn save(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], pile: &Pile) -> bool {
    let (Some(entity), Some(data)) = (host.block_entity(level, pos), pile.encode()) else {
        return false;
    };
    entity.replace_data(host, data).is_ok()
}

// --------- placing ---------

pub fn place(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    pos: [i32; 3],
    spot: usize,
    amount: Amount,
) -> bool {
    let most = if amount == Amount::All { MOST_AT_ONCE } else { 1 };
    let placed = (0..most).take_while(|_| place_one(host, player, pos, spot)).count();
    if placed > 0 && let Some(level) = player.entity().level(host) {
        play(host, level, pos, PLACE_SOUND);
    }
    placed > 0
}

fn place_one(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], spot: usize) -> bool {
    if spot >= SPOTS || !may_touch(host, player, pos) {
        return false;
    }
    let Some(level) = player.entity().level(host) else {
        return false;
    };
    let Some(state) = level.block_state(host, pos) else {
        return false;
    };
    let Some(held) = inventory::in_right_hand(host, player) else {
        return false;
    };
    let yaw = player.entity().rotation(host).map_or(0.0, |[yaw, _]| yaw);
    let placed = Placed::new(&held, turn_from(yaw));
    match Surface::of(host, state) {
        Some(surface) => add_to_pile(host, player, level, pos, surface, spot, placed),
        None => {
            is_free(host, level, pos, state)
                && start_pile(host, player, level, pos, state, spot, placed)
        }
    }
}

fn add_to_pile(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    surface: Surface,
    spot: usize,
    placed: Placed,
) -> bool {
    let Some(before) = pile_at(host, level, pos) else {
        return false;
    };
    if !room::has_room(host, &before, surface, spot, &placed) {
        return false;
    }
    let mut after = before.clone();
    match after.get(spot) {
        Some(_) => after.add_one(spot),
        None => after.put(spot, placed),
    }
    if !save(host, level, pos, &after) {
        return false;
    }
    if !inventory::use_one_from_right_hand(host, player) {
        save(host, level, pos, &before);
        return false;
    }
    true
}

fn start_pile(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    before: BlockState,
    spot: usize,
    placed: Placed,
) -> bool {
    let mut pile = Pile::default();
    if !room::has_room(host, &pile, Surface::Ground, spot, &placed) {
        return false;
    }
    let block = host.block_key(BLOCK).and_then(|block| host.block_state_default(block));
    let Some(block) = block else {
        return false;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, pos, block, flags) != Ok(true) {
        return false;
    }
    pile.put(spot, placed);
    if save(host, level, pos, &pile) && inventory::use_one_from_right_hand(host, player) {
        return true;
    }
    save(host, level, pos, &Pile::default());
    let _ = level.set_block(host, pos, before, flags);
    false
}

// --------- clicking ---------

pub fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> InteractionResult {
    if click.hand != Hand::Main {
        return InteractionResult::Consume;
    }
    let Some(player) = host.player(click.player) else {
        return InteractionResult::Consume;
    };
    let spot = spot_at(click.pos, click.hit.point);
    if take(host, player, click.player, click.pos, spot) || place(host, player, click.pos, spot, Amount::One) {
        InteractionResult::SuccessServer
    } else {
        InteractionResult::Consume
    }
}

fn take(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    uuid: u128,
    pos: [i32; 3],
    spot: usize,
) -> bool {
    if !may_touch(host, player, pos) {
        return false;
    }
    let Some(level) = player.entity().level(host) else {
        return false;
    };
    let Some(before) = pile_at(host, level, pos) else {
        return false;
    };
    let on_ground = level
        .block_state(host, pos)
        .is_some_and(|state| Surface::of(host, state) == Some(Surface::Ground));
    let spot = match before.get(spot) {
        Some(_) => Some(spot),
        None if on_ground => room::filled_by(host, &before),
        None => None,
    };
    let Some((spot, stack)) = spot.and_then(|spot| Some((spot, one_stack(host, &before, spot)?))) else {
        return false;
    };
    let count = stack.count();
    let mut after = before.clone();
    after.remove(spot, count);
    if !save(host, level, pos, &after) {
        return false;
    }
    let left = inventory::give(host, player, uuid, stack).map_or(0, |left| left.count());
    if left > 0 {
        after = before;
        after.remove(spot, count - left);
        save(host, level, pos, &after);
    }
    if left == count {
        return false;
    }
    if on_ground && after.is_empty() {
        level.remove_block(host, pos, false);
    }
    play(host, level, pos, TAKE_SOUND);
    true
}

fn one_stack(host: &dyn Host, pile: &Pile, spot: usize) -> Option<ItemStack> {
    let placed = pile.get(spot)?;
    let most = host.max_stack_size(placed.stack_of(1)?.item()).unwrap_or(1);
    placed.stack_of(placed.count.min(most))
}

pub fn drop_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: ItemStack) {
    let [x, y, z] = pos.map(f64::from);
    let _ = level.spawn_item(host, x + 0.5, y + DROP_HEIGHT, z + 0.5, stack, DROP_DELAY);
}

pub fn play(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], sound: &str) {
    let at = pos.map(|axis| f64::from(axis) + 0.5);
    level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.0);
}
