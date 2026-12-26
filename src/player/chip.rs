use mod_api::{BlockEntityDrawContext, CubeFace};

const SPRITE: &str = "block/white_concrete";
const BASE: u32 = 0x0B1016;
const BODY: u32 = 0x1F2A36;
const CONTACT: u32 = 0x9FB4C0;
const GLOW: u32 = 0x38E0D0;
const CORE: u32 = 0xC8FFF8;
const CONTACTS: [f32; 3] = [-0.45, 0.0, 0.45];
const ARM_TOP: f32 = 9.5;
const ARM_TIP: f32 = -1.9;

#[derive(Clone, Copy, Default)]
pub struct ChipState {
    pub distance: f32,
    pub pulse: f32,
    pub link: f32,
}

// --------- chip ---------

pub fn draw_chip(draw: &mut dyn BlockEntityDrawContext, at: [f32; 3], state: ChipState) {
    draw.push();
    draw.translate(at.map(|value| value / 16.0));
    if state.link > 0.0 {
        draw_link(draw, state.link);
    }
    if state.pulse > 0.0 && state.pulse < 1.0 {
        draw_pulse(draw, state.pulse);
    }
    draw.translate([0.0, 0.0, state.distance]);
    draw.rotate_about([0.0, 0.0, 1.0], state.distance * 180.0, [0.0; 3]);
    if state.distance > 0.0 {
        draw_trail(draw, state.distance);
    }
    draw_body(draw);
    draw.pop();
}

fn draw_body(draw: &mut dyn BlockEntityDrawContext) {
    plate(draw, [-0.85, -0.85, 0.85, 0.85], [0.0, 0.12], BASE);
    for contact in CONTACTS {
        let [from, to] = [contact - 0.1, contact + 0.1];
        plate(draw, [-1.0, from, -0.85, to], [0.02, 0.1], CONTACT);
        plate(draw, [0.85, from, 1.0, to], [0.02, 0.1], CONTACT);
    }
    plate(draw, [-0.72, -0.72, 0.72, 0.72], [0.12, 0.3], BODY);
    draw.unlit(true);
    draw_frame(draw, 0.5, 0.07, [0.3, 0.36]);
    plate(draw, [-0.04, 0.5, 0.04, 0.72], [0.3, 0.34], GLOW);
    plate(draw, [-0.04, -0.72, 0.04, -0.5], [0.3, 0.34], GLOW);
    draw.push();
    draw.rotate_about([0.0, 0.0, 1.0], 45.0, [0.0; 3]);
    plate(draw, [-0.2, -0.2, 0.2, 0.2], [0.3, 0.4], CORE);
    draw.pop();
    draw.unlit(false);
}

// --------- effects ---------

fn draw_trail(draw: &mut dyn BlockEntityDrawContext, distance: f32) {
    let length = (distance * 8.0).min(8.0);
    draw.unlit(true);
    for [x, y] in [[-0.78, -0.78], [0.78, -0.78], [-0.78, 0.78], [0.78, 0.78]] {
        let rect = [x - 0.05, y - 0.05, x + 0.05, y + 0.05];
        plate(draw, rect, [0.3, 0.3 + length], GLOW);
    }
    draw.unlit(false);
}

fn draw_pulse(draw: &mut dyn BlockEntityDrawContext, pulse: f32) {
    draw.unlit(true);
    draw_frame(draw, 1.0 + pulse * 5.0, 0.16 * (1.0 - pulse), [0.3, 0.36]);
    draw.unlit(false);
}

fn draw_link(draw: &mut dyn BlockEntityDrawContext, link: f32) {
    draw.unlit(true);
    for x in [-0.45, 0.45] {
        let rect = [x - 0.07, 0.85, x + 0.07, 0.85 + (ARM_TOP - 0.85) * link];
        plate(draw, rect, [0.0, 0.08], GLOW);
        let rect = [x - 0.07, -0.85 + (ARM_TIP + 0.85) * link, x + 0.07, -0.85];
        plate(draw, rect, [0.0, 0.08], GLOW);
    }
    draw.unlit(false);
}

// --------- shapes ---------

fn draw_frame(draw: &mut dyn BlockEntityDrawContext, half: f32, width: f32, depth: [f32; 2]) {
    let inner = half - width;
    plate(draw, [-half, inner, half, half], depth, GLOW);
    plate(draw, [-half, -half, half, -inner], depth, GLOW);
    plate(draw, [-half, -inner, -inner, inner], depth, GLOW);
    plate(draw, [inner, -inner, half, inner], depth, GLOW);
}

fn plate(
    draw: &mut dyn BlockEntityDrawContext,
    [left, bottom, right, top]: [f32; 4],
    [back, front]: [f32; 2],
    tint: u32,
) {
    let face = CubeFace::new(SPRITE).with_uv([4.0, 4.0, 12.0, 12.0]);
    draw.cube([left, bottom, back], [right, top, front], [Some(face); 6], tint);
}
