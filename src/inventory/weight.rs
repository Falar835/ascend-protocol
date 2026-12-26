use mod_api::{Host, ItemStack};

// --------- weight of one item, 10 = 1 kg ---------

const WEIGHTS: [(&str, u32); 40] = [
    ("minecraft:stick", 2),
    ("ascend_protocol:pebble", 5),
    ("ascend_protocol:sharp_stone", 4),
    ("ascend_protocol:crude_axe", 6),
    ("ascend_protocol:crude_table", 28),
    ("ascend_protocol:salt", 27),
    ("ascend_protocol:salt_block", 108),
    ("minecraft:dirt", 70),
    ("minecraft:grass_block", 70),
    ("minecraft:coarse_dirt", 75),
    ("minecraft:mud", 90),
    ("minecraft:sand", 80),
    ("minecraft:gravel", 85),
    ("minecraft:snow_block", 20),
    ("minecraft:snowball", 2),
    ("minecraft:flint", 1),
    ("minecraft:stone", 130),
    ("minecraft:cobblestone", 80),
    ("minecraft:mossy_cobblestone", 81),
    ("minecraft:moss_block", 12),
    ("minecraft:deepslate", 140),
    ("minecraft:cobbled_deepslate", 90),
    ("minecraft:sandstone", 115),
    ("minecraft:basalt", 150),
    ("minecraft:packed_ice", 44),
    ("minecraft:ice", 46),
    ("minecraft:blue_ice", 46),
    ("minecraft:brittle_ice", 46),
    ("minecraft:icicle", 24),
    ("minecraft:powder_snow_bucket", 5),
    ("minecraft:snow", 1),
    ("minecraft:magma_block", 135),
    ("minecraft:obsidian", 120),
    ("minecraft:tuff", 100),
    ("ascend_protocol:scoria", 50),
    ("minecraft:blackstone", 140),
    ("minecraft:sulfur", 100),
    ("minecraft:oak_log", 37),
    ("minecraft:stripped_oak_log", 33),
    ("minecraft:oak_leaves", 1),
];

pub fn of_one(host: &dyn Host, stack: &ItemStack) -> u32 {
    let id = stack.item().id(host);
    let listed = WEIGHTS.iter().find(|(name, _)| *name == id);
    listed.map_or(0, |(_, weight)| *weight)
}

// --------- words ---------

pub fn number(weight: u32) -> String {
    match weight % 10 {
        0 => (weight / 10).to_string(),
        part => format!("{}.{part}", weight / 10),
    }
}
