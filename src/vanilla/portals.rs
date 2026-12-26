use mod_api::*;

const CLOSED: [&str; 2] = ["minecraft:the_nether", "minecraft:the_end"];

pub fn stay_home(event: &EntityTravelToDimensionEvent<'_>) -> Flow {
    if CLOSED.contains(&event.dimension) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
