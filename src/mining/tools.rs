use mod_api::*;

const SOFT: &str = "ascend_protocol:soft";
const NEEDS: [[&str; 2]; 3] = [
    ["minecraft:mineable/axe", "minecraft:axes"],
    ["minecraft:mineable/pickaxe", "minecraft:pickaxes"],
    ["ascend_protocol:needs_shovel", "minecraft:shovels"],
];

// --------- tool needed ---------

pub fn can_mine(host: &dyn Host, miner: LivingRef, state: BlockState) -> bool {
    let block = state.block();
    if host.block_in_tag(block, SOFT) == Some(true) {
        return true;
    }
    let mut needed = NEEDS
        .iter()
        .filter(|[blocks, _]| host.block_in_tag(block, blocks) == Some(true))
        .map(|[_, tools]| *tools)
        .peekable();
    needed.peek().is_none() || needed.any(|tools| holds(host, miner, tools))
}

pub fn holds(host: &dyn Host, miner: LivingRef, tools: &str) -> bool {
    let held = miner.hand_item(host, Hand::Main);
    held.is_some_and(|stack| is_in(host, &stack, tools))
}

pub fn is_in(host: &dyn Host, stack: &ItemStack, tools: &str) -> bool {
    item_in_tag(host, stack.item(), tools) == Some(true)
}

fn item_in_tag(host: &dyn Host, item: ItemKey, tag: &str) -> Option<bool> {
    let tags = host.tags();
    let key = tags.key(&Identifier::parse(tag).ok()?)?;
    tags.is_in_tag(item, key)
}
