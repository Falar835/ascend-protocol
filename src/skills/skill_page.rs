use crate::ui::canvas::Canvas;
use crate::ui::icon::Icon;
use crate::ui::layout::{FOOTER, HEADER, RADIUS};
use crate::ui::menu::{Look, draw_hint, draw_node, text_center};
use crate::ui::panel::{ACCENT, WHITE};
use crate::skills::skills::{Known, SHOWN, SKILLS};

const PLANNED_FOR: [f32; 2] = [400.0, 247.0];
const PLACES: [[f32; 2]; SKILLS.len()] = [
    [90.0, 64.0],
    [170.0, 64.0],
    [250.0, 64.0],
    [90.0, 114.0],
    [170.0, 114.0],
    [250.0, 114.0],
    [90.0, 164.0],
    [170.0, 164.0],
    [250.0, 164.0],
    [340.0, 114.0],
];
const BRANCHES: [(&str, usize); 3] = [("Carry", 0), ("Craft", 3), ("Mind", 6)];
const BRANCH_X: f32 = 14.0;
const NAME_DROP: f32 = 21.0;
const LINK: f32 = 1.5;
const FADED: u32 = 0x6090_B0B8;
const SECRET: &str = "???";
const START_HINT: &str = "Point at a skill to read it, click to learn it";
const EMPTY_HINT: &str = "No skills yet";

pub fn place(index: usize, [w, h]: [f32; 2]) -> [f32; 2] {
    let [x, y] = PLACES[index];
    let wider = w / PLANNED_FOR[0];
    let taller = (h - HEADER - FOOTER) / (PLANNED_FOR[1] - HEADER - FOOTER);
    [x * wider, HEADER + (y - HEADER) * taller]
}

// --------- mainui ---------

pub fn draw(canvas: &mut Canvas, size: [f32; 2], known: Known, hovered: Option<usize>) {
    if SHOWN == 0 {
        return draw_hint(canvas, size, EMPTY_HINT, "");
    }
    for (name, first) in BRANCHES.into_iter().filter(|(_, first)| *first < SHOWN) {
        canvas.text_middle(name, [BRANCH_X, place(first, size)[1]], ACCENT);
    }
    for index in 0..SHOWN {
        for parent in SKILLS[index].parents {
            let color = if known.has(*parent) { ACCENT } else { FADED };
            draw_link(canvas, place(*parent, size), place(index, size), color);
        }
    }
    for index in 0..SHOWN {
        let at = place(index, size);
        let look = look(known, index, hovered == Some(index));
        draw_node(canvas, icon(index), at, look);
        let color = if look == Look::Faded { FADED } else { WHITE };
        text_center(canvas, shown_name(known, index), [at[0], at[1] + NAME_DROP], color);
    }
    match hovered {
        Some(index) => draw_hint(canvas, size, &describe(known, index), state(known, index)),
        None => draw_hint(canvas, size, START_HINT, ""),
    }
}

fn draw_link(canvas: &mut Canvas, from: [f32; 2], to: [f32; 2], argb: u32) {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let part = (RADIUS + 1.0) / dx.hypot(dy);
    let start = [from[0] + dx * part, from[1] + dy * part];
    let end = [to[0] - dx * part, to[1] - dy * part];
    canvas.line([start, end], LINK, argb);
}

fn look(known: Known, index: usize, hovered: bool) -> Look {
    if known.has(index) {
        Look::Active
    } else if !known.is_reached(index) {
        Look::Faded
    } else if hovered {
        Look::Active
    } else {
        Look::Normal
    }
}

fn icon(index: usize) -> Icon {
    match index {
        0..=2 => Icon::Bag,
        3..=5 => Icon::Craft,
        6..=8 => Icon::Mind,
        _ => Icon::Skills,
    }
}

// --------- words ---------

fn shown_name(known: Known, index: usize) -> &'static str {
    if is_secret(known, index) { SECRET } else { SKILLS[index].name }
}

fn is_secret(known: Known, index: usize) -> bool {
    SKILLS[index].hidden && !known.is_reached(index)
}

fn describe(known: Known, index: usize) -> String {
    if is_secret(known, index) {
        return SECRET.into();
    }
    let skill = &SKILLS[index];
    let later = if skill.adds.kinds == 0 { " (not working yet)" } else { "" };
    format!("{}: {}{later}", skill.name, skill.detail)
}

fn state(known: Known, index: usize) -> &'static str {
    if known.has(index) {
        "Learned"
    } else if known.is_reached(index) {
        "Click to learn"
    } else {
        "Locked"
    }
}
