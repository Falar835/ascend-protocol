use crate::trees::landing;
use crate::trees::tilt::{Hinge, direction_from};
use crate::trees::tree::{self, Part, Pos};
use mod_api::*;
use std::collections::HashSet;
use std::sync::Mutex;

const DISPLAY: &str = "minecraft:block_display";
pub const TAG: &str = "ascend_falling_tree";
const CRACK_SOUND: &str = "minecraft:block.wood.break";
const CREAK_SOUND: &str = "minecraft:entity.zombie.attack_wooden_door";
const START_ANGLE: f64 = 0.04;
const PULL: f64 = 0.12;
const STEP_TICKS: u32 = 2;
const REST_TICKS: u32 = 12;
const CHECK_FROM: f64 = 0.6;
const LOWEST_ANGLE: f64 = 2.2;
const VIEW_RANGE: f32 = 4.0;

struct Fall {
    level: LevelRef,
    hinge: Hinge,
    parts: Vec<Part>,
    own: HashSet<Pos>,
    displays: Vec<(DisplayRef, Pos)>,
    drops: Vec<(Pos, ItemStack)>,
    pull: f64,
    angle: f64,
    speed: f64,
    ticks: u32,
    rest: u32,
}

#[derive(Default)]
pub struct Falling {
    falls: Mutex<Vec<Fall>>,
}

impl Falling {
    // --------- cutting ---------

    pub fn cut(&self, host: &mut dyn ServerHost, cut: Pos, state: BlockState) {
        let Some(player) = host.acting_player() else {
            return;
        };
        if let Some(fall) = start(host, player, cut, state) {
            self.falls.lock().unwrap().push(fall);
        }
    }

    // --------- every tick ---------

    pub fn tick(&self, host: &mut dyn ServerHost, level: LevelRef) {
        let mut falls = self.falls.lock().unwrap();
        for fall in falls.iter_mut().filter(|fall| fall.level == level) {
            fall.tick(host);
        }
        let done = |fall: &mut Fall| fall.level == level && fall.rest >= REST_TICKS;
        let landed: Vec<Fall> = falls.extract_if(.., done).collect();
        drop(falls);
        for fall in landed {
            fall.finish(host);
        }
    }

    pub fn finish_all(&self, host: &mut dyn ServerHost) {
        let falls = std::mem::take(&mut *self.falls.lock().unwrap());
        for mut fall in falls {
            while fall.rest == 0 {
                fall.move_on(host);
            }
            fall.finish(host);
        }
    }
}

// --------- starting ---------

fn start(host: &mut dyn ServerHost, player: PlayerRef, cut: Pos, state: BlockState) -> Option<Fall> {
    let level = player.level(host)?;
    let dimension = player.dimension(host)?.to_string();
    let parts = tree::find(host, level, cut, state)?;
    let [yaw, _] = player.entity().rotation(host)?;
    let hinge = Hinge::new(cut, direction_from(yaw));
    let drops = match player.is_creative(host) {
        Some(true) => Vec::new(),
        _ => roll_drops(host, level, player, cut, &parts),
    };
    let displays = show(host, &dimension, &hinge, &parts);
    clear(host, level, cut, &parts);
    level.play_sound(host, CRACK_SOUND, hinge.at, SoundSource::Blocks, 2.0, 0.6);
    level.play_sound(host, CREAK_SOUND, hinge.at, SoundSource::Blocks, 0.5, 0.5);
    let tall = parts.iter().map(|part| part.pos[1] - cut[1] + 1).max()?;
    Some(Fall {
        level,
        hinge,
        own: parts.iter().map(|part| part.pos).collect(),
        parts,
        displays,
        drops,
        pull: PULL / f64::from(tall),
        angle: START_ANGLE,
        speed: 0.0,
        ticks: 0,
        rest: 0,
    })
}

fn roll_drops(
    host: &mut dyn ServerHost,
    level: LevelRef,
    player: PlayerRef,
    cut: Pos,
    parts: &[Part],
) -> Vec<(Pos, ItemStack)> {
    let mut drops = Vec::new();
    for part in parts.iter().filter(|part| part.pos != cut) {
        let rolled = level.block_drops(host, part.pos, None, Some(player.entity()));
        let stacks = rolled.ok().flatten().unwrap_or_default();
        drops.extend(stacks.into_iter().map(|stack| (part.pos, stack)));
    }
    drops
}

fn show(
    host: &mut dyn ServerHost,
    dimension: &str,
    hinge: &Hinge,
    parts: &[Part],
) -> Vec<(DisplayRef, Pos)> {
    parts
        .iter()
        .filter(|part| part.visible)
        .filter_map(|part| Some((show_part(host, dimension, hinge, part)?, part.pos)))
        .collect()
}

fn show_part(
    host: &mut dyn ServerHost,
    dimension: &str,
    hinge: &Hinge,
    part: &Part,
) -> Option<DisplayRef> {
    let id = host.summon(dimension, DISPLAY, hinge.at, Compound::new())?;
    let entity = host.entity(id)?;
    let display = host.display(entity)?;
    entity.add_tag(host, TAG);
    display.set_block_state(host, part.state);
    display.set_view_range(host, VIEW_RANGE);
    display.set_transformation(host, hinge.transformation(part.pos, 0.0));
    Some(display)
}

fn clear(host: &mut dyn ServerHost, level: LevelRef, cut: Pos, parts: &[Part]) {
    for part in parts.iter().filter(|part| part.pos != cut) {
        level.remove_block(host, part.pos, false);
    }
}

// --------- moving ---------

impl Fall {
    fn tick(&mut self, host: &mut dyn ServerHost) {
        self.ticks += 1;
        if self.rest > 0 {
            self.rest += 1;
            return;
        }
        self.move_on(host);
        if self.rest > 0 || self.ticks % STEP_TICKS == 1 {
            self.draw(host);
        }
        if self.rest > 0 {
            landing::hit(host, self.level, &self.hinge, &self.parts, self.angle);
        }
    }

    fn move_on(&mut self, host: &dyn Host) {
        self.speed += self.pull * self.angle.sin();
        let next = self.angle + self.speed;
        if next >= LOWEST_ANGLE || (next > CHECK_FROM && self.touches(host, next)) {
            self.rest = 1;
        } else {
            self.angle = next;
        }
    }

    fn touches(&self, host: &dyn Host, angle: f64) -> bool {
        self.parts.iter().filter(|part| part.log).any(|part| {
            let pos = self.hinge.centre(part.pos, angle).map(|v| v.floor() as i32);
            !self.own.contains(&pos) && landing::is_ground(host, self.level, pos)
        })
    }

    fn draw(&self, host: &mut dyn ServerHost) {
        for (display, pos) in &self.displays {
            display.set_interpolation_duration(host, STEP_TICKS as i32);
            display.set_start_interpolation(host, 0);
            display.set_transformation(host, self.hinge.transformation(*pos, self.angle));
        }
    }

    // --------- ending ---------

    fn finish(self, host: &mut dyn ServerHost) {
        for (display, _) in &self.displays {
            display.entity().discard(host);
        }
        landing::scatter(host, self.level, &self.hinge, self.drops, self.angle);
    }
}
