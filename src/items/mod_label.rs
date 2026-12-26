use mod_api::*;

const LABEL: &str = "Ascend Protocol";
const ID_START: &str = "ascend_protocol:";
const COLOUR: &str = "#55C8FF";

fn is_ours(host: &dyn Host, stack: &ItemStack) -> bool {
    stack.item().id(host).starts_with(ID_START)
}

pub fn add_to_tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if !is_ours(host, event.stack) {
        return;
    }
    let mut label = Text::literal(LABEL);
    label.style.color = Some(COLOUR.into());
    let under_name = event.lines.len().min(1);
    event.lines.insert(under_name, (label, u32::MAX));
}

pub fn full_name(host: &dyn ClientHost, stack: &ItemStack) -> String {
    let name = host.hover_name(stack);
    if is_ours(host, stack) { format!("{name} [{LABEL}]") } else { name }
}
