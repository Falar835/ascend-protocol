use mod_api::*;

const LEAVES: [&str; 2] = ["minecraft:blocks/oak_leaves", "minecraft:blocks/dark_oak_leaves"];

// --------- no apples ---------

pub fn remove_apples(event: &mut LootTableLoadEvent<'_>) {
    if !LEAVES.contains(&event.id) {
        return;
    }
    let Some(pools) = event.table["pools"].as_array_mut() else {
        return;
    };
    for pool in pools.iter_mut() {
        if let Some(entries) = pool["entries"].as_array_mut() {
            entries.retain(|entry| entry["name"] != "minecraft:apple");
        }
    }
    pools.retain(|pool| pool["entries"].as_array().is_none_or(|entries| !entries.is_empty()));
}
