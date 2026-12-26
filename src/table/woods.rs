use mod_api::*;

pub struct Wood {
    pub bare_log: &'static str,
    pub table: &'static str,
}

// --------- every wood a table can be carved from ---------

pub const WOODS: [Wood; 1] = [Wood {
    bare_log: "minecraft:stripped_oak_log",
    table: "ascend_protocol:crude_table",
}];

pub fn table_from(host: &dyn Host, log: BlockState) -> Option<BlockState> {
    let id = log.block().id(host);
    let wood = WOODS.iter().find(|wood| wood.bare_log == id)?;
    host.block_state_default(host.block_key(wood.table)?)
}

pub fn is_table(host: &dyn Host, block: BlockKey) -> bool {
    WOODS.iter().any(|wood| host.block_key(wood.table) == Some(block))
}
