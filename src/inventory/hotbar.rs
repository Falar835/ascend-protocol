use crate::ui::canvas::Canvas;
use crate::inventory::inventory::{self, LEFT_HAND, RIGHT_HAND};
use crate::ui::menu::draw_slot;
use mod_api::{ClientHost, DrawContext};

const SLOT: f32 = 22.0;
const STEP: f32 = 26.0;
const BOTTOM: f32 = 2.0;
const KEY: &str = "key.hotbar.";

// --------- two hands, the shoulder bag goes in the middle ---------

pub fn draw(host: &dyn ClientHost, draw: &mut dyn DrawContext) {
    let [width, height] = draw.size();
    let left = (width / 2.0).floor() - SLOT / 2.0;
    let top = height - SLOT - BOTTOM;
    let canvas = &mut Canvas::new(host, draw);
    for (slot, side) in [(LEFT_HAND, -1.0), (RIGHT_HAND, 1.0)] {
        let rect = [left + side * STEP, top, SLOT, SLOT];
        draw_slot(canvas, rect, inventory::seen_stack(host, slot).as_ref(), false);
    }
}

pub fn is_spectator(host: &dyn ClientHost) -> bool {
    host.local_player().and_then(|player| player.is_spectator(host)) == Some(true)
}

// --------- the right hand stays selected ---------

pub fn is_slot_key(mapping: &str) -> bool {
    mapping.starts_with(KEY)
}

pub fn keep_right_hand(host: &mut dyn ClientHost) {
    if host.local_selected_slot().is_some_and(|slot| u32::from(slot) != RIGHT_HAND) {
        let _ = host.select_hotbar_slot(RIGHT_HAND as u8);
    }
}
