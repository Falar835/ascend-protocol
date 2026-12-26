use mod_api::{
    ClientHost, EntityRef, Host, LevelRef, LivingModelPosedEvent, MovementInputEvent, PlayerRef,
    ServerHost,
};
use std::sync::Mutex;

const UP_SPEED: f64 = 0.16;
const DOWN_SPEED: f64 = -0.14;
const REACH: f64 = 0.42;
const HALF_WIDTH: f64 = 0.3;
const HEIGHT: f64 = 1.8;
const SIDES: [[f64; 2]; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];

type Box3 = [f64; 6];

#[derive(Default)]
pub struct Climb {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    up: bool,
    hold: bool,
    gripping: bool,
    heights: [f32; 2],
    openings: Vec<Box3>,
    server_openings: Vec<Box3>,
}

impl Climb {
    // --------- input ---------

    pub fn read_input(&self, event: &MovementInputEvent) {
        let mut state = self.state.lock().unwrap();
        state.up = event.forward_key || event.jump;
        state.hold = event.sneak;
    }

    pub fn gripping(&self) -> bool {
        self.state.lock().unwrap().gripping
    }

    // --------- client movement ---------

    pub fn tick_client(&self, host: &mut dyn ClientHost, player: PlayerRef) {
        let mut state = self.state.lock().unwrap();
        let entity = player.entity();
        let grip = if can_climb(host, player) {
            find_grip(host, entity, state.gripping)
        } else {
            None
        };
        let openings = grip.as_ref().map(|grip| grip.openings.clone()).unwrap_or_default();
        if openings != state.openings && host.set_collision_exclusions(&openings).is_ok() {
            state.openings = openings;
        }
        let Some(grip) = grip else {
            state.gripping = false;
            return;
        };
        let previous = if state.gripping { state.heights[1] } else { grip.height };
        state.heights = [previous, grip.height];
        state.gripping = true;
        let [vx, _, vz] = entity.velocity(host).unwrap_or_default();
        let vy = match (state.hold, state.up) {
            (true, _) => 0.0,
            (false, true) => UP_SPEED,
            (false, false) => DOWN_SPEED,
        };
        host.set_local_player_velocity([vx, vy, vz]);
    }

    // --------- server ---------

    pub fn tick_server(&self, host: &mut dyn ServerHost, uuid: u128) {
        let mut state = self.state.lock().unwrap();
        let Some(player) = host.player(uuid) else {
            return;
        };
        let entity = player.entity();
        if state.gripping {
            entity.reset_fall_distance(host);
        }
        if state.openings != state.server_openings
            && entity.set_collision_exclusions(host, &state.openings).is_ok()
        {
            state.server_openings = state.openings.clone();
        }
    }

    // --------- player model ---------

    pub fn apply_to_model(&self, event: &mut LivingModelPosedEvent<'_>) {
        let state = self.state.lock().unwrap();
        if !state.gripping || !event.layer.starts_with("minecraft:player") {
            return;
        }
        let [from, to] = state.heights;
        let swing = ((from + (to - from) * event.entity.partial) * 4.0).sin();
        for (name, angle) in [
            ("right_arm", -2.2 + swing * 0.5),
            ("left_arm", -2.2 - swing * 0.5),
            ("right_leg", -0.7 - swing * 0.45),
            ("left_leg", -0.7 + swing * 0.45),
        ] {
            if let Some(mut limb) = event.model.pose_by_name(name) {
                limb.x_rot = angle;
                event.model.set_pose_by_name(name, limb);
            }
        }
    }
}

// --------- grip ---------

struct Grip {
    height: f32,
    openings: Vec<Box3>,
}

fn can_climb(host: &dyn ClientHost, player: PlayerRef) -> bool {
    let entity = player.entity();
    !host.local_is_flying()
        && !host.local_is_on_ground()
        && !host.local_is_fall_flying()
        && player.is_spectator(host) != Some(true)
        && entity.is_passenger(host) != Some(true)
        && entity.is_in_water(host) != Some(true)
}

fn find_grip(host: &dyn Host, entity: EntityRef, gripping: bool) -> Option<Grip> {
    let level = entity.level(host)?;
    let feet = entity.position(host)?;
    let [yaw, _] = entity.rotation(host)?;
    let inside_leaves = gripping
        && [0.0, 0.9, 1.7]
            .iter()
            .any(|up| is_leaves(host, level, cell([feet[0], feet[1] + up, feet[2]])));
    if !inside_leaves && !touches_tree(host, level, feet, yaw) {
        return None;
    }
    Some(Grip {
        height: feet[1] as f32,
        openings: leaves_around(host, level, feet),
    })
}

fn touches_tree(host: &dyn Host, level: LevelRef, feet: [f64; 3], yaw: f32) -> bool {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    SIDES
        .iter()
        .filter(|[x, z]| -sin * x + cos * z > 0.5)
        .flat_map(|[x, z]| {
            [0.05, 1.0].map(|up| cell([feet[0] + x * REACH, feet[1] + up, feet[2] + z * REACH]))
        })
        .any(|pos| in_tag(host, level, pos, "minecraft:logs") || is_leaves(host, level, pos))
}

fn leaves_around(host: &dyn Host, level: LevelRef, feet: [f64; 3]) -> Vec<Box3> {
    let reach = HALF_WIDTH + 0.25;
    let from = cell([feet[0] - reach, feet[1] - 0.4, feet[2] - reach]);
    let to = cell([feet[0] + reach, feet[1] + HEIGHT + 0.8, feet[2] + reach]);
    let mut openings = Vec::new();
    for y in from[1]..=to[1] {
        for x in from[0]..=to[0] {
            for z in from[2]..=to[2] {
                if is_leaves(host, level, [x, y, z]) {
                    let [x, y, z] = [x, y, z].map(f64::from);
                    openings.push([x, y, z, x + 1.0, y + 1.0, z + 1.0]);
                }
            }
        }
    }
    openings
}

// --------- blocks ---------

fn cell(at: [f64; 3]) -> [i32; 3] {
    at.map(|value| value.floor() as i32)
}

fn is_leaves(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    in_tag(host, level, pos, "minecraft:leaves")
}

fn in_tag(host: &dyn Host, level: LevelRef, pos: [i32; 3], tag: &str) -> bool {
    level
        .block(host, pos)
        .and_then(|block| host.block_in_tag(block, tag))
        .unwrap_or(false)
}
