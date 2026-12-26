use mod_api::{ClientHost, DrawContext, GuiVertex, ItemStack};
use std::f32::consts::TAU;

const SIDES: usize = 48;
const HALF_TEXT: f32 = 4.0;

pub struct Canvas<'a> {
    draw: &'a mut dyn DrawContext,
    origin: [f32; 2],
    scale: f32,
    pixel: f32,
}

impl<'a> Canvas<'a> {
    pub fn new(
        host: &dyn ClientHost,
        draw: &'a mut dyn DrawContext,
    ) -> Self {
        let pixel = 1.0 / host.gui_scale().unwrap_or(1).max(1) as f32;
        Self { draw, origin: [0.0; 2], scale: 1.0, pixel }
    }

    pub fn move_to(&mut self, origin: [f32; 2], scale: f32) {
        self.origin = origin;
        self.scale = scale;
    }

    pub fn plain(draw: &'a mut dyn DrawContext) -> Self {
        Self { draw, origin: [0.0; 2], scale: 1.0, pixel: 1.0 }
    }

    // --------- shapes ---------

    pub fn fill(&mut self, [x, y, w, h]: [f32; 4], argb: u32) {
        let [left, top] = self.place([x, y]);
        let [right, bottom] = self.place([x + w, y + h]);
        let w = (right - left).max(self.pixel);
        let h = (bottom - top).max(self.pixel);
        self.draw.fill([left, top, w, h], argb);
    }

    // --------- smooth shapes ---------

    pub fn disc(&mut self, center: [f32; 2], radius: f32, argb: u32) {
        let (radius, soft) = (radius * self.scale, self.pixel / 2.0);
        self.bands(center, &[(0.0, argb), (radius - soft, argb), (radius + soft, clear(argb))]);
    }

    pub fn ring(&mut self, center: [f32; 2], radius: f32, width: f32, argb: u32) {
        let soft = self.pixel / 2.0;
        let outer = radius * self.scale;
        let inner = outer - (width * self.scale).max(self.pixel);
        let edges = [
            (inner - soft, clear(argb)),
            (inner + soft, argb),
            (outer - soft, argb),
            (outer + soft, clear(argb)),
        ];
        self.bands(center, &edges);
    }

    pub fn line(&mut self, ends: [[f32; 2]; 2], width: f32, argb: u32) {
        let [a, b] = ends.map(|end| self.exact(end));
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let length = dx.hypot(dy).max(f32::EPSILON);
        let (dx, dy) = (dx / length, dy / length);
        let (half, soft) = ((width * self.scale).max(self.pixel) / 2.0, self.pixel / 2.0);
        let a = [a[0] - dx * half, a[1] - dy * half];
        let b = [b[0] + dx * half, b[1] + dy * half];
        let edges = [
            (-half - soft, clear(argb)),
            (soft - half, argb),
            (half - soft, argb),
            (half + soft, clear(argb)),
        ];
        let point = |end: [f32; 2], (side, argb): (f32, u32)| GuiVertex {
            pos: [end[0] - dy * side, end[1] + dx * side],
            argb,
        };
        let mut triangles = Vec::new();
        for pair in edges.windows(2) {
            let [near, far] = [pair[0], pair[1]];
            triangles.extend(split([point(a, near), point(b, near), point(b, far), point(a, far)]));
        }
        self.draw.triangles(&triangles);
    }

    fn bands(&mut self, center: [f32; 2], edges: &[(f32, u32)]) {
        let [x, y] = self.exact(center);
        let point = |side: usize, (radius, argb): (f32, u32)| {
            let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            GuiVertex { pos: [x + cos * radius, y + sin * radius], argb }
        };
        let mut triangles = Vec::new();
        for pair in edges.windows(2) {
            let [near, far] = [pair[0], pair[1]];
            for side in 0..SIDES {
                let next = side + 1;
                triangles.extend(split([
                    point(side, near),
                    point(next, near),
                    point(next, far),
                    point(side, far),
                ]));
            }
        }
        self.draw.triangles(&triangles);
    }

    // --------- items ---------

    pub fn item(&mut self, stack: &ItemStack, [x, y]: [f32; 2], size: f32) {
        let at = self.place([x, y]);
        self.draw.item_stack(stack, at, size * self.scale);
        if stack.count() > 1 {
            let count = short(stack.count());
            let left = x + size + 1.0 - self.text_width(&count);
            self.text(&count, [left, y + size - 7.0], u32::MAX);
        }
    }

    // --------- text ---------

    pub fn text(&mut self, text: &str, at: [f32; 2], argb: u32) {
        let at = self.place(at);
        self.draw.text_scaled(text, at, argb, true, self.text_scale());
    }

    pub fn text_middle(&mut self, text: &str, [x, middle]: [f32; 2], argb: u32) {
        let top = middle - HALF_TEXT * self.text_scale() / self.scale;
        self.text(text, [x, top], argb);
    }

    pub fn text_width(&self, text: &str) -> f32 {
        self.draw.text_width(text) * self.text_scale() / self.scale
    }

    fn text_scale(&self) -> f32 {
        (self.scale / self.pixel).round().max(1.0) * self.pixel
    }

    fn exact(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| self.origin[i] + at[i] * self.scale)
    }

    fn place(&self, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|i| {
            (self.exact(at)[i] / self.pixel).round() * self.pixel
        })
    }
}

fn short(count: u32) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..10_000 => format!("{}.{}k", count / 1_000, count % 1_000 / 100),
        _ => format!("{}k", count / 1_000),
    }
}

fn clear(argb: u32) -> u32 {
    argb & 0x00FF_FFFF
}

fn split([a, b, c, d]: [GuiVertex; 4]) -> [[GuiVertex; 3]; 2] {
    [[a.clone(), b, c.clone()], [a, c, d]]
}
