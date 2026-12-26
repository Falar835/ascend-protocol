use crate::ground::placing;
use crate::table::woods;
use crate::tools::crude_axe;
use mod_api::*;

pub fn can_carve(host: &dyn Host, level: LevelRef, click: &BlockClick<'_>) -> bool {
    crude_axe::is_held(host, click)
        && table_at(host, level, click.pos).is_some()
        && level.block_property(host, click.pos, "axis").as_deref() == Some("y")
        && is_clear_above(host, level, click.pos)
}

fn table_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockState> {
    woods::table_from(host, level.block_state(host, pos)?)
}

fn is_clear_above(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    level
        .block_state(host, [x, y + 1, z])
        .is_some_and(|state| host.block_states().is_air(state) == Some(true))
}

pub fn carve(host: &mut dyn ServerHost, level: LevelRef, click: &BlockClick<'_>) -> bool {
    let table = table_at(host, level, click.pos);
    let (Some(player), Some(table)) = (host.player(click.player), table) else {
        return false;
    };
    let Some(log) = level.block_state(host, click.pos) else {
        return false;
    };
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if !placing::may_touch(host, player, click.pos)
        || level.set_block(host, click.pos, table, flags) != Ok(true)
    {
        return false;
    }
    let _ = level.block_break_effect(host, click.pos, log);
    crude_axe::wear(host, player);
    true
}
