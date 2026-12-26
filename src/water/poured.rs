use mod_api::*;
use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};

const WATER: &str = "minecraft:water";
const ICE: &str = "minecraft:ice";
const KEY: &str = "poured";

type Pos = [i32; 3];

// --------- water that came out of a bucket ---------

struct Poured {
    spots: HashSet<Pos>,
    changed: bool,
}

static POURED: Mutex<Option<Poured>> = Mutex::new(None);

fn poured() -> MutexGuard<'static, Option<Poured>> {
    POURED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn change(edit: impl FnOnce(&mut HashSet<Pos>) -> bool) {
    if let Some(poured) = poured().as_mut() {
        poured.changed |= edit(&mut poured.spots);
    }
}

fn is_source(host: &dyn Host, player: Option<PlayerRef>, pos: Pos) -> bool {
    let level = player.and_then(|player| player.entity().level(host));
    let fluid = level.and_then(|level| level.fluid_state(host, pos));
    fluid.is_some_and(|fluid| fluid.is_source())
}

pub fn pour(host: &dyn Host, event: &BucketEmptyEvent<'_>) {
    let already_full = is_source(host, host.player(event.player), event.pos);
    if event.fluid == WATER && !event.cancelled && !already_full {
        change(|spots| spots.insert(event.pos));
    }
}

pub fn scoop(event: &FillBucketEvent<'_>) {
    if !event.cancelled {
        change(|spots| spots.remove(&event.pos));
    }
}

pub fn place(host: &dyn Host, event: &EntityPlaceEvent) {
    if event.cancelled {
        return;
    }
    let pos = spot(event.pos);
    if event.state.block().id(host) == ICE {
        change(|spots| spots.insert(pos));
    } else if !is_source(host, host.acting_player(), pos) {
        change(|spots| spots.remove(&pos));
    }
}

fn spot(pos: BlockPos) -> Pos {
    [pos.x, pos.y, pos.z]
}

// --------- poured water never makes more ---------

pub fn refill(event: &mut CreateFluidSourceEvent) {
    let source = spot(event.pos);
    if poured().as_ref().is_some_and(|poured| poured.spots.contains(&source)) {
        event.can_convert = false;
    }
}

// --------- saved with the world ---------

static SAVED: AttachmentType<Vec<i32>> = AttachmentType {
    namespace: "ascend_protocol",
    name: "poured_water",
    default: Vec::new,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: false,
    sync: false,
};

fn encode(spots: &Vec<i32>) -> Result<Compound, AttachmentError> {
    Ok([(KEY.into(), Tag::IntArray(spots.clone()))].into())
}

fn decode(data: &Compound) -> Result<Vec<i32>, AttachmentError> {
    match data.get(&KEY.into()) {
        Some(Tag::IntArray(spots)) => Ok(spots.clone()),
        _ => Err(AttachmentError::Decode),
    }
}

pub fn load(host: &mut dyn ServerHost) {
    let saved = SAVED.get(host, Holder::Level).unwrap_or_default();
    let spots = saved.chunks_exact(3).map(|spot| [spot[0], spot[1], spot[2]]).collect();
    *poured() = Some(Poured { spots, changed: false });
}

pub fn save(host: &mut dyn ServerHost) {
    let mut poured = poured();
    let Some(poured) = poured.as_mut().filter(|poured| poured.changed) else {
        return;
    };
    let spots = poured.spots.iter().flatten().copied().collect();
    poured.changed = SAVED.set(host, Holder::Level, spots).is_err();
}

pub fn forget() {
    *poured() = None;
}
