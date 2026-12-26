use crate::ground::placed_items;
use crate::table::woods;
use mod_api::{BlockState, Host};

#[derive(Clone, Copy, PartialEq)]
pub enum Surface {
    Ground,
    Table,
}

impl Surface {
    pub fn of(host: &dyn Host, state: BlockState) -> Option<Self> {
        let block = Some(state.block());
        if host.block_key(placed_items::BLOCK) == block {
            Some(Self::Ground)
        } else if woods::is_table(host, state.block()) {
            Some(Self::Table)
        } else {
            None
        }
    }

    pub fn height(self) -> f32 {
        if self == Self::Table { 1.0 } else { 0.0 }
    }
}
