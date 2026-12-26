use crate::items::mod_items::{self, CRUDE_AXE};
use mod_api::*;

const WEAR: i32 = 1;

pub fn is_held(host: &dyn Host, click: &BlockClick<'_>) -> bool {
    click.hand == Hand::Main && mod_items::is(host, click.stack, CRUDE_AXE)
}

pub fn wear(host: &mut dyn ServerHost, player: PlayerRef) {
    if let Some(living) = host.living(player.entity()) {
        living.hurt_and_break(host, EquipmentSlot::MainHand, WEAR);
    }
}
