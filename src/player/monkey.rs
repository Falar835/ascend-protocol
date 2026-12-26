use crate::player::chip::{ChipState, draw_chip};
use crate::player::skin::Skin;
use mod_api::{
    BlockEntityDrawContext, ClientHost, CubeFace, Flow, Hand, HumanoidPart, PosedParts,
    RenderHandEvent, RenderPlayerPostEvent, ResolvePlayerSkinEvent,
};

const SPRITE: &str = "block/white_concrete_powder";
const FUR: u32 = 0x6B4427;
const FACE: u32 = 0xD9A878;
const DARK: u32 = 0x3A2415;
const PLAYER_SCALE: f32 = 0.9375;
const MODEL_TOP: f32 = 24.016;
const TAIL_SEGMENTS: usize = 9;

#[derive(Default)]
pub struct Monkey {
    skin: Skin,
}

impl Monkey {
    // --------- skin ---------

    pub fn tick(&self, host: &mut dyn ClientHost) {
        self.skin.prepare(host);
    }

    pub fn wear_skin(&self, event: &mut ResolvePlayerSkinEvent<'_>) {
        *event.selection = self.skin.choose();
    }

    // --------- third person ---------

    pub fn draw_extras(&self, event: &mut RenderPlayerPostEvent<'_>, chip: Option<ChipState>) {
        let (true, Some(parts)) = (event.who.local, event.parts) else {
            return;
        };
        let player = event.player;
        let sway = (player.age * 0.08).sin() * 6.0
            + (player.walk_position * 0.6662).sin() * player.walk_speed * 14.0;
        let draw = &mut *event.draw;
        draw.push();
        draw.scale([PLAYER_SCALE; 3]);
        on_part(draw, parts, HumanoidPart::Head, draw_head_extras);
        on_part(draw, parts, HumanoidPart::Body, |draw| draw_tail(draw, sway));
        if let Some(chip) = chip {
            on_part(draw, parts, HumanoidPart::LeftArm, |draw| {
                draw_chip(draw, [1.0, -8.0, 2.0], chip);
            });
        }
        draw.pop();
    }

    // --------- first person ---------

    pub fn draw_hand(&self, event: &mut RenderHandEvent<'_, '_>, raise: f32) -> Flow {
        let raised_hand = matches!(event.render.hand, Hand::Off) && raise > 0.0;
        if !raised_hand || event.render.stack.is_some() {
            return Flow::Continue;
        }
        let draw = &mut *event.draw;
        draw.push();
        draw.translate([-0.46, -0.99 + 0.5 * raise, -0.65]);
        draw.rotate_about([0.0, 1.0, 0.0], -25.0, [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], -60.0, [0.0; 3]);
        cube(draw, [-2.0, -10.0, -2.0], [2.0, 3.0, 2.0], FUR);
        cube(draw, [-2.0, 3.0, -2.0], [2.0, 6.0, 2.0], FACE);
        draw_chip(draw, [0.0, 1.2, 2.0], ChipState::default());
        draw.pop();
        Flow::Cancel
    }
}

// --------- body parts ---------

fn on_part(
    draw: &mut dyn BlockEntityDrawContext,
    parts: &PosedParts,
    part: HumanoidPart,
    paint: impl FnOnce(&mut dyn BlockEntityDrawContext),
) {
    let Some(posed) = parts.get(part).filter(|posed| posed.visible) else {
        return;
    };
    let pose = posed.pose;
    draw.push();
    draw.translate([pose.x / 16.0, (MODEL_TOP - pose.y) / 16.0, -pose.z / 16.0]);
    draw.rotate_about([0.0, 0.0, 1.0], -pose.z_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([0.0, 1.0, 0.0], -pose.y_rot.to_degrees(), [0.0; 3]);
    draw.rotate_about([1.0, 0.0, 0.0], pose.x_rot.to_degrees(), [0.0; 3]);
    paint(draw);
    draw.pop();
}

fn draw_head_extras(draw: &mut dyn BlockEntityDrawContext) {
    cube(draw, [-2.0, 0.4, 4.0], [2.0, 3.0, 5.2], FACE);
    cube(draw, [-1.0, 2.2, 5.2], [-0.4, 2.7, 5.3], DARK);
    cube(draw, [0.4, 2.2, 5.2], [1.0, 2.7, 5.3], DARK);
    cube(draw, [-1.3, 1.0, 5.2], [1.3, 1.3, 5.3], DARK);
    for side in [-1.0, 1.0] {
        let x = side * 5.0;
        cube(draw, [x - 1.0, 2.5, -1.0], [x + 1.0, 6.0, 0.4], FUR);
        cube(draw, [x - 0.6, 3.0, 0.4], [x + 0.6, 5.5, 0.6], FACE);
    }
}

fn draw_tail(draw: &mut dyn BlockEntityDrawContext, sway: f32) {
    draw.push();
    draw.translate([0.0, -10.8 / 16.0, -1.8 / 16.0]);
    draw.rotate_about([1.0, 0.0, 0.0], -40.0, [0.0; 3]);
    for segment in 0..TAIL_SEGMENTS {
        let curl = if segment < 5 { 20.0 } else { 32.0 };
        draw.rotate_about([1.0, 0.0, 0.0], curl, [0.0; 3]);
        draw.rotate_about([0.0, 1.0, 0.0], sway * 0.4, [0.0; 3]);
        cube(draw, [-0.8, -0.8, -2.6], [0.8, 0.8, 0.2], FUR);
        draw.translate([0.0, 0.0, -2.2 / 16.0]);
    }
    draw.pop();
}

fn cube(draw: &mut dyn BlockEntityDrawContext, from: [f32; 3], to: [f32; 3], tint: u32) {
    let face = CubeFace::new(SPRITE).with_uv([4.0, 4.0, 12.0, 12.0]);
    draw.cube(from, to, [Some(face); 6], tint);
}
