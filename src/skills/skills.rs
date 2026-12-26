use crate::inventory::storage::Limits;
use mod_api::{
    AttachmentCodec, AttachmentError, AttachmentType, Compound, Holder, Host, ServerHost, Tag,
};

pub const START: Limits = Limits { kinds: 60, weight: 10_000 };
pub const SHOWN: usize = 3;

const KEY: &str = "known";

pub struct Skill {
    pub name: &'static str,
    pub detail: &'static str,
    pub adds: Limits,
    pub parents: &'static [usize],
    pub hidden: bool,
}

// --------- the tree ---------

pub const SKILLS: [Skill; 10] = [
    carry("Pockets", "+10 kinds, +200 kg", 10, 2_000, &[]),
    carry("Belt", "+20 kinds, +500 kg", 20, 5_000, &[0]),
    carry("Back Frame", "+30 kinds, +1000 kg", 30, 10_000, &[1]),
    skill("Nimble Fingers", "2x2 crafting by hand", &[]),
    skill("Workbench", "Build a 3x3 crafting table", &[3]),
    skill("System Craft", "3x3 crafting inside the system", &[4]),
    skill("Memory", "Keep the recipes you have seen", &[]),
    skill("Insight", "Hints for recipes you are close to", &[6]),
    secret("Old Knowledge", "The system shares what it was hiding", &[7]),
    secret("Evolution", "The step from monkey to human", &[2, 5, 8]),
];

const NOTHING: Limits = Limits { kinds: 0, weight: 0 };

const fn carry(
    name: &'static str,
    detail: &'static str,
    kinds: u32,
    weight: u32,
    parents: &'static [usize],
) -> Skill {
    Skill { name, detail, adds: Limits { kinds, weight }, parents, hidden: false }
}

const fn skill(name: &'static str, detail: &'static str, parents: &'static [usize]) -> Skill {
    Skill { name, detail, adds: NOTHING, parents, hidden: false }
}

const fn secret(name: &'static str, detail: &'static str, parents: &'static [usize]) -> Skill {
    Skill { name, detail, adds: NOTHING, parents, hidden: true }
}

// --------- what a player knows ---------

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Known(pub u32);

impl Known {
    pub fn has(self, index: usize) -> bool {
        self.0 & (1 << index) != 0
    }

    pub fn can_learn(self, index: usize) -> bool {
        index < SHOWN && !self.has(index) && self.is_reached(index)
    }

    pub fn is_reached(self, index: usize) -> bool {
        SKILLS[index].parents.iter().all(|parent| self.has(*parent))
    }

    pub fn limits(self) -> Limits {
        let learned = (0..SHOWN).filter(|index| self.has(*index));
        learned.map(|index| SKILLS[index].adds).fold(START, |total, adds| Limits {
            kinds: total.kinds + adds.kinds,
            weight: total.weight + adds.weight,
        })
    }
}

// --------- saved with the player ---------

static SAVED: AttachmentType<Known> = AttachmentType {
    namespace: "ascend_protocol",
    name: "skills",
    default: Known::default,
    codec: Some(AttachmentCodec { encode, decode }),
    copy_on_death: true,
    sync: true,
};

fn encode(known: &Known) -> Result<Compound, AttachmentError> {
    Ok([(KEY.into(), Tag::Int(known.0 as i32))].into())
}

fn decode(data: &Compound) -> Result<Known, AttachmentError> {
    match data.get(&KEY.into()) {
        Some(Tag::Int(known)) => Ok(Known(*known as u32)),
        _ => Err(AttachmentError::Decode),
    }
}

pub fn known(host: &mut dyn Host, player: u128) -> Known {
    SAVED.get(host, Holder::Player(player)).unwrap_or_default()
}

pub fn learn(host: &mut dyn ServerHost, player: u128, index: usize) {
    let known = known(host, player);
    if known.can_learn(index) {
        let _ = SAVED.set(host, Holder::Player(player), Known(known.0 | 1 << index));
    }
}

pub fn forget_all(host: &mut dyn ServerHost, player: u128) {
    let _ = SAVED.set(host, Holder::Player(player), Known::default());
}
