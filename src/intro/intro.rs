use crate::intro::camera;
use crate::player::chip::ChipState;
use crate::ui::panel::{ACCENT, SIZE, draw_panel};
use crate::player::pose::Pose;
use mod_api::{CameraPoseEvent, ClientHost, DrawContext, ServerHost};
use std::sync::Mutex;
use std::time::Instant;

const CHIP_START: f32 = 2.2;
const CHIP_LANDS: f32 = 4.0;
const PULSE_SECONDS: f32 = 0.7;
const LINK_AT: f32 = 4.3;
const LINK_SECONDS: f32 = 1.8;
const TITLE_AT: f32 = 7.5;
const END: f32 = 11.0;
const SEEN_TAG: &str = "ascend_intro_seen";

#[derive(Default)]
pub struct Intro {
    waiting: Mutex<Option<u128>>,
    finished: Mutex<Option<u128>>,
    started: Mutex<Option<(Instant, u128)>>,
    body_yaw: Mutex<Option<f32>>,
}

impl Intro {
    // --------- once per world ---------

    pub fn greet(&self, host: &dyn ServerHost, uuid: u128) {
        let tags = host.player(uuid).and_then(|player| player.entity().tags(host));
        if tags.is_some_and(|tags| !tags.iter().any(|tag| tag == SEEN_TAG)) {
            *self.waiting.lock().unwrap() = Some(uuid);
        }
    }

    pub fn remember(&self, host: &mut dyn ServerHost) {
        let mut finished = self.finished.lock().unwrap();
        let player = finished.and_then(|uuid| host.player(uuid));
        if let Some(player) = player {
            player.entity().add_tag(host, SEEN_TAG);
            *finished = None;
        }
    }

    // --------- timeline ---------

    pub fn tick(&self, host: &dyn ClientHost, pose: &Pose) {
        self.start_when_ready(host, pose);
        let mut started = self.started.lock().unwrap();
        let ended = started.take_if(|(at, _)| at.elapsed().as_secs_f32() >= END);
        if let Some((_, player)) = ended {
            *self.finished.lock().unwrap() = Some(player);
            pose.lower();
        }
    }

    fn start_when_ready(&self, host: &dyn ClientHost, pose: &Pose) {
        if !host.playing() {
            return;
        }
        let local = host.local_player().and_then(|player| player.entity().known_uuid(host));
        let mut waiting = self.waiting.lock().unwrap();
        if let Some(player) = waiting.take_if(|player| Some(*player) == local) {
            *self.started.lock().unwrap() = Some((Instant::now(), player));
            *self.body_yaw.lock().unwrap() = None;
            pose.raise();
        }
    }

    pub fn cancel(&self, pose: &Pose) {
        *self.waiting.lock().unwrap() = None;
        if self.started.lock().unwrap().take().is_some() {
            pose.lower();
        }
    }

    pub fn time(&self) -> Option<f32> {
        let started = *self.started.lock().unwrap();
        started
            .map(|(at, _)| at.elapsed().as_secs_f32())
            .filter(|time| *time < END)
    }

    pub fn chip(&self) -> Option<ChipState> {
        self.time().map(|time| ChipState {
            distance: (1.0 - time / CHIP_LANDS).max(0.0).powf(1.5) * CHIP_START,
            pulse: ((time - CHIP_LANDS) / PULSE_SECONDS).clamp(0.0, 1.0),
            link: ((time - LINK_AT) / LINK_SECONDS).clamp(0.0, 1.0),
        })
    }

    // --------- camera ---------

    pub fn follow_body(&self, yaw: f32) {
        *self.body_yaw.lock().unwrap() = Some(yaw);
    }

    pub fn move_camera(&self, host: &dyn ClientHost, event: &mut CameraPoseEvent<'_>) {
        if let (Some(time), Some(chip)) = (self.time(), self.chip()) {
            let body_yaw = *self.body_yaw.lock().unwrap();
            camera::film(host, event, time, END, chip.distance, body_yaw);
        }
    }

    // --------- mainui ---------

    pub fn draw(&self, draw: &mut dyn DrawContext) {
        let Some(time) = self.time() else {
            return;
        };
        let [width, height] = draw.size();
        let bar = (height * 0.12).floor();
        draw.fill([0.0, 0.0, width, bar], 0xFF00_0000);
        draw.fill([0.0, height - bar, width, bar], 0xFF00_0000);
        if time >= TITLE_AT {
            let [_, y] = draw_panel(draw);
            centered(draw, "ASCEND PROTOCOL", y + SIZE[1] / 2.0, ACCENT, 2.0);
        } else if time >= CHIP_LANDS {
            centered(draw, "Initializing Ascend Protocol", height * 0.7, 0xFFFF_FFFF, 1.0);
        }
    }
}

fn centered(draw: &mut dyn DrawContext, text: &str, y: f32, argb: u32, scale: f32) {
    let x = (draw.size()[0] - draw.text_width(text) * scale) / 2.0;
    draw.text_scaled(text, [x, y], argb, true, scale);
}
