use mod_api::*;

pub const SCORIA: &str = "ascend_protocol:scoria";
const GRAVEL: &str = "minecraft:gravel";
pub const SHADE: &str = "shade";
pub const RED: &str = "red";
pub const DARK: &str = "dark";

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    let mut block = Block::new(SCORIA, GRAVEL);
    let shades = vec![RED.into(), DARK.into()];
    block.state_properties.insert(SHADE.into(), BlockStateProperty::Enum { values: shades });
    block.default_state.insert(SHADE.into(), RED.into());
    event.blocks.push(block);
}
