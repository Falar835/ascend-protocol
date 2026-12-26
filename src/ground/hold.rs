use mod_api::{ClickInput, KeyAction};
use std::sync::Mutex;

const TICKS_BETWEEN: u32 = 4;
const SHIFT: u32 = 1;

#[derive(Clone, Copy, PartialEq)]
pub enum Amount {
    One,
    All,
}

#[derive(Default)]
struct State {
    held: bool,
    waiting: Option<Amount>,
    rest: u32,
}

#[derive(Default)]
pub struct Hold {
    state: Mutex<State>,
}

impl Hold {
    // --------- key ---------

    pub fn key(&self, action: KeyAction, modifiers: u32) {
        let mut state = self.state.lock().unwrap();
        match action {
            KeyAction::Press if modifiers & SHIFT != 0 => {
                state.held = false;
                state.waiting = Some(Amount::All);
            }
            KeyAction::Press => {
                state.held = true;
                state.waiting = Some(Amount::One);
            }
            KeyAction::Release => state.held = false,
            _ if state.held => state.waiting = Some(Amount::One),
            _ => {}
        }
    }

    // --------- pace ---------

    pub fn tick(&self) -> Option<Amount> {
        let mut state = self.state.lock().unwrap();
        state.rest = state.rest.saturating_sub(1);
        if state.rest > 0 {
            return None;
        }
        let amount = state.waiting.take()?;
        state.rest = TICKS_BETWEEN;
        Some(amount)
    }

    // --------- stopping ---------

    pub fn stop_on_click(&self, input: &ClickInput) {
        if input.attack_down || input.use_down || input.attack_clicks > 0 || input.use_clicks > 0 {
            self.stop();
        }
    }

    pub fn stop(&self) {
        let mut state = self.state.lock().unwrap();
        state.held = false;
        state.waiting = None;
    }
}
