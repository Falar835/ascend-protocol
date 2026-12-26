use crate::ground::pile::Pile;
use crate::ground::surface::Surface;
use crate::ground::{drawing, placing};
use crate::tools::knapping;
use mod_api::*;

pub const BLOCK: &str = "ascend_protocol:placed_items";

const KIND: &str = "placed_items";
const TEMPLATE: &str = "minecraft:white_carpet";
const AIR: &str = "minecraft:air";
const SNOW: &str = "snow";
const DEEPEST_SNOW: u8 = 8;

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    let mut block = Block::new(BLOCK, TEMPLATE).with_item(false);
    block.properties.hardness = Some(0.0);
    block.properties.occludes = Some(false);
    block.properties.ignited_by_lava = Some(false);
    block.properties.push_reaction = Some(PushReaction::Popped);
    block.collision_shapes = Some(no_boxes());
    let depths = (0..=DEEPEST_SNOW).map(|depth| depth.to_string()).collect();
    block.state_properties.insert(SNOW.into(), BlockStateProperty::Enum { values: depths });
    block.default_state.insert(SNOW.into(), "0".into());
    event.blocks.push(block);
}

fn no_boxes() -> BlockShapes {
    BlockShapes { properties: Vec::new(), values: Default::default(), default: Some(Vec::new()) }
}

pub fn register(registrar: &mut dyn Registrar) {
    let kind = registrar.block_entity_type(KIND).blocks(&[BLOCK]).build();
    registrar.block_entity_part(&kind, PlacedItems).expect("placed items block entity");
}

// --------- snow over the items ---------

pub fn snow_on(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<u8> {
    let state = level.block_state(host, pos)?;
    if host.block_key(BLOCK) != Some(state.block()) {
        return None;
    }
    level.block_property(host, pos, SNOW)?.parse().ok()
}

pub fn set_snow(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], depth: u8) {
    let name = format!("{BLOCK}[{SNOW}={}]", depth.min(DEEPEST_SNOW));
    if let Some(state) = host.block_state_id(&name) {
        let _ = level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS);
    }
}

fn is_buried(host: &dyn Host, click: &BlockClick<'_>) -> bool {
    let level = host.player(click.player).and_then(|player| player.entity().level(host));
    level.and_then(|level| snow_on(host, level, click.pos)).is_some_and(|depth| depth > 0)
}

struct PlacedItems;

// --------- block ---------

#[mod_api::horizon_part]
impl BlockPart for PlacedItems {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if is_buried(host, event.click) {
            return Some(InteractionResult::Consume);
        }
        if knapping::fit_handle(host, event.click) {
            return Some(InteractionResult::SuccessServer);
        }
        Some(placing::click(host, event.click))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if is_buried(host, event.click) {
            return Some(InteractionResult::Consume);
        }
        Some(placing::click(host, event.click))
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let level = host.player(event.player)?.entity().level(host)?;
        let depth = snow_on(host, level, event.pos).filter(|depth| *depth > 0)?;
        set_snow(host, level, event.pos, depth - 1);
        Some(false)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down {
            return None;
        }
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        let held_up = level.face_sturdy(below, BlockFace::Up, SupportType::Full);
        if held_up == Some(false) { level.block_state_id(AIR) } else { None }
    }
}

// --------- block entity ---------

#[mod_api::horizon_part]
impl BlockEntityPart for PlacedItems {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        drawing::draw(host, event, Surface::Ground);
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(Pile::decode(&event.entity.nbt).iter().flat_map(Pile::stacks));
    }
}
