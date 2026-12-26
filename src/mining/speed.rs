use crate::mining::tools;
use crate::trees::effort::Effort;
use mod_api::*;

// --------- break speed ---------

pub fn change(host: &HostSide, effort: &Effort, event: &mut PlayerBreakSpeedEvent) -> Flow {
    let slowdown = match host {
        HostSide::Server(host) => slowdown(&**host, true, effort, event),
        HostSide::Client(host) => slowdown(&**host, false, effort, event),
    };
    match slowdown {
        Some(Slowdown::Blocked) => Flow::Cancel,
        Some(Slowdown::Slower(times)) => {
            event.new_speed /= times;
            Flow::Continue
        }
        None => Flow::Continue,
    }
}

enum Slowdown {
    Blocked,
    Slower(f32),
}

fn slowdown(
    host: &dyn Host,
    server: bool,
    effort: &Effort,
    event: &PlayerBreakSpeedEvent,
) -> Option<Slowdown> {
    let entity = host.entity(event.player)?;
    let miner = host.living(entity)?;
    let level = entity.level(host)?;
    let state = level.block_state(host, event.pos)?;
    if !tools::can_mine(host, miner, state) {
        return Some(Slowdown::Blocked);
    }
    let who = (server, event.player);
    Some(Slowdown::Slower(effort.slowdown(host, level, who, event.pos, state)))
}
