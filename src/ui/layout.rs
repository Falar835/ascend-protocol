use crate::ui::entry::Entry;

pub const RADIUS: f32 = 12.5;
pub const SMALL_RADIUS: f32 = 9.5;

const REFERENCE: [f32; 2] = [640.0, 360.0];
const RAIL_X: f32 = 26.0;
const RAIL_Y: f32 = 0.45;
const RAIL_STEP: f32 = 34.0;
const RAIL_WIDTH: f32 = 46.0;

// --------- same shape on every screen ---------

#[derive(Clone, Copy, Default)]
pub struct Layout {
    pub screen: [f32; 2],
    pub fit: f32,
    pub scale: f32,
}

impl Layout {
    pub fn new(screen: [f32; 2], percent: u32) -> Self {
        let fit = (screen[0] / REFERENCE[0]).min(screen[1] / REFERENCE[1]);
        Self { screen, fit, scale: fit * percent as f32 / 100.0 }
    }

    pub fn rail(&self) -> [f32; 2] {
        [0.0, self.screen[1] * RAIL_Y]
    }

    pub fn room(&self) -> [f32; 4] {
        let left = RAIL_WIDTH * self.scale;
        [left, 0.0, self.screen[0] - left, self.screen[1]]
    }
}

pub fn on_screen(origin: [f32; 2], scale: f32, [x, y, w, h]: [f32; 4]) -> [f32; 4] {
    [origin[0] + x * scale, origin[1] + y * scale, w * scale, h * scale]
}

// --------- main menu ---------

pub fn rail() -> impl Iterator<Item = (Entry, [f32; 2])> {
    let entries = crate::ui::entry::ENTRIES;
    let top = (entries.len() as f32 - 1.0) * RAIL_STEP / -2.0;
    entries
        .into_iter()
        .enumerate()
        .map(move |(index, entry)| (entry, [RAIL_X, top + index as f32 * RAIL_STEP]))
}

// --------- window parts, from the size of the window ---------

pub const HEADER: f32 = 37.0;
pub const TITLE_BAR: f32 = 26.0;
pub const CRUMB: [f32; 2] = [14.0, 13.0];
pub const TITLE: [f32; 2] = [40.0, 2.0];
pub const FOOTER: f32 = 35.0;

pub fn close([w, _]: [f32; 2]) -> [f32; 2] {
    [w - 13.0, 13.0]
}

pub fn panel([w, h]: [f32; 2]) -> [f32; 4] {
    [0.0, HEADER, w, h - HEADER]
}

pub fn hint([w, h]: [f32; 2]) -> [f32; 4] {
    [10.0, h - 33.0, w - 20.0, 24.0]
}

pub fn size_row([w, _]: [f32; 2]) -> [f32; 4] {
    [16.0, 53.0, w - 32.0, 30.0]
}

pub fn smaller([w, _]: [f32; 2]) -> [f32; 2] {
    [w - 88.0, 68.0]
}

pub fn size_value([w, _]: [f32; 2]) -> [f32; 2] {
    [w - 60.0, 68.0]
}

pub fn larger([w, _]: [f32; 2]) -> [f32; 2] {
    [w - 32.0, 68.0]
}

// --------- rectangles ---------

pub fn around([x, y]: [f32; 2], radius: f32) -> [f32; 4] {
    [x - radius, y - radius, radius * 2.0, radius * 2.0]
}

pub fn contains([x, y, w, h]: [f32; 4], [px, py]: [f32; 2]) -> bool {
    px >= x && py >= y && px < x + w && py < y + h
}

pub fn shared([x, y, w, h]: [f32; 4], [ox, oy, ow, oh]: [f32; 4]) -> Option<[f32; 4]> {
    let (left, top) = (x.max(ox), y.max(oy));
    let (right, bottom) = ((x + w).min(ox + ow), (y + h).min(oy + oh));
    (left < right && top < bottom).then(|| [left, top, right - left, bottom - top])
}
