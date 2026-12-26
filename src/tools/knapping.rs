use crate::ground::pile::{Pile, Placed, spot_at};
use crate::ground::placing;
use crate::inventory::inventory;
use crate::items::mod_items::{self, CRUDE_AXE, PEBBLE, SHARP_STONE, STICK};
use mod_api::*;

const HARD_BLOCKS: &str = "ascend_protocol:sharpens_stone";
const SHARPEN_SOUND: &str = "minecraft:block.grindstone.use";
const FIT_SOUND: &str = "minecraft:block.wood.place";

// --------- sharpening ---------

pub fn can_sharpen(host: &dyn Host, level: LevelRef, click: &BlockClick<'_>) -> bool {
    click.hand == Hand::Main
        && mod_items::is(host, click.stack, PEBBLE)
        && (is_hard(host, level, click.pos) || is_on_pebble(host, level, click))
}

fn is_hard(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_state(host, pos)
        .is_some_and(|state| host.block_in_tag(state.block(), HARD_BLOCKS) == Some(true))
}

fn is_on_pebble(host: &dyn Host, level: LevelRef, click: &BlockClick<'_>) -> bool {
    placing::pile_at(host, level, click.pos).is_some_and(|pile| {
        pile.get(spot_at(click.pos, click.hit.point))
            .and_then(|placed| placed.stack_of(1))
            .is_some_and(|stack| mod_items::is(host, Some(&stack), PEBBLE))
    })
}

pub fn sharpen(host: &mut dyn ServerHost, level: LevelRef, click: &BlockClick<'_>) -> bool {
    let Some(player) = host.player(click.player) else {
        return false;
    };
    let Some(sharp) = mod_items::stack(host, SHARP_STONE, 1) else {
        return false;
    };
    if !placing::may_touch(host, player, click.pos)
        || !inventory::use_one_from_right_hand(host, player)
    {
        return false;
    }
    if let Some(left) = inventory::give(host, player, click.player, sharp) {
        placing::drop_at(host, level, click.pos, left);
    }
    placing::play(host, level, click.pos, SHARPEN_SOUND);
    true
}

// --------- fitting the handle ---------

pub fn fit_handle(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    click.hand == Hand::Main
        && mod_items::is(host, click.stack, STICK)
        && make_axe(host, click) == Some(true)
}

fn make_axe(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<bool> {
    let player = host.player(click.player)?;
    let level = player.entity().level(host)?;
    let before = placing::pile_at(host, level, click.pos)?;
    let (spot, turn) = sharp_stone_in(host, &before)?;
    if !placing::may_touch(host, player, click.pos) {
        return Some(false);
    }
    let axe = mod_items::stack(host, CRUDE_AXE, 1)?;
    let mut after = Pile::default();
    after.put(spot, Placed::new(&axe, turn));
    if !placing::save(host, level, click.pos, &after) {
        return Some(false);
    }
    if !inventory::use_one_from_right_hand(host, player) {
        placing::save(host, level, click.pos, &before);
        return Some(false);
    }
    placing::play(host, level, click.pos, FIT_SOUND);
    Some(true)
}

fn sharp_stone_in(host: &dyn Host, pile: &Pile) -> Option<(usize, i32)> {
    let (spot, placed) = pile.placed().next()?;
    let stack = placed.stack_of(1)?;
    mod_items::is(host, Some(&stack), SHARP_STONE).then_some((spot, placed.turn))
}
