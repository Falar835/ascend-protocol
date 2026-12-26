use crate::ui::canvas::Canvas;
use crate::ui::entry::Entry;
use crate::ui::icon::{Icon, draw_icon};
use crate::ui::frame::{Grip, Side};
use crate::ui::layout::{self, RADIUS, SMALL_RADIUS};
use crate::ui::panel::{ACCENT, WHITE, draw_border};
use crate::ui::settings::Settings;
use mod_api::ItemStack;

const TINT: u32 = 0x4080_C8FF;
const CIRCLE: u32 = 0xE80F_2A30;
const CIRCLE_ACTIVE: u32 = 0xFF1E_6E70;
const GLOW: u32 = 0x6638_E0D0;
const LABEL: u32 = 0xC80C_2126;
const PANEL: u32 = 0x990A_1418;
const ROW: u32 = 0x9012_343A;
const SLOT: u32 = 0xB00C_2126;
const SLOT_ACTIVE: u32 = 0xE01E_5558;
const SLOT_EDGE: u32 = 0x9038_E0D0;
const FADED: u32 = 0x6090_B0B8;
const CHOICE: u32 = 0xF80C_2126;
const COVER: u32 = 0xF00A_1418;
const TITLE_BAR: u32 = 0x600C_2126;
const RING: f32 = 1.5;
const LABEL_HEIGHT: f32 = 18.0;
const TITLE_HEIGHT: f32 = 22.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Normal,
    Active,
    Faded,
}

// --------- background ---------

pub fn draw_background(canvas: &mut Canvas, [width, height]: [f32; 2]) {
    canvas.fill([0.0, 0.0, width, height], TINT);
}

// --------- main menu ---------

pub fn draw_entry(canvas: &mut Canvas, entry: Entry, at: [f32; 2], label: bool, active: bool) {
    if label {
        let text_x = at[0] + RADIUS + 7.0;
        canvas.fill(label_rect(at, canvas.text_width(entry.name())), LABEL);
        canvas.text_middle(entry.name(), [text_x, at[1]], WHITE);
    }
    draw_circle(canvas, entry.icon(), at, RADIUS, active);
}

pub fn label_rect([x, y]: [f32; 2], text_width: f32) -> [f32; 4] {
    let width = RADIUS + 7.0 + text_width + 9.0;
    [x, y - LABEL_HEIGHT / 2.0, width, LABEL_HEIGHT]
}

fn draw_circle(canvas: &mut Canvas, icon: Icon, at: [f32; 2], radius: f32, active: bool) {
    let look = if active { Look::Active } else { Look::Normal };
    draw_round(canvas, icon, at, radius, look);
}

fn draw_round(canvas: &mut Canvas, icon: Icon, at: [f32; 2], radius: f32, look: Look) {
    let (background, edge, color) = match look {
        Look::Normal => (CIRCLE, ACCENT, ACCENT),
        Look::Active => (CIRCLE_ACTIVE, ACCENT, WHITE),
        Look::Faded => (LABEL, FADED, FADED),
    };
    canvas.disc(at, radius - RING / 2.0, background);
    canvas.ring(at, radius, RING, edge);
    draw_icon(canvas, icon, at, radius, color);
}

// --------- window ---------

pub fn draw_cover(canvas: &mut Canvas, rect: [f32; 4]) {
    canvas.fill(rect, COVER);
}

pub fn draw_window(
    canvas: &mut Canvas,
    entry: Entry,
    size: [f32; 2],
    close_hovered: bool,
    grip: Option<Grip>,
) {
    let panel = layout::panel(size);
    canvas.fill(panel, PANEL);
    draw_border(canvas, panel);
    draw_corner(canvas, size);
    if let Some(Grip::Resize(sides)) = grip {
        draw_edges(canvas, panel, sides);
    }
    let bar = if grip == Some(Grip::Move) { ROW } else { TITLE_BAR };
    canvas.fill([0.0, 0.0, size[0], layout::TITLE_BAR], bar);
    draw_title(canvas, entry);
    draw_circle(canvas, Icon::Close, layout::close(size), RADIUS, close_hovered);
}

fn draw_corner(canvas: &mut Canvas, [w, h]: [f32; 2]) {
    for reach in [4.0, 7.0] {
        canvas.line([[w - 2.0, h - reach], [w - reach, h - 2.0]], 1.0, ACCENT);
    }
}

fn draw_edges(canvas: &mut Canvas, [x, y, w, h]: [f32; 4], [across, down]: [Side; 2]) {
    match across {
        Side::Start => canvas.fill([x - 2.0, y - 2.0, 2.0, h + 4.0], WHITE),
        Side::End => canvas.fill([x + w, y - 2.0, 2.0, h + 4.0], WHITE),
        Side::Neither => {}
    }
    match down {
        Side::Start => canvas.fill([x - 2.0, y - 2.0, w + 4.0, 2.0], WHITE),
        Side::End => canvas.fill([x - 2.0, y + h, w + 4.0, 2.0], WHITE),
        Side::Neither => {}
    }
}

