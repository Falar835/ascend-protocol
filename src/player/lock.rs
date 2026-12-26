use mod_api::{ClickInput, ClientHost, MovementInputEvent, PlayerRef, ScreenOpening};
use std::sync::atomic::{AtomicBool, Ordering};

const BLOCKED_SCREENS: [&str; 7] = [
    "paused",
    "inventory",
    "creative",
    "chat",
    "advancements",
    "stats",
    "options",
];

// --------- movement ---------

pub fn stop_movement(event: &mut MovementInputEvent) {
    event.forward = 0.0;
    event.strafe = 0.0;
    event.jump = false;
    event.sneak = false;
    event.forward_key = false;
    event.backward_key = false;
    event.left_key = false;
    event.right_key = false;
    event.sprint = false;
}

pub fn hold_still(host: &mut dyn ClientHost, player: PlayerRef, climbing: bool) {
    let airborne = climbing || host.local_is_flying() || host.local_is_fall_flying();
    let [_, vy, _] = player.entity().velocity(host).unwrap_or_default();
    let fall = if airborne { 0.0 } else { vy.min(0.0) };
    host.set_local_player_velocity([0.0, fall, 0.0]);
}

// --------- clicks ---------

pub fn without_clicks(input: ClickInput) -> ClickInput {
    ClickInput {
        attack_clicks: 0,
        use_clicks: 0,
        attack_down: false,
        use_down: false,
        ..input
    }
}

// --------- screens ---------

#[derive(Default)]
pub struct ScreenBlock {
    pointer_lost: AtomicBool,
}

impl ScreenBlock {
    pub fn cancel(&self) -> ScreenOpening {
        self.pointer_lost.store(true, Ordering::Relaxed);
        ScreenOpening::Cancel
    }

    pub fn take_pointer_back(&self, host: &mut dyn ClientHost) {
        if self.pointer_lost.swap(false, Ordering::Relaxed) && host.playing() {
            host.set_mouse_grabbed(true);
        }
    }
}

pub fn is_normal_inventory(id: &str) -> bool {
    matches!(id, "inventory" | "creative")
}

pub fn blocks_screen(id: &str) -> bool {
    BLOCKED_SCREENS.contains(&id)
}
