use mod_api::LivingModelPosedEvent;
use std::sync::Mutex;
use std::time::Instant;

const RAISE_SECONDS: f32 = 0.35;

#[derive(Default)]
pub struct Pose {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    raised: bool,
    changed: Option<Instant>,
}

impl Pose {
    // --------- state ---------

    pub fn raise(&self) {
        self.set(true);
    }

    pub fn lower(&self) {
        self.set(false);
    }

    pub fn is_up(&self) -> bool {
        self.progress() >= 1.0
    }

    pub fn progress(&self) -> f32 {
        let state = self.state.lock().unwrap();
        let Some(changed) = state.changed else {
            return 0.0;
        };
        let t = (changed.elapsed().as_secs_f32() / RAISE_SECONDS).min(1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        if state.raised { eased } else { 1.0 - eased }
    }

    fn set(&self, raised: bool) {
        let mut state = self.state.lock().unwrap();
        if state.raised != raised {
            state.raised = raised;
            state.changed = Some(Instant::now());
        }
    }

    // --------- player model ---------

    pub fn apply_to_model(&self, event: &mut LivingModelPosedEvent<'_>) {
        let progress = self.progress();
        if progress <= 0.0 || !event.layer.starts_with("minecraft:player") {
            return;
        }
        if let Some(mut arm) = event.model.pose_by_name("left_arm") {
            arm.x_rot += (-1.5 - arm.x_rot) * progress;
            arm.y_rot += (0.35 - arm.y_rot) * progress;
            event.model.set_pose_by_name("left_arm", arm);
        }
    }
}
