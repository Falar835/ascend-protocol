use crate::items::mod_items;
use crate::mining::tools;
use mod_api::*;

pub const NATURAL_SNOW: &str = "ascend_protocol:natural_snow";
pub const SNOW: &str = "ascend_protocol:snow";
pub const FULL: u8 = 8;
const LAYERS: &str = "layers";
const OLD: &str = "old";
const SNOW_BLOCK: &str = "minecraft:snow_block";
const THIN: &str = "minecraft:white_carpet";
const SNOW_SOUND: &str = "minecraft:snow";
const SNOWBALL: &str = "minecraft:snowball";
const SHOVELS: &str = "minecraft:shovels";
const AIR: &str = "minecraft:air";
const SHOVEL_DIG: f32 = 0.2;
const HAND_DIG: f32 = 0.034;

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    event.blocks.push(Block::new(NATURAL_SNOW, SNOW_BLOCK));
    event.blocks.push(layers());
}

fn layers() -> Block {
    let mut block = Block::new(SNOW, THIN);
    block.properties.hardness = Some(0.1);
    block.properties.occludes = Some(false);
    block.properties.ignited_by_lava = Some(false);
    block.properties.sounds = Some(SNOW_SOUND.into());
    block.properties.push_reaction = Some(PushReaction::Popped);
    let counts = (1..=FULL).map(|count| count.to_string()).collect();
    block.state_properties.insert(LAYERS.into(), BlockStateProperty::Enum { values: counts });
    block.default_state.insert(LAYERS.into(), "1".into());
    let ages = vec!["true".into(), "false".into()];
    block.state_properties.insert(OLD.into(), BlockStateProperty::Enum { values: ages });
    block.default_state.insert(OLD.into(), "false".into());
    block.shapes = Some(by_layers(&|count, _| Some(f64::from(count) / 8.0)));
    block.collision_shapes = Some(by_layers(&|count, old| old.then_some(f64::from(count) / 16.0)));
    block
}

fn by_layers(height: &dyn Fn(u8, bool) -> Option<f64>) -> BlockShapes {
    let states = (1..=FULL).flat_map(|count| [(count, false), (count, true)]);
    let values = states
        .map(|(count, old)| {
            let boxes = height(count, old).map(|top| [0.0, 0.0, 0.0, 1.0, top, 1.0]);
            (format!("{count},{old}"), boxes.into_iter().collect())
        })
        .collect();
    BlockShapes { properties: vec![LAYERS.into(), OLD.into()], values, default: None }
}

pub fn register(registrar: &mut dyn Registrar) {
    let snow = registrar.block_key(SNOW);
    registrar.block_part(snow, Snow);
}

// --------- reading and writing ---------

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Pile {
    pub layers: u8,
    pub old: bool,
}

pub fn pile_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Pile> {
    let state = level.block_state(host, pos)?;
    if host.block_key(SNOW) != Some(state.block()) {
        return None;
    }
    let layers = level.block_property(host, pos, LAYERS)?.parse().ok()?;
    let old = level.block_property(host, pos, OLD)? == "true";
    Some(Pile { layers, old })
}

pub fn put(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], pile: Pile) {
    let name = match pile.layers {
        0 => AIR.to_string(),
        layers => format!("{SNOW}[layers={},old={}]", layers.min(FULL), pile.old),
    };
    if let Some(state) = host.block_state_id(&name) {
        let _ = level.set_block(host, pos, state, BlockUpdateFlags::CLIENTS);
    }
}

pub fn lose_layer(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], pile: Pile) {
    put(host, level, pos, Pile { layers: pile.layers.saturating_sub(1), ..pile });
}

// --------- digging one layer at a time ---------

struct Snow;

#[mod_api::horizon_part]
impl BlockPart for Snow {
    fn destroy_progress(&self, host: HostSide, event: &mut DestroyProgressEvent) -> Option<f32> {
        Some(match host {
            HostSide::Server(host) => dig_speed(&*host, event.player),
            HostSide::Client(host) => dig_speed(&*host, event.player),
        })
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let player = host.player(event.player)?;
        if player.is_creative(host) == Some(true) {
            return None;
        }
        let level = player.entity().level(host)?;
        let pile = pile_at(host, level, event.pos)?;
        lose_layer(host, level, event.pos, pile);
        let shovel = event.tool.is_some_and(|tool| tools::is_in(host, tool, SHOVELS));
        if let Some(ball) = mod_items::stack(host, SNOWBALL, 1).filter(|_| shovel) {
            let _ = level.pop_resource(host, event.pos, ball);
        }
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

fn dig_speed(host: &dyn Host, digger: u32) -> f32 {
    let digger = host.entity(digger).and_then(|entity| host.living(entity));
    match digger.is_some_and(|digger| tools::holds(host, digger, SHOVELS)) {
        true => SHOVEL_DIG,
        false => HAND_DIG,
    }
}
