use crate::ground::pile::{Pile, Placed, spot_centre};
use crate::ground::room;
use crate::ground::surface::Surface;
use mod_api::{BlockEntityDrawContext, BlockEntitySubmitEvent, ClientHost, ItemDisplayContext, LightLayer};

const FLAT_SIZE: f32 = 0.5;
const FLAT_HEIGHT: f32 = 0.02;
const FLAT_STEP: f32 = 0.035;
const BLOCK_SIZE: f32 = 0.5;
const BLOCK_HEIGHT: f32 = 0.125;
const BLOCK_STEP: f32 = 0.25;
const WHOLE_SIZE: f32 = 0.9;
const BLOCK_MIDDLE: [f32; 2] = [0.5; 2];
const COPY_TURN: f32 = 20.0;
const MIDDLE: [f32; 3] = [0.0; 3];

// --------- pile ---------

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>, surface: Surface) {
    let Some(pile) = Pile::decode(&event.entity.nbt) else {
        return;
    };
    let alone = surface == Surface::Ground && pile.placed().count() == 1;
    if surface == Surface::Table {
        light_from_above(host, event);
    }
    event.draw.push();
    event.draw.translate([0.0, surface.height(), 0.0]);
    for (spot, placed) in pile.placed() {
        if alone && room::fills_block(host, placed) {
            draw_copy(host, event.draw, placed, BLOCK_MIDDLE, WHOLE_SIZE, spot, 0);
            continue;
        }
        for copy in 0..copies(placed.count) {
            draw_copy(host, event.draw, placed, spot_centre(spot), FLAT_SIZE, spot, copy);
        }
    }
    event.draw.pop();
}

fn light_from_above(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let [x, y, z] = event.pos;
    let above = [x, y + 1, z];
    let Some(level) = host.client_session().client_level() else {
        return;
    };
    let light = |layer| level.brightness(host, layer, above).unwrap_or(0) as u32 * 16;
    event.draw.set_light(light(LightLayer::Sky) | light(LightLayer::Block) << 8);
}

fn copies(count: u32) -> usize {
    match count {
        0..=1 => 1,
        2..=16 => 2,
        17..=32 => 3,
        _ => 4,
    }
}

// --------- one copy ---------

fn draw_copy(
    host: &dyn ClientHost,
    draw: &mut dyn BlockEntityDrawContext,
    placed: &Placed,
    [x, z]: [f32; 2],
    flat_size: f32,
    spot: usize,
    copy: usize,
) {
    let Some(stack) = placed.stack_of(1) else {
        return;
    };
    let is_block = host.item_block(stack.item()).is_some();
    let (height, step, size) = match is_block {
        true => (BLOCK_HEIGHT, BLOCK_STEP, BLOCK_SIZE),
        false => (FLAT_HEIGHT, FLAT_STEP, flat_size),
    };
    let turn = placed.turn as f32 + copy as f32 * COPY_TURN;
    draw.push();
    draw.translate([x, height + copy as f32 * step, z]);
    draw.rotate_about([0.0, 1.0, 0.0], turn, MIDDLE);
    if !is_block {
        draw.rotate_about([1.0, 0.0, 0.0], 90.0, MIDDLE);
    }
    draw.scale([size; 3]);
    draw.item(&stack, ItemDisplayContext::Fixed, None, (spot * 4 + copy) as i32);
    draw.pop();
}
