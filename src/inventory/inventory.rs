use crate::inventory::storage::{self, Limits, Storage};
use crate::skills::skills;
use mod_api::{
    ClientHost, Hand, Host, ItemPickedUpEvent, ItemStack, PlayerRef, ServerHost, TriState,
};

pub const RIGHT_HAND: u32 = 0;
pub const LEFT_HAND: u32 = 40;
pub const STORAGE: u32 = 99;
pub const FIRST_STORED: u32 = 100;

const HANDS: [u32; 2] = [RIGHT_HAND, LEFT_HAND];
const MAIN_SLOTS: u32 = 36;

type Stacks = Vec<(u32, ItemStack)>;

// --------- hands and storage ---------

pub fn stored_index(slot: u32) -> Option<usize> {
    slot.checked_sub(FIRST_STORED).map(|index| index as usize)
}

fn stack_in(stacks: &Stacks, slot: u32) -> Option<&ItemStack> {
    stacks.iter().find(|(other, _)| *other == slot).map(|(_, stack)| stack)
}

fn held_in(host: &dyn Host, player: PlayerRef, hand: u32) -> Option<ItemStack> {
    stack_in(&player.inventory_slots(host)?, hand).cloned()
}

fn storage_of(host: &mut dyn ServerHost, uuid: u128) -> Option<(Storage, Limits)> {
    let limits = skills::known(host, uuid).limits();
    Some((storage::saved(host, uuid)?, limits))
}

fn set_slot(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slot: u32,
    stack: Option<ItemStack>,
) -> bool {
    player.set_inventory_slot(host, slot, stack).is_ok()
}

fn hand_room(host: &dyn Host, held: &ItemStack, stack: &ItemStack) -> u32 {
    if !held.is_stackable_with(stack) {
        return 0;
    }
    host.max_stack_size(stack.item()).unwrap_or(0).saturating_sub(held.count())
}

fn with_count(stack: &ItemStack, count: u32) -> Option<ItemStack> {
    let mut stack = stack.clone();
    stack.set_count(count).ok()?;
    Some(stack)
}

// --------- server rules ---------

pub fn tidy(host: &mut dyn ServerHost, uuid: u128) {
    let Some(player) = host.player(uuid) else {
        return;
    };
    if player.is_spectator(host) != Some(false) {
        return;
    }
    hold_right_hand(host, player);
    let stray = |slot: u32| slot < MAIN_SLOTS && slot != RIGHT_HAND;
    let strays = player.inventory_slots(host).unwrap_or_default();
    for (slot, stack) in strays.into_iter().filter(|(slot, _)| stray(*slot)) {
        if !set_slot(host, player, slot, None) {
            return;
        }
        let left = put_away(host, player, uuid, stack);
        let left = left.and_then(|stack| into_empty_hand(host, player, stack));
        if let Some(stack) = left
            && !thrown(host, player, &stack)
        {
            set_slot(host, player, slot, Some(stack));
            return;
        }
    }
}

fn hold_right_hand(host: &mut dyn ServerHost, player: PlayerRef) {
    if player.selected_slot(host).is_some_and(|slot| slot as u32 != RIGHT_HAND) {
        player.set_selected_slot(host, RIGHT_HAND as usize);
    }
}

fn put_away(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    uuid: u128,
    stack: ItemStack,
) -> Option<ItemStack> {
    let Some((mut storage, limits)) = storage_of(host, uuid) else {
        return Some(stack);
    };
    let mut left = stack.count();
    for hand in HANDS {
        let Some(held) = held_in(host, player, hand) else {
            continue;
        };
        let count = hand_room(host, &held, &stack).min(left);
        if count > 0 && set_slot(host, player, hand, with_count(&held, held.count() + count)) {
            left -= count;
        }
    }
    let count = storage.room_for(host, limits, &stack).min(left);
    if count > 0 {
        storage.put(&stack, count);
        if storage::save(host, uuid, storage) {
            left -= count;
        }
    }
    with_count(&stack, left)
}

fn into_empty_hand(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    stack: ItemStack,
) -> Option<ItemStack> {
    let empty = HANDS.into_iter().find(|hand| held_in(host, player, *hand).is_none());
    match empty {
        Some(hand) if set_slot(host, player, hand, Some(stack.clone())) => None,
        _ => Some(stack),
    }
}

