use mod_api::{
    EntityRef, PermissionLevel, PlayerRef, RuntimeGenerator, RuntimeLevel, ServerHost,
};
use std::sync::Mutex;

const LEVEL: &str = "ascend_protocol:interior";
const ENTRY: [f64; 3] = [0.5, 65.0, 0.5];
const BUILD: [&str; 3] = [
    "fill -6 64 -6 6 70 6 minecraft:smooth_stone hollow",
    "fill -5 70 -5 5 70 5 minecraft:sea_lantern",
    "setblock 0 65 5 minecraft:crafting_table",
];
const TIMEOUT_TICKS: u32 = 200;

struct Visit {
    player: u128,
    from_level: String,
    from: [f64; 3],
    arrived: bool,
    built: bool,
    ticks: u32,
}

#[derive(Default)]
pub struct Interior {
    visit: Mutex<Option<Visit>>,
}

impl Interior {
    // --------- enter and leave ---------

    pub fn enter(&self, host: &mut dyn ServerHost, uuid: u128) -> &'static str {
        let Some(player) = host.player(uuid) else {
            return "Player not found";
        };
        let Some((from_level, from)) = whereabouts(host, player) else {
            return "Could not read player position";
        };
        if from_level == LEVEL {
            return "Already inside";
        }
        if !host.runtime_levels().is_open(LEVEL) {
            let level = RuntimeLevel::new("minecraft:overworld", RuntimeGenerator::Void, 0);
            if host.runtime_levels().open(LEVEL, level).is_err() {
                return "Could not open the interior";
            }
        }
        *self.visit.lock().unwrap() = Some(Visit {
            player: uuid,
            from_level,
            from,
            arrived: false,
            built: false,
            ticks: 0,
        });
        "Entering the building"
    }

    pub fn leave(&self, host: &mut dyn ServerHost, uuid: u128) -> &'static str {
        let mut visit = self.visit.lock().unwrap();
        let Some(player) = host.player(uuid) else {
            return "Player not found";
        };
        match visit.take_if(|visit| visit.player == uuid) {
            Some(back) => {
                player
                    .entity()
                    .teleport_to_level(host, &back.from_level, back.from, None);
                "Left the building"
            }
            None => "Not inside a building",
        }
    }

    // --------- build ---------

    pub fn tick(&self, host: &mut dyn ServerHost) {
        let mut slot = self.visit.lock().unwrap();
        let Some(visit) = slot.as_mut().filter(|visit| !visit.built) else {
            return;
        };
        visit.ticks += 1;
        let Some(player) = host.player(visit.player) else {
            return;
        };
        let entity = player.entity();
        if !visit.arrived {
            if host.runtime_levels().is_open(LEVEL) {
                visit.arrived = entity.teleport_to_level(host, LEVEL, ENTRY, None);
            }
        } else if whereabouts(host, player).is_some_and(|(level, _)| level == LEVEL) {
            visit.built = build(host, entity);
            entity.teleport_to_level(host, LEVEL, ENTRY, None);
        }
        if !visit.built && visit.ticks > TIMEOUT_TICKS {
            entity.teleport_to_level(host, &visit.from_level, visit.from, None);
            *slot = None;
        }
    }
}

fn build(host: &mut dyn ServerHost, entity: EntityRef) -> bool {
    let results = BUILD.map(|line| {
        entity.run_command_silent(
            host,
            &format!("execute in {LEVEL} run {line}"),
            PermissionLevel::Gamemasters,
        )
    });
    results[0]
}

fn whereabouts(host: &dyn ServerHost, player: PlayerRef) -> Option<(String, [f64; 3])> {
    let level = player.dimension(host)?.to_string();
    Some((level, player.entity().position(host)?))
}
