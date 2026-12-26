use crate::ground::placing;
use crate::inventory::inventory;
use crate::items::mod_items::{self, PEBBLE, STICK};
use mod_api::*;

const PEBBLES: &str = "ascend_protocol:ground_pebble";
const STICKS: &str = "ascend_protocol:ground_stick";
const TEMPLATE: &str = "minecraft:white_carpet";
const AIR: &str = "minecraft:air";
const LOOK: &str = "look";
const LOOKS: u32 = 6;
const FIRST_DOUBLE: u32 = 5;
const OUTLINE: [f64; 6] = [0.125, 0.0, 0.125, 0.875, 0.25, 0.875];
const BIOMES: &str = "#ascend_protocol:has_ground_finds";
const STEP: &str = "vegetal_decoration";
const TAKE_SOUND: &str = "minecraft:entity.item.pickup";

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    event.blocks.push(find_block(PEBBLES));
    event.blocks.push(find_block(STICKS));
}

fn find_block(id: &str) -> Block {
    let mut block = Block::new(id, TEMPLATE).with_item(false);
    block.properties.hardness = Some(0.0);
    block.properties.occludes = Some(false);
    block.properties.ignited_by_lava = Some(false);
    block.properties.push_reaction = Some(PushReaction::Popped);
    block.shapes = Some(one_shape(vec![OUTLINE]));
    block.collision_shapes = Some(one_shape(Vec::new()));
    let values = (1..=LOOKS).map(|look| look.to_string()).collect();
    block.state_properties.insert(LOOK.into(), BlockStateProperty::Enum { values });
    block.default_state.insert(LOOK.into(), "1".into());
    block
}

fn one_shape(boxes: Vec<[f64; 6]>) -> BlockShapes {
    BlockShapes { properties: Vec::new(), values: Default::default(), default: Some(boxes) }
}

pub fn register(registrar: &mut dyn Registrar) {
    for id in [PEBBLES, STICKS] {
        let block = registrar.block_key(id);
        registrar.block_part(block, GroundFind);
    }
    let operation = BiomeModifierOperation::AddFeatures {
        features: vec![PEBBLES.into(), STICKS.into()],
        step: STEP.into(),
    };
    let modifier = BiomeModifier { biomes: vec![BIOMES.into()], operation };
    registrar.declare_biome_modifier("ground_finds", modifier).expect("ground finds in biomes");
}

pub fn is_find(host: &dyn Host, state: BlockState) -> bool {
    item_in(host, state).is_some()
}

fn item_in(host: &dyn Host, state: BlockState) -> Option<&'static str> {
    let block = Some(state.block());
    if host.block_key(PEBBLES) == block {
        Some(PEBBLE)
    } else if host.block_key(STICKS) == block {
        Some(STICK)
    } else {
        None
    }
}

// --------- block ---------

struct GroundFind;

#[mod_api::horizon_part]
impl BlockPart for GroundFind {
    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        mod_items::stack(host, item_in(host, event.state)?, 1)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(click(host, event.click))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(click(host, event.click))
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

// --------- picking up ---------

fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> InteractionResult {
    if click.hand == Hand::Main && pick_up(host, click) == Some(true) {
        InteractionResult::SuccessServer
    } else {
        InteractionResult::Consume
    }
}

fn pick_up(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<bool> {
    let player = host.player(click.player)?;
    if !placing::may_touch(host, player, click.pos) {
        return Some(false);
    }
    let level = player.entity().level(host)?;
    let item = item_in(host, level.block_state(host, click.pos)?)?;
    let look: u32 = level.block_property(host, click.pos, LOOK)?.parse().ok()?;
    let count = if look >= FIRST_DOUBLE { 2 } else { 1 };
    let found = mod_items::stack(host, item, count)?;
    let left = inventory::give(host, player, click.player, found);
    if left.as_ref().is_some_and(|left| left.count() == count) {
        return Some(false);
    }
    level.remove_block(host, click.pos, false);
    if let Some(left) = left {
        placing::drop_at(host, level, click.pos, left);
    }
    placing::play(host, level, click.pos, TAKE_SOUND);
    Some(true)
}
