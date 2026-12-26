use crate::ground::pile::{Pile, Placed};
use crate::ground::surface::Surface;
use crate::inventory::weight;
use crate::items::mod_items::{self, SHARP_STONE};
use mod_api::{Host, ItemResource};

const MOST_ITEMS: u32 = 64;
const MOST_WEIGHT: u32 = 160;

// --------- whole block ---------

pub fn fills_block(host: &dyn Host, placed: &Placed) -> bool {
    let Some(stack) = placed.stack_of(1) else {
        return false;
    };
    if mod_items::is(host, Some(&stack), SHARP_STONE) {
        return true;
    }
    let single = host.max_stack_size(stack.item()) == Some(1);
    let wears_out = host.max_damage(stack.item()).is_some_and(|damage| damage > 0);
    single && (wears_out || ItemResource::of(&stack).equippable_slot(host).is_some())
}

pub fn filled_by(host: &dyn Host, pile: &Pile) -> Option<usize> {
    pile.placed().find(|(_, placed)| fills_block(host, placed)).map(|(spot, _)| spot)
}

// --------- one spot ---------

fn most_in_spot(host: &dyn Host, placed: &Placed) -> u32 {
    let by_weight = placed
        .stack_of(1)
        .and_then(|stack| MOST_WEIGHT.checked_div(weight::of_one(host, &stack)));
    by_weight.unwrap_or(MOST_ITEMS).min(MOST_ITEMS)
}

pub fn most_on_table(host: &dyn Host, placed: &Placed) -> u32 {
    let stack = placed.stack_of(1);
    let by_size = stack.and_then(|stack| host.max_stack_size(stack.item())).unwrap_or(1);
    most_in_spot(host, placed).min(by_size)
}

pub fn has_room(
    host: &dyn Host,
    pile: &Pile,
    surface: Surface,
    spot: usize,
    adding: &Placed,
) -> bool {
    let most = match surface {
        Surface::Table => most_on_table(host, adding),
        Surface::Ground if fills_block(host, adding) => return pile.is_empty(),
        Surface::Ground if filled_by(host, pile).is_some() => return false,
        Surface::Ground => most_in_spot(host, adding),
    };
    match pile.get(spot) {
        Some(placed) => placed.is_same_item(adding) && placed.count < most,
        None => most > 0,
    }
}