fn draw_title(canvas: &mut Canvas, entry: Entry) {
    let [x, y] = layout::TITLE;
    canvas.line([layout::CRUMB, [x, layout::CRUMB[1]]], RING, ACCENT);
    canvas.ring(layout::CRUMB, RADIUS + 2.0, 2.0, GLOW);
    draw_circle(canvas, entry.icon(), layout::CRUMB, RADIUS, true);
    let rect = [x, y, canvas.text_width(entry.name()) + 18.0, TITLE_HEIGHT];
    canvas.fill(rect, LABEL);
    draw_border(canvas, rect);
    canvas.text_middle(entry.name(), [x + 9.0, y + TITLE_HEIGHT / 2.0], WHITE);
}

// --------- shared parts ---------

pub fn draw_node(canvas: &mut Canvas, icon: Icon, at: [f32; 2], look: Look) {
    draw_round(canvas, icon, at, RADIUS, look);
}

pub fn text_center(canvas: &mut Canvas, text: &str, [x, middle]: [f32; 2], argb: u32) {
    let left = x - canvas.text_width(text) / 2.0;
    canvas.text_middle(text, [left, middle], argb);
}

pub fn draw_hint(canvas: &mut Canvas, size: [f32; 2], text: &str, state: &str) {
    let [x, y, w, h] = layout::hint(size);
    let middle = y + h / 2.0;
    canvas.fill([x, y, w, h], ROW);
    let left = x + w - 10.0 - canvas.text_width(state);
    canvas.text_middle(state, [left, middle], ACCENT);
    let text = shortened(canvas, text, left - x - 18.0);
    canvas.text_middle(&text, [x + 10.0, middle], WHITE);
}

fn shortened(canvas: &Canvas, text: &str, room: f32) -> String {
    if canvas.text_width(text) <= room {
        return text.into();
    }
    let mut start = text.to_string();
    while !start.is_empty() && canvas.text_width(&format!("{start}...")) > room {
        start.pop();
    }
    format!("{}...", start.trim_end())
}

pub fn draw_slot(canvas: &mut Canvas, rect: [f32; 4], stack: Option<&ItemStack>, active: bool) {
    let [x, y, w, h] = rect;
    let edge = if active { ACCENT } else { SLOT_EDGE };
    canvas.fill(rect, if active { SLOT_ACTIVE } else { SLOT });
    for side in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0]] {
        canvas.fill(side, edge);
    }
    for side in [[x, y + 1.0, 1.0, h - 2.0], [x + w - 1.0, y + 1.0, 1.0, h - 2.0]] {
        canvas.fill(side, edge);
    }
    if let Some(stack) = stack {
        let size = w * 8.0 / 11.0;
        let gap = (w - size) / 2.0;
        canvas.item(stack, [x + gap, y + gap], size);
    }
}

pub fn draw_tool(canvas: &mut Canvas, rect: [f32; 4], used: bool, active: bool) {
    let [x, y, w, h] = rect;
    let edge = if used || active { ACCENT } else { SLOT_EDGE };
    canvas.fill(rect, if used { CIRCLE_ACTIVE } else { SLOT });
    for side in [[x, y, w, 1.0], [x, y + h - 1.0, w, 1.0]] {
        canvas.fill(side, edge);
    }
    for side in [[x, y + 1.0, 1.0, h - 2.0], [x + w - 1.0, y + 1.0, 1.0, h - 2.0]] {
        canvas.fill(side, edge);
    }
}

pub fn draw_choice(canvas: &mut Canvas, name: &str, rect: [f32; 4], hovered: bool) {
    let [x, y, _, h] = rect;
    draw_border(canvas, rect);
    canvas.fill(rect, if hovered { CIRCLE_ACTIVE } else { CHOICE });
    canvas.text_middle(name, [x + 8.0, y + h / 2.0], WHITE);
}

// --------- settings ---------

pub fn draw_settings(
    canvas: &mut Canvas,
    size: [f32; 2],
    settings: &Settings,
    smaller_hovered: bool,
    larger_hovered: bool,
) {
    let [x, y, _, h] = layout::size_row(size);
    canvas.fill(layout::size_row(size), ROW);
    canvas.text_middle("UI size", [x + 10.0, y + h / 2.0], WHITE);
    let value = format!("{}%", settings.percent());
    let [value_x, value_y] = layout::size_value(size);
    let left = value_x - canvas.text_width(&value) / 2.0;
    canvas.text_middle(&value, [left, value_y], WHITE);
    for (icon, at, active, hovered) in [
        (Icon::Minus, layout::smaller(size), settings.can_shrink(), smaller_hovered),
        (Icon::Plus, layout::larger(size), settings.can_grow(), larger_hovered),
    ] {
        if active {
            draw_circle(canvas, icon, at, SMALL_RADIUS, hovered);
        }
    }
}
