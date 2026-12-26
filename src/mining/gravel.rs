use mod_api::*;

const TABLE: &str = "minecraft:blocks/gravel";
const FLINT: &str = "minecraft:flint";

// --------- no flint ---------

pub fn remove_flint(event: &mut LootTableLoadEvent<'_>) {
    if event.id != TABLE {
        return;
    }
    let Some(pools) = event.table["pools"].as_array_mut() else {
        return;
    };
    for pool in pools {
        let Some(entries) = pool["entries"].as_array_mut() else {
            continue;
        };
        for entry in entries {
            let Some(choices) = entry["children"].as_array_mut() else {
                continue;
            };
            for choice in choices {
                if let Some(items) = choice["children"].as_array_mut() {
                    items.retain(|item| item["name"] != FLINT);
                }
            }
        }
    }
}
