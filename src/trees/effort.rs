use crate::trees::tree::{self, Pos};
use mod_api::*;
use std::sync::Mutex;

const CURVE: f32 = 0.6;
const REMEMBER_TICKS: i64 = 20;

struct Known {
    server: bool,
    player: u32,
    pos: Pos,
    time: i64,
    slowdown: f32,
}

#[derive(Default)]
pub struct Effort {
    known: Mutex<Vec<Known>>,
}

impl Effort {
    // --------- slowdown ---------

    pub fn slowdown(
        &self,
        host: &dyn Host,
        level: LevelRef,
        who: (bool, u32),
        pos: Pos,
        state: BlockState,
    ) -> f32 {
        let time = level.game_time(host).unwrap_or_default();
        if let Some(slowdown) = self.remembered(who, pos, time) {
            return slowdown;
        }
        let slowdown = slowdown_for(tree::count_logs(host, level, pos, state));
        self.remember(Known { server: who.0, player: who.1, pos, time, slowdown });
        slowdown
    }

    // --------- memory ---------

    fn remembered(&self, who: (bool, u32), pos: Pos, time: i64) -> Option<f32> {
        let known = self.known.lock().unwrap();
        let found = known.iter().find(|k| (k.server, k.player) == who && k.pos == pos)?;
        (0..REMEMBER_TICKS).contains(&(time - found.time)).then_some(found.slowdown)
    }

    fn remember(&self, new: Known) {
        let mut known = self.known.lock().unwrap();
        known.retain(|k| (k.server, k.player) != (new.server, new.player));
        known.push(new);
    }
}

// --------- curve ---------

fn slowdown_for(logs: usize) -> f32 {
    1.0 + (logs.saturating_sub(1) as f32).powf(CURVE)
}
