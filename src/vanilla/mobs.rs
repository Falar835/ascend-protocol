use mod_api::*;

const VANILLA_START: &str = "minecraft:";
const OTHER_MOBS: [&str; 4] = [
    "minecraft:villager",
    "minecraft:iron_golem",
    "minecraft:snow_golem",
    "minecraft:copper_golem",
];

pub fn keep_out(host: &dyn Host, event: &EntityJoinLevelEvent<'_>) -> Flow {
    if !event.loaded_from_disk && is_vanilla_mob(host, event.kind) {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn is_vanilla_mob(host: &dyn Host, kind: &str) -> bool {
    let is_mob = group_of(host, kind).is_some_and(|group| group != MobCategory::Misc);
    kind.starts_with(VANILLA_START) && (is_mob || OTHER_MOBS.contains(&kind))
}

fn group_of(host: &dyn Host, kind: &str) -> Option<MobCategory> {
    let keys = host.entity_type_keys();
    keys.into_iter().find(|key| key.id(host) == kind)?.category(host)
}
