use mod_api::{Compound, ITEM_STACKS, ItemResource, ItemStack, Tag};

pub const SPOTS: usize = 4;

const TURNS: &str = "turns";
const TURN_STEP: f32 = 15.0;

#[derive(Clone, Default)]
pub struct Pile {
    spots: [Option<Placed>; SPOTS],
}

#[derive(Clone)]
pub struct Placed {
    item: ItemResource,
    pub count: u32,
    pub turn: i32,
}

// --------- spots ---------

pub fn spot_at(pos: [i32; 3], point: [f64; 3]) -> usize {
    let far = |axis: usize| point[axis] - f64::from(pos[axis]) >= 0.5;
    usize::from(far(0)) + 2 * usize::from(far(2))
}

pub fn spot_centre(spot: usize) -> [f32; 2] {
    let along = |far: bool| if far { 0.75 } else { 0.25 };
    [along(spot % 2 == 1), along(spot / 2 == 1)]
}

pub fn turn_from(yaw: f32) -> i32 {
    ((-yaw / TURN_STEP).round() * TURN_STEP).rem_euclid(360.0) as i32
}

// --------- placed item ---------

impl Placed {
    pub fn new(stack: &ItemStack, turn: i32) -> Self {
        Self { item: ItemResource::of(stack), count: 1, turn }
    }

    pub fn stack_of(&self, count: u32) -> Option<ItemStack> {
        self.item.to_stack(count)
    }

    pub fn is_same_item(&self, other: &Self) -> bool {
        self.item == other.item
    }
}

// --------- pile ---------

impl Pile {
    pub fn get(&self, spot: usize) -> Option<&Placed> {
        self.spots.get(spot)?.as_ref()
    }

    pub fn put(&mut self, spot: usize, placed: Placed) {
        self.spots[spot] = Some(placed);
    }

    pub fn add_one(&mut self, spot: usize) {
        if let Some(placed) = &mut self.spots[spot] {
            placed.count += 1;
        }
    }

    pub fn remove(&mut self, spot: usize, count: u32) {
        let Some(placed) = &mut self.spots[spot] else {
            return;
        };
        placed.count = placed.count.saturating_sub(count);
        if placed.count == 0 {
            self.spots[spot] = None;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.spots.iter().all(Option::is_none)
    }

    pub fn placed(&self) -> impl Iterator<Item = (usize, &Placed)> {
        self.spots.iter().enumerate().filter_map(|(spot, placed)| Some((spot, placed.as_ref()?)))
    }

    pub fn stacks(&self) -> impl Iterator<Item = ItemStack> {
        self.placed().filter_map(|(_, placed)| placed.stack_of(placed.count))
    }

    // --------- saved data ---------

    pub fn encode(&self) -> Option<Compound> {
        let stacks = self.spots.iter().map(|spot| {
            let placed = spot.as_ref()?;
            Some((placed.item.clone(), placed.count))
        });
        let turns = self.spots.iter().map(|spot| spot.as_ref().map_or(0, |placed| placed.turn));
        let mut data = (ITEM_STACKS.encode)(&stacks.collect()).ok()?;
        data.insert(TURNS.into(), Tag::IntArray(turns.collect()));
        Some(data)
    }

    pub fn decode(data: &Compound) -> Option<Self> {
        let mut pile = Self::default();
        if data.is_empty() {
            return Some(pile);
        }
        let turns = match data.get(&TURNS.into()) {
            Some(Tag::IntArray(turns)) => turns.as_slice(),
            _ => &[],
        };
        let stacks = (ITEM_STACKS.decode)(data).ok()?;
        for (spot, saved) in stacks.into_iter().enumerate() {
            let Some((item, count)) = saved else {
                continue;
            };
            let turn = turns.get(spot).copied().unwrap_or(0);
            *pile.spots.get_mut(spot)? = Some(Placed { item, count, turn });
        }
        Some(pile)
    }
}