fn thrown(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) -> bool {
    matches!(player.drop_stack(host, stack.clone(), true), Ok(None))
}

// --------- giving and using ---------

pub fn in_right_hand(host: &dyn Host, player: PlayerRef) -> Option<ItemStack> {
    held_in(host, player, RIGHT_HAND)
}

pub fn use_one_from_right_hand(host: &mut dyn ServerHost, player: PlayerRef) -> bool {
    let Some(held) = in_right_hand(host, player) else {
        return false;
    };
    set_slot(host, player, RIGHT_HAND, with_count(&held, held.count() - 1))
}

pub fn give(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    uuid: u128,
    stack: ItemStack,
) -> Option<ItemStack> {
    if in_right_hand(host, player).is_none() {
        return into_empty_hand(host, player, stack);
    }
    let left = put_away(host, player, uuid, stack)?;
    into_empty_hand(host, player, left)
}

// --------- picking up ---------

pub fn check_pickup(host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
    tidy(host, event.player);
    let stack = event.item.stack(host);
    if stack.and_then(|stack| fits(host, event.player, &stack)) == Some(false) {
        *event.can_pickup = TriState::False;
    }
}

fn fits(host: &mut dyn ServerHost, uuid: u128, stack: &ItemStack) -> Option<bool> {
    let player = host.player(uuid)?;
    let stacks = player.inventory_slots(host)?;
    let held: Vec<_> = HANDS.iter().filter_map(|hand| stack_in(&stacks, *hand)).collect();
    if held.len() < HANDS.len() {
        return Some(true);
    }
    let in_hands: u32 = held.iter().map(|held| hand_room(host, held, stack)).sum();
    let (storage, limits) = storage_of(host, uuid)?;
    let room = storage.room_for(host, limits, stack).saturating_add(in_hands);
    Some(room >= stack.count())
}

// --------- orders from the window ---------

pub fn move_stack(host: &mut dyn ServerHost, player: PlayerRef, from: u32, to: u32) {
    let Some(uuid) = player.entity().uuid(host) else {
        return;
    };
    let (from_hand, to_hand) = (HANDS.contains(&from), HANDS.contains(&to));
    match stored_index(from) {
        Some(index) if to_hand => take_out(host, player, uuid, index, to),
        Some(index) => move_stored(host, uuid, index, to),
        None if from_hand && to >= STORAGE => store_hand(host, player, uuid, from, stored_index(to)),
        None if from_hand && to_hand && from != to => swap_hands(host, player, from, to),
        _ => {}
    }
}

fn swap_hands(host: &mut dyn ServerHost, player: PlayerRef, from: u32, to: u32) {
    let (stack, other) = (held_in(host, player, from), held_in(host, player, to));
    if let (Some(stack), Some(other)) = (&stack, &other)
        && hand_room(host, other, stack) >= stack.count()
    {
        return join_hands(host, player, from, with_count(other, other.count() + stack.count()));
    }
    if set_slot(host, player, to, stack) && !set_slot(host, player, from, other.clone()) {
        set_slot(host, player, to, other);
    }
}

fn join_hands(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    from: u32,
    both: Option<ItemStack>,
) {
    let to = if from == RIGHT_HAND { LEFT_HAND } else { RIGHT_HAND };
    let stack = held_in(host, player, from);
    if set_slot(host, player, from, None) && !set_slot(host, player, to, both) {
        set_slot(host, player, from, stack);
    }
}

fn move_stored(host: &mut dyn ServerHost, uuid: u128, from: usize, to: u32) {
    if let Some(to) = stored_index(to) {
        change_storage(host, uuid, |storage| storage.move_pile(from, to));
    }
}

fn change_storage(host: &mut dyn ServerHost, uuid: u128, change: impl FnOnce(&mut Storage)) {
    if let Some(mut storage) = storage::saved(host, uuid) {
        change(&mut storage);
        storage::save(host, uuid, storage);
    }
}

