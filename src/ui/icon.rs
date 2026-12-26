use crate::ui::canvas::Canvas;
use std::f32::consts::FRAC_PI_4;

const GRID: f32 = 24.0;
const STROKE: f32 = 2.4;

type Stroke = [[f32; 2]; 2];

const EXIT: [Stroke; 6] = [
    [[13.0, 4.0], [5.0, 4.0]],
    [[5.0, 4.0], [5.0, 20.0]],
    [[5.0, 20.0], [13.0, 20.0]],
    [[10.0, 12.0], [20.0, 12.0]],
    [[17.0, 8.0], [21.0, 12.0]],
    [[21.0, 12.0], [17.0, 16.0]],
];
const CLOSE: [Stroke; 2] = [[[5.0, 5.0], [19.0, 19.0]], [[19.0, 5.0], [5.0, 19.0]]];
const PLUS: [Stroke; 2] = [[[5.0, 12.0], [19.0, 12.0]], [[12.0, 5.0], [12.0, 19.0]]];
const MINUS: [Stroke; 1] = [[[5.0, 12.0], [19.0, 12.0]]];
const BAG: [Stroke; 8] = [
    [[5.0, 9.0], [19.0, 9.0]],
    [[19.0, 9.0], [19.0, 20.0]],
    [[19.0, 20.0], [5.0, 20.0]],
    [[5.0, 20.0], [5.0, 9.0]],
    [[9.0, 9.0], [9.0, 4.0]],
    [[9.0, 4.0], [15.0, 4.0]],
    [[15.0, 4.0], [15.0, 9.0]],
    [[9.5, 14.0], [14.5, 14.0]],
];
const CRAFT: [Stroke; 6] = [
    [[4.0, 4.0], [20.0, 4.0]],
    [[20.0, 4.0], [20.0, 20.0]],
    [[20.0, 20.0], [4.0, 20.0]],
    [[4.0, 20.0], [4.0, 4.0]],
    [[12.0, 4.0], [12.0, 20.0]],
    [[4.0, 12.0], [20.0, 12.0]],
];
const MIND: [Stroke; 7] = [
    [[7.0, 11.0], [9.0, 5.0]],
    [[9.0, 5.0], [15.0, 5.0]],
    [[15.0, 5.0], [17.0, 11.0]],
    [[17.0, 11.0], [14.5, 15.5]],
    [[14.5, 15.5], [9.5, 15.5]],
    [[9.5, 15.5], [7.0, 11.0]],
    [[9.5, 20.0], [14.5, 20.0]],
];
const BRANCHES: [Stroke; 3] = [
    [[12.0, 6.0], [12.0, 12.0]],
    [[12.0, 12.0], [6.0, 18.0]],
    [[12.0, 12.0], [18.0, 18.0]],
];
const UP: [Stroke; 3] = [
    [[12.0, 4.0], [12.0, 20.0]],
    [[5.0, 11.0], [12.0, 4.0]],
    [[12.0, 4.0], [19.0, 11.0]],
];
const DOWN: [Stroke; 3] = [
    [[12.0, 4.0], [12.0, 20.0]],
    [[5.0, 13.0], [12.0, 20.0]],
    [[12.0, 20.0], [19.0, 13.0]],
];
const HANDLE: [Stroke; 1] = [[[15.0, 15.0], [21.0, 21.0]]];
const LEAVES: [[f32; 2]; 3] = [[12.0, 5.0], [6.0, 18.5], [18.0, 18.5]];

#[derive(Clone, Copy)]
pub enum Icon {
    Gear,
    Exit,
    Close,
    Plus,
    Minus,
    Bag,
    Skills,
    Craft,
    Mind,
    Up,
    Down,
    Search,
}

// --------- icons ---------

pub fn draw_icon(canvas: &mut Canvas, icon: Icon, center: [f32; 2], size: f32, argb: u32) {
    match icon {
        Icon::Gear => draw_gear(canvas, center, size / GRID, argb),
        Icon::Exit => draw_strokes(canvas, &EXIT, center, size / GRID, argb),
        Icon::Close => draw_strokes(canvas, &CLOSE, center, size / GRID, argb),
        Icon::Plus => draw_strokes(canvas, &PLUS, center, size / GRID, argb),
        Icon::Minus => draw_strokes(canvas, &MINUS, center, size / GRID, argb),
        Icon::Bag => draw_strokes(canvas, &BAG, center, size / GRID, argb),
        Icon::Craft => draw_strokes(canvas, &CRAFT, center, size / GRID, argb),
        Icon::Mind => draw_strokes(canvas, &MIND, center, size / GRID, argb),
        Icon::Up => draw_strokes(canvas, &UP, center, size / GRID, argb),
        Icon::Down => draw_strokes(canvas, &DOWN, center, size / GRID, argb),
        Icon::Search => draw_glass(canvas, center, size / GRID, argb),
        Icon::Skills => draw_tree(canvas, center, size / GRID, argb),
    }
}

fn draw_strokes(canvas: &mut Canvas, strokes: &[Stroke], [x, y]: [f32; 2], unit: f32, argb: u32) {
    for stroke in strokes {
        let ends = stroke.map(|[a, b]| [x + (a - 12.0) * unit, y + (b - 12.0) * unit]);
        canvas.line(ends, STROKE * unit, argb);
    }
}

fn draw_glass(canvas: &mut Canvas, center: [f32; 2], unit: f32, argb: u32) {
    let glass = [center[0] - 2.0 * unit, center[1] - 2.0 * unit];
    canvas.ring(glass, 7.5 * unit, STROKE * unit, argb);
    draw_strokes(canvas, &HANDLE, center, unit, argb);
}

fn draw_tree(canvas: &mut Canvas, center: [f32; 2], unit: f32, argb: u32) {
    draw_strokes(canvas, &BRANCHES, center, unit, argb);
    for [x, y] in LEAVES {
        let at = [center[0] + (x - 12.0) * unit, center[1] + (y - 12.0) * unit];
        canvas.disc(at, 3.2 * unit, argb);
    }
}

fn draw_gear(canvas: &mut Canvas, center: [f32; 2], unit: f32, argb: u32) {
    canvas.ring(center, 7.2 * unit, 3.4 * unit, argb);
    for tooth in 0..8 {
        let (sin, cos) = (tooth as f32 * FRAC_PI_4).sin_cos();
        let ends = [7.0, 9.4].map(|r| [center[0] + cos * r * unit, center[1] + sin * r * unit]);
        canvas.line(ends, 3.4 * unit, argb);
    }
}
