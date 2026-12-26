use crate::ui::canvas::Canvas;
use mod_api::DrawContext;

pub const SIZE: [f32; 2] = [220.0, 120.0];
pub const ACCENT: u32 = 0xFF38_E0D0;

const TITLE: &str = "SYSTEM";
const HEADER_HEIGHT: f32 = 18.0;
const BACKGROUND: u32 = 0x400A_1418;
const HEADER: u32 = 0x7012_343A;
pub const WHITE: u32 = 0xFFFF_FFFF;

// --------- mainui ---------

pub fn draw_panel(draw: &mut dyn DrawContext) -> [f32; 2] {
    let [width, height] = draw.size();
    let [w, h] = SIZE;
    let x = ((width - w) / 2.0).floor();
    let y = ((height - h) / 2.0).floor();
    draw_frame(&mut Canvas::plain(draw), [x, y, w, h]);
    [x, y]
}

fn draw_frame(canvas: &mut Canvas, rect: [f32; 4]) {
    let [x, y, w, _] = rect;
    draw_border(canvas, rect);
    canvas.fill(rect, BACKGROUND);
    canvas.fill([x, y, w, HEADER_HEIGHT], HEADER);
    canvas.text(TITLE, [x + 6.0, y + 5.0], WHITE);
}

pub fn draw_border(canvas: &mut Canvas, [x, y, w, h]: [f32; 4]) {
    canvas.fill([x - 1.0, y - 1.0, w + 2.0, 1.0], ACCENT);
    canvas.fill([x - 1.0, y + h, w + 2.0, 1.0], ACCENT);
    canvas.fill([x - 1.0, y, 1.0, h], ACCENT);
    canvas.fill([x + w, y, 1.0, h], ACCENT);
}
