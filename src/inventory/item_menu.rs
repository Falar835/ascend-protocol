use crate::inventory::inventory::{LEFT_HAND, RIGHT_HAND, stored_index};
use crate::inventory::inventory_page::{Bag, slots};
use crate::inventory::tool_row::{Typed, draw_typed};
use crate::ui::canvas::Canvas;
use crate::ui::layout::FOOTER;
use crate::ui::menu::{draw_choice, draw_tool, text_center};
use crate::ui::panel::WHITE;
use mod_api::{ClientHost, ItemStack};

const CHOICE: [f32; 2] = [74.0, 17.0];
const PANEL_WIDTH: f32 = 100.0;
const PAD: f32 = 5.0;
const HEADER: f32 = 16.0;
const ROW: f32 = 16.0;
const GAP: f32 = 3.0;
const EDGE: f32 = 8.0;
const PLACEHOLDER: &str = "Type";
const PLACEHOLDER_COLOR: u32 = 0xA0B0_D0D4;
pub const AMOUNT_LENGTH: usize = 6;

// --------- choices ---------

#[derive(Clone, Copy, PartialEq)]
pub enum Choice {
    LeftHand,
    RightHand,
    Storage,
    Split,
    Delete,
    Drop,
}

const CHOICES: [Choice; 6] = [
    Choice::LeftHand,
    Choice::RightHand,
    Choice::Storage,
    Choice::Split,
    Choice::Delete,
    Choice::Drop,
];

impl Choice {
    pub fn name(self) -> &'static str {
        match self {
            Self::LeftHand => "Left hand",
            Self::RightHand => "Right hand",
            Self::Storage => "Storage",
            Self::Split => "Split",
            Self::Delete => "Delete",
            Self::Drop => "Drop",
        }
    }

    fn is_shown(self, host: &dyn ClientHost, bag: Bag<'_>, slot: u32, stack: &ItemStack) -> bool {
        let stored = stored_index(slot).is_some();
        match self {
            Self::LeftHand => slot != LEFT_HAND,
            Self::RightHand => slot != RIGHT_HAND,
            Self::Storage => !stored && bag.has_room_for(host, stack),
            Self::Split => stored && stack.count() > 1,
            Self::Delete | Self::Drop => true,
        }
    }
}

// --------- how many ---------

#[derive(Clone, Copy, PartialEq)]
pub enum Task {
    Split,
    Delete,
}

impl Task {
    pub fn most(self, count: u32) -> u32 {
        match self {
            Self::Split => count.saturating_sub(1),
            Self::Delete => count,
        }
    }

