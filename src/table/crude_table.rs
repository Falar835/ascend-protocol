use crate::ground::drawing;
use crate::ground::pile::{Pile, spot_at};
use crate::ground::placing;
use crate::ground::surface::Surface;
use crate::table::striking;
use crate::table::woods::WOODS;
use crate::tools::crude_axe;
use mod_api::*;

const KIND: &str = "crude_table";
const TEMPLATE: &str = "minecraft:oak_planks";
const TOP: [i32; 3] = [0, 1, 0];

// --------- setup ---------

pub fn declare(event: &mut BlocksEvent<'_>) {
    event.blocks.extend(WOODS.iter().map(|wood| Block::new(wood.table, TEMPLATE)));
}

pub fn register(registrar: &mut dyn Registrar) {
    let tables = WOODS.map(|wood| wood.table);
    let kind = registrar.block_entity_type(KIND).blocks(&tables).build();
    registrar.block_entity_part(&kind, CrudeTable).expect("crude table block entity");
}

struct CrudeTable;

// --------- block ---------

#[mod_api::horizon_part]
impl BlockPart for CrudeTable {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click)
    }
}

fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    if click.hit.face != TOP {
        return None;
    }
    if !crude_axe::is_held(host, click) {
        return Some(placing::click(host, click));
    }
    let spot = spot_at(click.pos, click.hit.point);
    let player = host.player(click.player)?;
    match striking::strike(host, player, click.pos, spot) {
        true => Some(InteractionResult::SuccessServer),
        false => Some(InteractionResult::Consume),
    }
}

// --------- block entity ---------

#[mod_api::horizon_part]
impl BlockEntityPart for CrudeTable {
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        Some(event.entity.nbt.clone())
    }

    fn block_entity_submit(&self, host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        drawing::draw(host, event, Surface::Table);
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(Pile::decode(&event.entity.nbt).iter().flat_map(Pile::stacks));
    }
}
