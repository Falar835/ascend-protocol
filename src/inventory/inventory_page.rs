use crate::items::mod_label;
use crate::ui::canvas::Canvas;
use crate::inventory::inventory::{self, FIRST_STORED, LEFT_HAND, RIGHT_HAND, stored_index};
use crate::inventory::storage::{Limits, Storage};
use crate::inventory::weight;
use crate::ui::layout::FOOTER;
use crate::ui::menu::{draw_hint, draw_slot, text_center};
use crate::ui::panel::{ACCENT, WHITE};
use mod_api::{ClientHost, ItemStack};

const SIZE: f32 = 32.0;
const CELL: f32 = 28.0;
const STEP: f32 = 31.0;
const SIDE: f32 = 14.0;
const HAND_GAP: f32 = 48.0;
const HANDS_TOP: f32 = 57.0;
const TITLE: f32 = 123.0;
const STORAGE_TOP: f32 = 134.0;
const BAR_WIDTH: f32 = 2.0;
const BAR_BACK: u32 = 0x6090_B0B8;
const NEARLY_FULL: u64 = 90;
const RED: u32 = 0xFFFF_5555;
const NOTHING_FOUND: &str = "No item with that name";
const EMPTY_HINT: &str = "Drag to move an item, right-click for more";

// --------- slots ---------

#[derive(Clone, Copy)]
pub struct Bag<'a> {
    pub storage: &'a Storage,
    pub limits: Limits,
    pub order: &'a [u32],
    pub searching: bool,
    pub row: u32,
    pub size: [f32; 2],
}

impl Bag<'_> {
    fn cells(&self) -> u32 {
        match self.searching {
            true => self.order.len() as u32,
            false => self.storage.slot_count(),
        }
    }

    fn stored_at(&self, cell: u32) -> u32 {
        self.order.get(cell as usize).copied().unwrap_or(cell)
    }

    fn rows(&self) -> u32 {
        self.cells().div_ceil(self.columns())
    }

    fn columns(&self) -> u32 {
        fitting(self.size[0] - SIDE * 2.0)
    }

    fn shown_rows(&self) -> u32 {
        fitting(self.size[1] - FOOTER - STORAGE_TOP)
    }

    fn middle(&self) -> f32 {
        self.size[0] / 2.0
    }

    fn first_row(&self) -> u32 {
        self.row.min(self.last_row())
    }

    pub fn last_row(&self) -> u32 {
        self.rows().saturating_sub(self.shown_rows())
    }

    pub fn stack(&self, host: &dyn ClientHost, slot: u32) -> Option<ItemStack> {
        match stored_index(slot) {
            Some(index) => self.storage.everything_at(index),
            None => inventory::seen_stack(host, slot),
        }
    }

    pub fn has_room_for(&self, host: &dyn ClientHost, stack: &ItemStack) -> bool {
        self.storage.room_for(host, self.limits, stack) > 0
    }
}

fn fitting(room: f32) -> u32 {
    ((room + STEP - CELL) / STEP).max(1.0) as u32
}

fn length(cells: u32) -> f32 {
    cells as f32 * STEP - STEP + CELL
}

pub fn slots(bag: Bag<'_>) -> Vec<(u32, [f32; 4])> {
    let hand = |side: f32| [bag.middle() + side * HAND_GAP - SIZE / 2.0, HANDS_TOP, SIZE, SIZE];
    let mut slots = vec![(LEFT_HAND, hand(-1.0)), (RIGHT_HAND, hand(1.0))];
    let left = bag.middle() - length(bag.columns()) / 2.0;
    let first = bag.first_row() * bag.columns();
    let shown = first..bag.cells().min(first + bag.shown_rows() * bag.columns());
    slots.extend(shown.zip(0..).map(|(place, cell)| {
        let (column, row) = (cell % bag.columns(), cell / bag.columns());
        let x = left + column as f32 * STEP;
        (FIRST_STORED + bag.stored_at(place), [x, STORAGE_TOP + row as f32 * STEP, CELL, CELL])
    }));
    slots
}

// --------- mainui ---------

pub fn draw(
    canvas: &mut Canvas,
    host: &dyn ClientHost,
    bag: Bag<'_>,
    hovered: Option<u32>,
    selected: Option<u32>,
    dragged: Option<u32>,
) {
    text_center(canvas, "Left hand", [bag.middle() - HAND_GAP, HANDS_TOP - 10.0], WHITE);
    text_center(canvas, "Right hand", [bag.middle() + HAND_GAP, HANDS_TOP - 10.0], WHITE);
    draw_title(canvas, host, bag);
    for (slot, rect) in slots(bag) {
        let active = hovered == Some(slot) || selected == Some(slot);
        let stack = bag.stack(host, slot).filter(|_| dragged != Some(slot));
        draw_slot(canvas, rect, stack.as_ref(), active);
    }
    if bag.cells() == 0 {
        text_center(canvas, NOTHING_FOUND, [bag.middle(), STORAGE_TOP + CELL / 2.0], WHITE);
    }
    draw_bar(canvas, bag);
    match hovered.and_then(|slot| bag.stack(host, slot)) {
        Some(stack) => draw_hint(canvas, bag.size, &mod_label::full_name(host, &stack), &weight_words(host, &stack)),
        None => draw_hint(canvas, bag.size, EMPTY_HINT, ""),
    }
}

fn draw_bar(canvas: &mut Canvas, bag: Bag<'_>) {
    if bag.last_row() == 0 {
        return;
    }
    let (x, h) = (bag.size[0] - 11.0, length(bag.shown_rows()));
    let part = h / bag.rows() as f32;
    let top = STORAGE_TOP + bag.first_row() as f32 * part;
    canvas.fill([x, STORAGE_TOP, BAR_WIDTH, h], BAR_BACK);
    canvas.fill([x, top, BAR_WIDTH, part * bag.shown_rows() as f32], ACCENT);
}

fn draw_title(canvas: &mut Canvas, host: &dyn ClientHost, bag: Bag<'_>) {
    let (kinds, most_kinds) = (bag.storage.kinds(), bag.limits.kinds);
    let (carried, most) = (bag.storage.weight(host), bag.limits.weight);
    let parts = [
        ("Storage   ".to_string(), WHITE),
        (format!("{kinds} / {most_kinds}"), fullness_color(kinds, most_kinds)),
        (" kinds   ".to_string(), WHITE),
        (
            format!("{} / {}", weight::number(carried), weight::number(most)),
            fullness_color(carried, most),
        ),
        (" kg".to_string(), WHITE),
    ];
    let width: f32 = parts.iter().map(|(text, _)| canvas.text_width(text)).sum();
    let mut left = bag.middle() - width / 2.0;
    for (text, color) in parts {
        canvas.text_middle(&text, [left, TITLE], color);
        left += canvas.text_width(&text);
    }
}

fn fullness_color(used: u32, most: u32) -> u32 {
    let nearly_full = u64::from(used) * 100 >= u64::from(most) * NEARLY_FULL;
    if nearly_full { RED } else { WHITE }
}

fn weight_words(host: &dyn ClientHost, stack: &ItemStack) -> String {
    let one = weight::of_one(host, stack);
    let all = weight::number(one.saturating_mul(stack.count()));
    match stack.count() {
        1 => format!("{all} kg"),
        count => format!("{count} x {} = {all} kg", weight::number(one)),
    }
}
