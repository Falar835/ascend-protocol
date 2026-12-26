use crate::finds::ground_finds;
use crate::ground::surface::Surface;
use crate::table::carving;
use crate::tools::knapping;
use mod_api::*;

const TOP: [i32; 3] = [0, 1, 0];

#[derive(Clone, Copy, PartialEq)]
enum Click {
    KeepOnBlock,
    Sharpen,
    Carve,
}

// --------- choosing ---------

fn meaning(host: &dyn Host, level: LevelRef, click: &BlockClick<'_>) -> Option<Click> {
    if knapping::can_sharpen(host, level, click) {
        return Some(Click::Sharpen);
    }
    if carving::can_carve(host, level, click) {
        return Some(Click::Carve);
    }
    let state = level.block_state(host, click.pos)?;
    let keeps = match Surface::of(host, state) {
        Some(Surface::Ground) => true,
        Some(Surface::Table) => click.hit.face == TOP,
        None => ground_finds::is_find(host, state),
    };
    keeps.then_some(Click::KeepOnBlock)
}

// --------- answering ---------

pub fn answer(side: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
    match side {
        HostSide::Client(host) => {
            let level = host.client_session().client_level();
            match level.and_then(|level| meaning(host, level, event.click)) {
                None => return Flow::Continue,
                Some(Click::KeepOnBlock) => *event.cancellation_result = InteractionResult::Consume,
                Some(_) => *event.cancellation_result = InteractionResult::Success,
            }
            Flow::Cancel
        }
        HostSide::Server(host) => {
            let level = host.player(event.click.player).and_then(|player| player.entity().level(host));
            let Some(level) = level else {
                return Flow::Continue;
            };
            let done = match meaning(host, level, event.click) {
                None => return Flow::Continue,
                Some(Click::KeepOnBlock) => {
                    *event.use_block = TriState::True;
                    *event.use_item = TriState::False;
                    return Flow::Continue;
                }
                Some(Click::Sharpen) => knapping::sharpen(host, level, event.click),
                Some(Click::Carve) => carving::carve(host, level, event.click),
            };
            *event.cancellation_result = match done {
                true => InteractionResult::SuccessServer,
                false => InteractionResult::Fail,
            };
            Flow::Cancel
        }
    }
}
