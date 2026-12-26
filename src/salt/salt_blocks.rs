use crate::items::mod_items;
use mod_api::*;

pub const NATURAL_SALT: &str = "ascend_protocol:natural_salt";
pub const SALT_BLOCK: &str = "ascend_protocol:salt_block";
pub const SALTED_DIRT: &str = "ascend_protocol:salted_dirt";
const DIRT: &str = "minecraft:dirt";
const SALT_LIKE: &str = "minecraft:calcite";
const RIDGE: &str = "ridge";
const RIDGES: u32 = 16;
pub const CLEAN: &str = "clean";
const WET: &str = "wet";

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    event.blocks.push(Block::new(SALT_BLOCK, SALT_LIKE));
    event.blocks.push(natural_salt());
    event.blocks.push(Block::new(SALTED_DIRT, DIRT).with_item(false));
}

fn natural_salt() -> Block {
    let mut block = Block::new(NATURAL_SALT, SALT_LIKE);
    let mut ridges: Vec<String> = (0..RIDGES).map(|ridge| ridge.to_string()).collect();
    ridges.push(CLEAN.into());
    block.state_properties.insert(RIDGE.into(), BlockStateProperty::Enum { values: ridges });
    block.default_state.insert(RIDGE.into(), "0".into());
    let wet = vec!["true".into(), "false".into()];
    block.state_properties.insert(WET.into(), BlockStateProperty::Enum { values: wet });
    block.default_state.insert(WET.into(), "false".into());
    block
}

pub fn register(registrar: &mut dyn Registrar) {
    for id in [SALT_BLOCK, NATURAL_SALT] {
        let salt = registrar.block_key(id);
        registrar.block_part(salt, SaltBlock);
    }
    let dirt = registrar.block_key(SALTED_DIRT);
    registrar.block_part(dirt, SaltedDirt);
}

// --------- dirt changes its look under salt ---------

struct SaltBlock;

#[mod_api::horizon_part]
impl BlockPart for SaltBlock {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let [x, y, z] = event.pos;
        let below = [x, y - 1, z];
        let is_dirt = event
            .level
            .block_state(host, below)
            .is_some_and(|state| host.block_key(DIRT) == Some(state.block()));
        if let Some(salted) = host.block_state_id(SALTED_DIRT).filter(|_| is_dirt) {
            let _ = event.level.set_block(host, below, salted, BlockUpdateFlags::CLIENTS);
        }
    }
}

struct SaltedDirt;

#[mod_api::horizon_part]
impl BlockPart for SaltedDirt {
    fn clone_item_stack(
        &self,
        host: &dyn Host,
        _: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        mod_items::stack(host, DIRT, 1)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Up {
            return None;
        }
        let above = level.block_state([event.pos.x, event.pos.y + 1, event.pos.z])?.block();
        let salts = [NATURAL_SALT, SALT_BLOCK]
            .map(|salt| level.block_state_id(salt).map(|state| state.block()));
        if salts.contains(&Some(above)) { None } else { level.block_state_id(DIRT) }
    }
}
