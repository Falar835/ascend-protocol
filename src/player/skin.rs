use mod_api::{ClientHost, Identifier, PlayerModel, PlayerSkinOverride};
use std::sync::atomic::{AtomicBool, Ordering};

const SIDE: usize = 64;
const FUR: [u8; 3] = [0x6B, 0x44, 0x27];
const DARK_FUR: [u8; 3] = [0x4E, 0x30, 0x1B];
const FACE: [u8; 3] = [0xD9, 0xA8, 0x78];
const WHITE: [u8; 3] = [0xF4, 0xEE, 0xE4];
const EYE: [u8; 3] = [0x15, 0x10, 0x0C];

#[derive(Default)]
pub struct Skin {
    ready: AtomicBool,
}

impl Skin {
    // --------- texture ---------

    pub fn prepare(&self, host: &mut dyn ClientHost) {
        if self.ready.load(Ordering::Relaxed) {
            return;
        }
        let side = SIDE as u32;
        let created = host.create_dynamic_texture(&texture_id(), side, side, &paint_monkey());
        self.ready.store(created.is_ok(), Ordering::Relaxed);
    }

    pub fn choose(&self) -> Option<PlayerSkinOverride> {
        self.ready
            .load(Ordering::Relaxed)
            .then(|| PlayerSkinOverride::new(texture_id(), PlayerModel::Wide))
    }
}

fn texture_id() -> Identifier {
    Identifier::parse("ascend_protocol:monkey_skin").expect("valid texture id")
}

// --------- painting ---------

struct Canvas(Vec<u8>);

impl Canvas {
    fn fill(&mut self, [x, y, w, h]: [usize; 4], color: [u8; 3]) {
        for py in y..y + h {
            for px in x..x + w {
                let shade = 92 + (px * 7919 + py * 6101 + px * py * 131) % 17;
                let at = (py * SIDE + px) * 4;
                for (channel, value) in color.iter().enumerate() {
                    self.0[at + channel] = (*value as usize * shade / 100).min(255) as u8;
                }
                self.0[at + 3] = 255;
            }
        }
    }

    fn part(&mut self, [u, v]: [usize; 2], [w, h, d]: [usize; 3], color: [u8; 3]) {
        self.fill([u + d, v, w * 2, d], color);
        self.fill([u, v + d, (w + d) * 2, h], color);
    }

    fn limb(&mut self, [u, v]: [usize; 2], bare: usize) {
        self.part([u, v], [4, 12, 4], FUR);
        self.fill([u, v + 16 - bare, 16, bare], FACE);
        self.fill([u + 8, v, 4, 4], FACE);
    }
}

fn paint_monkey() -> Vec<u8> {
    let mut canvas = Canvas(vec![0; SIDE * SIDE * 4]);
    paint_head(&mut canvas);
    canvas.part([16, 16], [8, 12, 4], FUR);
    canvas.fill([22, 22, 4, 8], FACE);
    canvas.limb([40, 16], 3);
    canvas.limb([32, 48], 3);
    canvas.limb([0, 16], 2);
    canvas.limb([16, 48], 2);
    canvas.0
}

fn paint_head(canvas: &mut Canvas) {
    canvas.part([0, 0], [8, 8, 8], FUR);
    canvas.fill([10, 0, 4, 8], DARK_FUR);
    canvas.fill([9, 10, 2, 1], FACE);
    canvas.fill([13, 10, 2, 1], FACE);
    canvas.fill([9, 11, 6, 5], FACE);
    canvas.fill([9, 12, 2, 1], WHITE);
    canvas.fill([13, 12, 2, 1], WHITE);
    canvas.fill([10, 12, 1, 1], EYE);
    canvas.fill([13, 12, 1, 1], EYE);
}
