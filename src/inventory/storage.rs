use crate::inventory::weight;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host, ITEM_STACKS,
    ItemResource, ItemStack, ServerHost, Tag,
};

const KEY: &str = "stacks";
const SLOTS: usize = 400;

#[derive(Clone, Copy)]
pub struct Limits {
    pub kinds: u32,
    pub weight: u32,
}

type Pile = (ItemResource, u32);

#[derive(Clone, Default)]
pub struct Storage {
    slots: Vec<Option<Pile>>,
    unreadable: Vec<Tag>,
}

impl Storage {
    // --------- what is inside ---------

    pub fn slot_count(&self) -> u32 {
        self.slots.len().max(SLOTS) as u32
    }

    fn piles(&self) -> impl Iterator<Item = &Pile> {
        self.slots.iter().flatten()
    }

    fn pile_at(&self, index: usize) -> Option<&Pile> {
        self.slots.get(index)?.as_ref()
    }

    pub fn kinds(&self) -> u32 {
        let mut kinds: Vec<&ItemResource> = Vec::new();
        for (item, _) in self.piles() {
            if !kinds.iter().any(|kind| kind.matches(item.as_stack())) {
                kinds.push(item);
            }
        }
        kinds.len() as u32
    }

    pub fn weight(&self, host: &dyn Host) -> u32 {
        self.piles()
            .map(|(item, count)| weight::of_one(host, item.as_stack()).saturating_mul(*count))
            .fold(0, u32::saturating_add)
    }

    pub fn everything_at(&self, index: usize) -> Option<ItemStack> {
        let (item, count) = self.pile_at(index)?;
        item.to_stack(*count)
    }

    pub fn one_stack_at(&self, host: &dyn Host, index: usize) -> Option<ItemStack> {
        let (item, count) = self.pile_at(index)?;
        item.to_stack(host.max_stack_size(item.item())?.min(*count))
    }

    pub fn is_free_for(&self, index: usize, stack: &ItemStack) -> bool {
        self.pile_at(index).is_none_or(|(item, _)| item.matches(stack))
    }

    fn slot_of(&self, stack: &ItemStack) -> Option<usize> {
        let same = |slot: &Option<Pile>| slot.as_ref().is_some_and(|(item, _)| item.matches(stack));
        self.slots.iter().position(same)
    }

    fn empty_slot_from(&self, first: usize) -> Option<usize> {
        let mut slots = (first..self.slot_count() as usize).chain(0..first);
        slots.find(|index| self.pile_at(*index).is_none())
    }

    // --------- limits ---------

    pub fn room_for(&self, host: &dyn Host, limits: Limits, stack: &ItemStack) -> u32 {
        let allowed = self.slot_of(stack).is_some()
            || (self.kinds() < limits.kinds && self.empty_slot_from(0).is_some());
        if !allowed {
            return 0;
        }
        let left = limits.weight.saturating_sub(self.weight(host));
        left.checked_div(weight::of_one(host, stack)).unwrap_or(u32::MAX)
    }

    // --------- changes ---------

    fn slot_mut(&mut self, index: usize) -> &mut Option<Pile> {
        if self.slots.len() <= index {
            self.slots.resize(index + 1, None);
        }
        &mut self.slots[index]
    }

    pub fn put(&mut self, stack: &ItemStack, count: u32) {
        if let Some(index) = self.slot_of(stack).or_else(|| self.empty_slot_from(0)) {
            self.put_at(index, stack, count);
        }
    }

    pub fn put_at(&mut self, index: usize, stack: &ItemStack, count: u32) {
        match self.slot_mut(index) {
            Some((_, held)) => *held += count,
            empty => *empty = Some((ItemResource::of(stack), count)),
        }
    }

    pub fn take(&mut self, index: usize, count: u32) {
        let Some(slot) = self.slots.get_mut(index) else {
            return;
        };
        *slot = slot.take().filter(|(_, held)| *held > count).map(|(item, held)| (item, held - count));
    }

    pub fn move_pile(&mut self, from: usize, to: usize) {
        let last = self.slot_count() as usize;
        if from == to || from >= last || to >= last {
            return;
        }
        let Some(pile) = self.slot_mut(from).take() else {
            return;
        };
        match self.slot_mut(to) {
            Some((item, held)) if item.matches(pile.0.as_stack()) => *held += pile.1,
            slot => {
                let other = slot.replace(pile);
                *self.slot_mut(from) = other;
            }
        }
    }

    pub fn split(&mut self, index: usize, count: u32) {
        let Some((item, held)) = self.pile_at(index).cloned() else {
            return;
        };
        if count == 0 || count >= held {
            return;
        }
        if let Some(empty) = self.empty_slot_from(index + 1) {
            self.take(index, count);
            *self.slot_mut(empty) = Some((item, count));
        }
    }

    pub fn arrange(&mut self, order: &[u32]) {
        let mut left = std::mem::take(&mut self.slots);
        for index in order {
            let pile = left.get_mut(*index as usize).and_then(Option::take);
            self.slots.extend(pile.map(Some));
        }
        self.slots.extend(left.into_iter().flatten().map(Some));
    }

    fn restore(&mut self, index: usize, pile: Pile) {
        let free = self.pile_at(index).is_none();
        let index = if free { index } else { self.slots.len() };
        *self.slot_mut(index) = Some(pile);
    }
}

// --------- saved with the player ---------

static SAVED: AttachmentType<Storage> = AttachmentType {
    namespace: "ascend_protocol",
    name: "storage",
    default: Storage::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: true,
    sync: true,
};

fn encode(storage: &Storage) -> Result<Compound, AttachmentError> {
    let mut data = (ITEM_STACKS.encode)(&storage.slots)?;
    if let Some(Tag::List(saved)) = data.get_mut(&KEY.into()) {
        saved.extend(storage.unreadable.iter().cloned());
    }
    Ok(data)
}

fn decode(data: &Compound) -> Result<Storage, AttachmentError> {
    let Some(Tag::List(saved)) = data.get(&KEY.into()) else {
        return Err(AttachmentError::Decode);
    };
    let mut storage = Storage::default();
    for entry in saved {
        match decode_one(entry) {
            Some((index, pile)) => storage.restore(index, pile),
            None => storage.unreadable.push(entry.clone()),
        }
    }
    Ok(storage)
}

fn decode_one(entry: &Tag) -> Option<(usize, Pile)> {
    let alone: Compound = [(KEY.into(), Tag::List(vec![entry.clone()]))].into();
    let slots = (ITEM_STACKS.decode)(&alone).ok()?;
    slots.into_iter().enumerate().find_map(|(index, pile)| Some((index, pile?)))
}

pub fn saved(host: &mut dyn Host, player: u128) -> Option<Storage> {
    SAVED.get(host, Holder::Player(player)).ok()
}

pub fn save(host: &mut dyn ServerHost, player: u128, storage: Storage) -> bool {
    SAVED.set(host, Holder::Player(player), storage).is_ok()
}
