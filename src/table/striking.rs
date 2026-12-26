use crate::ground::pile::{Pile, Placed, SPOTS};
use crate::ground::{placing, room};
use crate::items::mod_items;
use crate::table::recipes;
use crate::tools::crude_axe;
use mod_api::*;

const MISS_SOUND: &str = "minecraft:block.wood.hit";
const MAKE_SOUND: &str = "minecraft:item.axe.strip";

pub fn strike(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3], spot: usize) -> bool {
    if !placing::may_touch(host, player, pos) {
        return false;
    }
    let Some(level) = player.entity().level(host) else {
        return false;
    };
    let made = make(host, level, pos, spot) == Some(true);
    placing::play(host, level, pos, if made { MAKE_SOUND } else { MISS_SOUND });
    if made {
        crude_axe::wear(host, player);
    }
    made
}

fn make(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], spot: usize) -> Option<bool> {
    let before = placing::pile_at(host, level, pos)?;
    let recipe = recipes::find(host, &before)?;
    let stack = mod_items::stack(host, recipe.makes, recipe.count)?;
    let mut after = use_one_each(&before);
    let lies = after.is_empty() && lay(host, &mut after, spot, &stack);
    if !placing::save(host, level, pos, &after) {
        return Some(false);
    }
    if !lies {
        placing::drop_at(host, level, above(pos), stack);
    }
    Some(true)
}

fn use_one_each(before: &Pile) -> Pile {
    let mut after = before.clone();
    (0..SPOTS).for_each(|spot| after.remove(spot, 1));
    after
}

fn lay(host: &dyn Host, pile: &mut Pile, spot: usize, stack: &ItemStack) -> bool {
    let mut placed = Placed::new(stack, 0);
    placed.count = stack.count();
    let fits = placed.count <= room::most_on_table(host, &placed);
    if fits {
        pile.put(spot, placed);
    }
    fits
}

fn above([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}