fn store_hand(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    uuid: u128,
    hand: u32,
    wanted: Option<usize>,
) {
    let Some(stack) = held_in(host, player, hand) else {
        return;
    };
    let Some((mut storage, limits)) = storage_of(host, uuid) else {
        return;
    };
    if wanted.is_some_and(|index| index >= storage.slot_count() as usize) {
        return;
    }
    if let Some(index) = wanted.filter(|index| !storage.is_free_for(*index, &stack)) {
        return take_out(host, player, uuid, index, hand);
    }
    let count = storage.room_for(host, limits, &stack).min(stack.count());
    if count == 0 || !set_slot(host, player, hand, with_count(&stack, stack.count() - count)) {
        return;
    }
    match wanted {
        Some(index) => storage.put_at(index, &stack, count),
        None => storage.put(&stack, count),
    }
    if !storage::save(host, uuid, storage) {
        set_slot(host, player, hand, Some(stack));
    }
}

fn take_out(host: &mut dyn ServerHost, player: PlayerRef, uuid: u128, index: usize, hand: u32) {
    let Some((before, limits)) = storage_of(host, uuid) else {
        return;
    };
    let Some(stack) = before.one_stack_at(host, index) else {
        return;
    };
    let held = held_in(host, player, hand);
    let mut after = before.clone();
    let filled = match held {
        Some(held) if held.is_stackable_with(&stack) => {
            let count = hand_room(host, &held, &stack).min(stack.count());
            after.take(index, count);
            with_count(&held, held.count() + count)
        }
        Some(held) => {
            after.take(index, stack.count());
            if after.room_for(host, limits, &held) < held.count() {
                return;
            }
            match after.is_free_for(index, &held) {
                true => after.put_at(index, &held, held.count()),
                false => after.put(&held, held.count()),
            }
            Some(stack)
        }
        None => {
            after.take(index, stack.count());
            Some(stack)
        }
    };
    if storage::save(host, uuid, after) && !set_slot(host, player, hand, filled) {
        storage::save(host, uuid, before);
    }
}

pub fn drop_stack(host: &mut dyn ServerHost, player: PlayerRef, slot: u32) {
    match stored_index(slot) {
        Some(index) => drop_stored(host, player, index),
        None if HANDS.contains(&slot) => drop_held(host, player, slot),
        None => {}
    }
}

fn drop_held(host: &mut dyn ServerHost, player: PlayerRef, hand: u32) {
    let Some(stack) = held_in(host, player, hand) else {
        return;
    };
    if set_slot(host, player, hand, None) && !thrown(host, player, &stack) {
        set_slot(host, player, hand, Some(stack));
    }
}

fn drop_stored(host: &mut dyn ServerHost, player: PlayerRef, index: usize) {
    let Some(uuid) = player.entity().uuid(host) else {
        return;
    };
    let Some(before) = storage::saved(host, uuid) else {
        return;
    };
    let Some(stack) = before.one_stack_at(host, index) else {
        return;
    };
    let mut after = before.clone();
    after.take(index, stack.count());
    if storage::save(host, uuid, after) && !thrown(host, player, &stack) {
        storage::save(host, uuid, before);
    }
}

pub fn split_stack(host: &mut dyn ServerHost, player: PlayerRef, slot: u32, count: u32) {
    if let (Some(uuid), Some(index)) = (player.entity().uuid(host), stored_index(slot)) {
        change_storage(host, uuid, |storage| storage.split(index, count));
    }
}

pub fn delete_stack(host: &mut dyn ServerHost, player: PlayerRef, slot: u32, count: u32) {
    if let Some(index) = stored_index(slot) {
        if let Some(uuid) = player.entity().uuid(host) {
            change_storage(host, uuid, |storage| storage.take(index, count));
        }
    } else if HANDS.contains(&slot)
        && let Some(held) = held_in(host, player, slot)
    {
        set_slot(host, player, slot, with_count(&held, held.count().saturating_sub(count)));
    }
}

pub fn arrange(host: &mut dyn ServerHost, player: PlayerRef, order: &[u32]) {
    if let Some(uuid) = player.entity().uuid(host) {
        change_storage(host, uuid, |storage| storage.arrange(order));
    }
}

// --------- what the client sees ---------

pub fn seen_stack(host: &dyn ClientHost, slot: u32) -> Option<ItemStack> {
    if slot == LEFT_HAND {
        let player = host.local_player()?.entity();
        return host.living(player)?.hand_item(host, Hand::Off);
    }
    host.local_inventory()?.get(slot as usize)?.clone()
}
