use super::snow_blocks::{self, Pile};
use mod_api::*;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

const DEEP: u8 = 4;
const VERY_DEEP: u8 = 6;
const DEEP_SLOWDOWN: f32 = 0.25;
const VERY_DEEP_SLOWDOWN: f32 = 0.50;

pub struct Walking {
    speed: AtomicU32,
    stood_at: Mutex<HashMap<u128, [i32; 3]>>,
}

impl Default for Walking {
    fn default() -> Self {
        Self { speed: AtomicU32::new(1.0f32.to_bits()), stood_at: Mutex::default() }
    }
}

impl Walking {
    // --------- slower in deep snow ---------

    pub fn feel(&self, host: &dyn ClientHost) {
        self.speed.store(speed_here(host).unwrap_or(1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn slow_down(&self, event: &mut MovementInputEvent) {
        let speed = f32::from_bits(self.speed.load(Ordering::Relaxed));
        if speed < 1.0 {
            event.forward *= speed;
            event.strafe *= speed;
            event.sprint = false;
        }
    }

    // --------- boots press the snow down ---------

    pub fn press(&self, host: &mut dyn ServerHost, uuid: u128) {
        let Some(player) = host.player(uuid) else {
            return;
        };
        let entity = player.entity();
        let Some(at) = entity.block_position(host) else {
            return;
        };
        if self.stood_at.lock().unwrap().insert(uuid, at) == Some(at) {
            return;
        }
        let boots = host.living(entity).and_then(|body| body.equipment(host, EquipmentSlot::Feet));
        let Some(level) = entity.level(host).filter(|_| boots.is_some()) else {
            return;
        };
        if let Some(pile) = snow_blocks::pile_at(host, level, at).filter(|pile| pile.layers > 1) {
            snow_blocks::lose_layer(host, level, at, pile);
        }
    }
}

fn speed_here(host: &dyn ClientHost) -> Option<f32> {
    let player = host.local_player()?;
    if player.abilities(host)?.flying {
        return None;
    }
    let level = host.client_session().client_level()?;
    let at = player.entity().block_position(host)?;
    let Pile { layers, old } = snow_blocks::pile_at(host, level, at)?;
    let slowdown = match layers {
        VERY_DEEP.. => VERY_DEEP_SLOWDOWN,
        DEEP.. => DEEP_SLOWDOWN,
        _ => 0.0,
    };
    Some(1.0 - if old { slowdown / 2.0 } else { slowdown })
}
