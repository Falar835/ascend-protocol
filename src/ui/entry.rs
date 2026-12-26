use crate::ui::icon::Icon;

#[derive(Clone, Copy, PartialEq)]
pub enum Entry {
    Inventory,
    Skills,
    Settings,
    Exit,
}

// --------- main menu, top to bottom ---------

pub const ENTRIES: [Entry; 4] =
    [Entry::Inventory, Entry::Skills, Entry::Settings, Entry::Exit];

impl Entry {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "Inventory",
            Self::Skills => "Skills",
            Self::Settings => "Settings",
            Self::Exit => "Exit",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Inventory => Icon::Bag,
            Self::Skills => Icon::Skills,
            Self::Settings => Icon::Gear,
            Self::Exit => Icon::Exit,
        }
    }
}