    fn choice(self) -> Choice {
        match self {
            Self::Split => Choice::Split,
            Self::Delete => Choice::Delete,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Preset {
    Of(u32),
    Part,
}

const PRESETS: [Preset; 3] = [Preset::Of(16), Preset::Of(64), Preset::Part];

impl Preset {
    fn name(self, task: Task) -> String {
        match (self, task) {
            (Self::Of(count), _) => count.to_string(),
            (Self::Part, Task::Split) => "Half".into(),
            (Self::Part, Task::Delete) => "All".into(),
        }
    }

    pub fn amount(self, task: Task, count: u32) -> u32 {
        match (self, task) {
            (Self::Of(amount), _) => amount,
            (Self::Part, Task::Split) => count / 2,
            (Self::Part, Task::Delete) => count,
        }
    }
}

// --------- open menu ---------

#[derive(Clone, Copy, PartialEq)]
pub enum Step {
    Choices,
    Amount(Task),
    Confirm(u32),
}

#[derive(Clone, Copy, PartialEq)]
pub struct ItemMenu {
    pub slot: u32,
    pub step: Step,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Pick(Choice),
    Amount(Preset),
    Field,
    Done,
    Yes,
    No,
    Panel,
}

pub type Parts = Vec<(Part, [f32; 4])>;

pub fn all_buttons() -> Vec<Part> {
    let mut parts: Vec<Part> = CHOICES.map(Part::Pick).into();
    parts.extend(PRESETS.map(Part::Amount));
    parts.extend([Part::Done, Part::Yes, Part::No]);
    parts
}

// --------- places ---------

pub fn parts(host: &dyn ClientHost, bag: Bag<'_>, menu: ItemMenu) -> Parts {
    let Some(stack) = bag.stack(host, menu.slot) else {
        return Vec::new();
    };
    let Some((_, slot)) = slots(bag).into_iter().find(|(slot, _)| *slot == menu.slot) else {
        return Vec::new();
    };
    let shown = CHOICES.into_iter().filter(|choice| choice.is_shown(host, bag, menu.slot, &stack));
    let mut parts = choice_parts(bag.size, slot, shown.collect());
    let (opened_from, rows) = match menu.step {
        Step::Choices => return parts,
        Step::Amount(task) => (task.choice(), 2.0),
        Step::Confirm(_) => (Choice::Delete, 2.0),
    };
    let Some((_, row)) = parts.iter().find(|(part, _)| *part == Part::Pick(opened_from)) else {
        return parts;
    };
    let panel = panel_beside(bag.size, *row, HEADER + rows * (ROW + GAP) - GAP + PAD);
    parts.extend(match menu.step {
        Step::Amount(task) => amount_parts(panel, task, stack.count()),
        _ => row_of(panel, 1.0, &[Part::Yes, Part::No]),
    });
    parts.push((Part::Panel, panel));
    parts
}

fn choice_parts(size: [f32; 2], [x, y, w, _]: [f32; 4], shown: Vec<Choice>) -> Parts {
    let right = x + w + 5.0;
    let left = if right + CHOICE[0] > size[0] - EDGE { x - CHOICE[0] - 5.0 } else { right };
    let top = y.min(size[1] - FOOTER - shown.len() as f32 * CHOICE[1]);
    let place = |row: usize| [left, top + row as f32 * CHOICE[1], CHOICE[0], CHOICE[1]];
    shown.into_iter().enumerate().map(|(row, choice)| (Part::Pick(choice), place(row))).collect()
}

fn panel_beside(size: [f32; 2], [x, y, w, _]: [f32; 4], height: f32) -> [f32; 4] {
    let right = x + w + GAP;
    let fits = right + PANEL_WIDTH <= size[0] - EDGE;
    let left = if fits { right } else { (x - PANEL_WIDTH - GAP).max(EDGE) };
    [left, y.min(size[1] - FOOTER - height), PANEL_WIDTH, height]
}

fn amount_parts(panel: [f32; 4], task: Task, count: u32) -> Parts {
    let fits = |preset: &Preset| preset.amount(task, count) <= task.most(count);
    let presets: Vec<Part> = PRESETS.into_iter().filter(fits).map(Part::Amount).collect();
    let mut parts = row_of(panel, 0.0, &presets);
    let [x, y, w, _] = panel;
    let (top, done) = (y + HEADER + ROW + GAP, 26.0);
    let field = w - PAD * 2.0 - GAP - done;
    parts.push((Part::Field, [x + PAD, top, field, ROW]));
    parts.push((Part::Done, [x + PAD + field + GAP, top, done, ROW]));
    parts
}

fn row_of([x, y, w, _]: [f32; 4], row: f32, shown: &[Part]) -> Parts {
    let step = (w - PAD * 2.0 + GAP) / shown.len() as f32;
    let top = y + HEADER + row * (ROW + GAP);
    let place = |column: usize| [x + PAD + column as f32 * step, top, step - GAP, ROW];
    shown.iter().enumerate().map(|(column, part)| (*part, place(column))).collect()
}

// --------- mainui ---------

pub fn draw(canvas: &mut Canvas, menu: ItemMenu, parts: &Parts, typed: &Typed, hovered: Option<Part>) {
    if let Some((_, panel)) = parts.iter().find(|(part, _)| *part == Part::Panel) {
        draw_choice(canvas, "", *panel, false);
        let title = match menu.step {
            Step::Confirm(count) => format!("Delete {count}?"),
            _ => "How many?".into(),
        };
        text_center(canvas, &title, [panel[0] + panel[2] / 2.0, panel[1] + HEADER / 2.0], WHITE);
    }
    for (part, rect) in parts {
        let active = hovered == Some(*part);
        match part {
            Part::Pick(choice) => draw_choice(canvas, choice.name(), *rect, active || menu.step_of(*choice)),
            Part::Amount(preset) => draw_button(canvas, &menu.preset_name(*preset), *rect, active),
            Part::Field => draw_field(canvas, typed, *rect, active),
            Part::Done => draw_button(canvas, "OK", *rect, active),
            Part::Yes => draw_button(canvas, "Yes", *rect, active),
            Part::No => draw_button(canvas, "No", *rect, active),
            Part::Panel => {}
        }
    }
}

impl ItemMenu {
    fn step_of(self, choice: Choice) -> bool {
        match self.step {
            Step::Choices => false,
            Step::Amount(task) => task.choice() == choice,
            Step::Confirm(_) => choice == Choice::Delete,
        }
    }

    fn preset_name(self, preset: Preset) -> String {
        match self.step {
            Step::Amount(task) => preset.name(task),
            _ => String::new(),
        }
    }
}

fn draw_button(canvas: &mut Canvas, name: &str, rect: [f32; 4], hovered: bool) {
    let [x, y, w, h] = rect;
    draw_tool(canvas, rect, hovered, hovered);
    text_center(canvas, name, [x + w / 2.0, y + h / 2.0], WHITE);
}

fn draw_field(canvas: &mut Canvas, typed: &Typed, rect: [f32; 4], hovered: bool) {
    let [x, y, w, h] = rect;
    draw_tool(canvas, rect, false, hovered || typed.focused);
    let at = [x + 5.0, y + h / 2.0];
    if typed.edit.value.is_empty() {
        canvas.text_middle(PLACEHOLDER, at, PLACEHOLDER_COLOR);
    }
    draw_typed(canvas, typed, at, w - 10.0);
}
