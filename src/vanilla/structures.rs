use mod_api::*;

const EMPTY_SET: &str = r#"{"placement":{"type":"minecraft:random_spread","salt":0,"separation":8,"spacing":32},"structures":[]}"#;
const SETS: [&str; 21] = [
    "abandoned_camp",
    "ancient_cities",
    "buried_treasures",
    "desert_pyramids",
    "end_cities",
    "igloos",
    "jungle_temples",
    "mineshafts",
    "nether_complexes",
    "nether_fossils",
    "ocean_monuments",
    "ocean_ruins",
    "pillager_outposts",
    "ruined_portals",
    "shipwrecks",
    "strongholds",
    "swamp_huts",
    "trail_ruins",
    "trial_chambers",
    "villages",
    "woodland_mansions",
];

pub fn turn_off(event: &mut DataPackFilesEvent<'_>) {
    event.files.extend(SETS.iter().map(|set| empty_file(set)));
}

fn empty_file(set: &str) -> (String, Vec<u8>) {
    let name = format!("worldgen/structure_set/minecraft:{set}");
    (name, EMPTY_SET.as_bytes().to_vec())
}
