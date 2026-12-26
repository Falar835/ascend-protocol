use crate::inventory::sorting::{SORTS, SortBy, Sorting};
use crate::ui::canvas::Canvas;
use crate::ui::icon::{Icon, draw_icon};
use crate::ui::menu::draw_tool;
use crate::ui::panel::{ACCENT, WHITE};
use mod_api::client::widgets::TextEdit;

const SIDE: f32 = 14.0;
const TOP: f32 = 96.0;
const HEIGHT: f32 = 17.0;
const GAP: f32 = 4.0;
const SORT_WIDTH: f32 = 50.0;
const TEXT_LEFT: f32 = 17.0;
const PLACEHOLDER: &str = "Search";
const PLACEHOLDER_COLOR: u32 = 0xA0B0_D0D4;
const MARKED: u32 = 0xC02A_7A9A;
pub const SEARCH_LENGTH: usize = 32;

#[derive(Default)]
pub struct Typed {
    pub edit: TextEdit,
    pub focused: bool,
    pub caret: bool,
}

// --------- places ---------

pub fn search_rect([w, _]: [f32; 2]) -> [f32; 4] {
    let sorts = SORTS.len() as f32 * (SORT_WIDTH + GAP);
    [SIDE, TOP, w - SIDE * 2.0 - sorts, HEIGHT]
}

pub fn sort_rects(size: [f32; 2]) -> [(SortBy, [f32; 4]); 3] {
    let [x, y, w, h] = search_rect(size);
    let mut left = x + w + GAP;
    SORTS.map(|by| {
        let rect = [left, y, SORT_WIDTH, h];
        left += SORT_WIDTH + GAP;
        (by, rect)
    })
}

// --------- mainui ---------

pub fn draw_sorts(
    canvas: &mut Canvas,
    size: [f32; 2],
    sorting: Option<Sorting>,
    hovered: Option<SortBy>,
) {
    for (by, rect) in sort_rects(size) {
        let [x, y, w, h] = rect;
        let used = sorting.filter(|sorting| sorting.by == by);
        draw_tool(canvas, rect, false, hovered == Some(by));
        canvas.text_middle(by.name(), [x + 5.0, y + h / 2.0], WHITE);
        if let Some(sorting) = used {
            let icon = if sorting.descending { Icon::Down } else { Icon::Up };
            draw_icon(canvas, icon, [x + w - 6.5, y + h / 2.0], 9.0, ACCENT);
        }
    }
}

pub fn draw_search(canvas: &mut Canvas, size: [f32; 2], search: &Typed, hovered: bool) {
    let rect = search_rect(size);
    let [x, y, w, h] = rect;
    draw_tool(canvas, rect, false, hovered || search.focused);
    draw_icon(canvas, Icon::Search, [x + 9.0, y + h / 2.0], 11.0, ACCENT);
    let at = [x + TEXT_LEFT, y + h / 2.0];
    if search.edit.value.is_empty() && !search.focused {
        canvas.text_middle(PLACEHOLDER, at, PLACEHOLDER_COLOR);
    } else {
        draw_typed(canvas, search, at, w - TEXT_LEFT - 5.0);
    }
}

pub fn draw_typed(canvas: &mut Canvas, typed: &Typed, [x, middle]: [f32; 2], room: f32) {
    let letters: Vec<char> = typed.edit.value.chars().collect();
    let (cursor, other) = (typed.edit.cursor, typed.edit.highlight);
    let [start, end] = shown_part(canvas, &letters, cursor, room);
    let place = |canvas: &Canvas, letter: usize| {
        x + width(canvas, &letters[start..letter.clamp(start, end)])
    };
    if cursor != other {
        let (from, to) = (cursor.min(other), cursor.max(other));
        let (left, right) = (place(canvas, from), place(canvas, to));
        canvas.fill([left, middle - 6.0, right - left, 12.0], MARKED);
    }
    let text: String = letters[start..end].iter().collect();
    canvas.text_middle(&text, [x, middle], WHITE);
    if typed.focused && typed.caret {
        let left = place(canvas, cursor);
        canvas.fill([left, middle - 5.5, 0.8, 11.0], WHITE);
    }
}

fn shown_part(canvas: &Canvas, letters: &[char], cursor: usize, room: f32) -> [usize; 2] {
    let cursor = cursor.min(letters.len());
    let fits = |start: usize, end: usize| width(canvas, &letters[start..end]) <= room;
    let start = (0..cursor).find(|start| fits(*start, cursor)).unwrap_or(cursor);
    let end = (cursor..=letters.len()).rev().find(|end| fits(start, *end)).unwrap_or(cursor);
    [start, end]
}

fn width(canvas: &Canvas, letters: &[char]) -> f32 {
    canvas.text_width(&letters.iter().collect::<String>())
}
