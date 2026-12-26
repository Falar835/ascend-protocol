use mod_api::*;

pub const PEBBLE: &str = "ascend_protocol:pebble";
pub const SHARP_STONE: &str = "ascend_protocol:sharp_stone";
pub const CRUDE_AXE: &str = "ascend_protocol:crude_axe";
pub const SALT: &str = "ascend_protocol:salt";
pub const STICK: &str = "minecraft:stick";

const FLAT_TEMPLATE: &str = "minecraft:flint";
const AXE_TEMPLATE: &str = "minecraft:stone_axe";
const AXE_USES: i32 = 6;

// --------- setup ---------

pub fn declare(event: &mut ItemsEvent<'_>) {
    event.items.push(Item::new(PEBBLE, FLAT_TEMPLATE));
    event.items.push(Item::new(SHARP_STONE, FLAT_TEMPLATE));
    event.items.push(Item::new(SALT, FLAT_TEMPLATE));
    event.items.push(crude_axe());
}

fn crude_axe() -> Item {
    let mut axe = Item::new(CRUDE_AXE, AXE_TEMPLATE);
    axe.components.push(("minecraft:max_damage".into(), Some(Tag::Int(AXE_USES))));
    axe
}

// --------- stacks ---------

pub fn stack(host: &dyn Host, id: &str, count: u32) -> Option<ItemStack> {
    let item = host.item_key(&Identifier::parse(id).ok()?)?;
    ItemStack::new(item, count)
}

pub fn is(host: &dyn Host, stack: Option<&ItemStack>, id: &str) -> bool {
    stack.is_some_and(|stack| stack.item().id(host) == id)
}
