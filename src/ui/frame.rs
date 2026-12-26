use crate::ui::entry::Entry;
use crate::ui::layout::{self, HEADER, Layout, contains, on_screen};

const EDGE: f32 = 4.0;
const CORNER: f32 = 10.0;

// --------- first size and place of each window ---------

fn first_size(entry: Entry) -> [f32; 2] {
    match entry {
        Entry::Settings => [280.0, 110.0],
        Entry::Inventory => [400.0, 267.0],
        _ => [400.0, 247.0],
    }
}

fn first_place(entry: Entry) -> [f32; 2] {
    match entry {
        Entry::Inventory => [0.15, 0.15],
        Entry::Skills => [0.8, 0.75],
        _ => [0.5, 0.45],
    }
}

fn smallest(entry: Entry) -> [f32; 2] {
    match entry {
        Entry::Inventory => [280.0, 205.0],
        Entry::Skills => [310.0, 220.0],
        _ => [220.0, 100.0],
    }
}

// --------- one window on the screen ---------

#[derive(Clone, Copy)]
pub struct Frame {
    pub entry: Entry,
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub scale: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Start,
    Neither,
    End,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Grip {
    Move,
    Resize([Side; 2]),
}

impl Frame {
    pub fn first(entry: Entry, layout: Layout) -> Self {
        let frame = Self::fitted(entry, [0.0; 2], first_size(entry), layout);
        let ([x, y, w, h], [across, down]) = (layout.room(), first_place(entry));
        let [_, _, width, height] = frame.rect();
        Self { at: [x + (w - width) * across, y + (h - height) * down], ..frame }
    }

    pub fn fitted(entry: Entry, at: [f32; 2], size: [f32; 2], layout: Layout) -> Self {
        let scale = layout.scale;
        let [x, y, w, h] = layout.room();
        let (start, room) = ([x, y], [w, h]);
        let size = [0, 1].map(|i| size[i].max(smallest(entry)[i]).min(room[i] / scale));
        let last = [0, 1].map(|i| start[i] + room[i] - size[i] * scale);
        let at = [0, 1].map(|i| at[i].min(last[i]).max(start[i]));
        Self { entry, at, size, scale }
    }

    pub fn rect(&self) -> [f32; 4] {
        self.on_screen([0.0, 0.0, self.size[0], self.size[1]])
    }

    pub fn on_screen(&self, rect: [f32; 4]) -> [f32; 4] {
        on_screen(self.at, self.scale, rect)
    }

    pub fn is_at(&self, mouse: [f32; 2]) -> bool {
        let [w, h] = self.size;
        let [px, py, pw, ph] = layout::panel(self.size);
        let edges = [px - EDGE, py - EDGE, pw + EDGE * 2.0, ph + EDGE * 2.0];
        contains(self.on_screen([0.0, 0.0, w, h]), mouse) || contains(self.on_screen(edges), mouse)
    }

    // --------- move and resize ---------

    pub fn grip(&self, mouse: [f32; 2]) -> Option<Grip> {
        let [x, y] = [0, 1].map(|i| (mouse[i] - self.at[i]) / self.scale);
        let [w, h] = self.size;
        if y < HEADER - EDGE {
            return Some(Grip::Move);
        }
        let near = |value: f32, start: f32, end: f32, reach: f32| {
            if value < start + reach {
                Side::Start
            } else if value >= end - reach {
                Side::End
            } else {
                Side::Neither
            }
        };
        let sides = [near(x, 0.0, w, EDGE), near(y, HEADER, h, EDGE)];
        if sides == [Side::Neither; 2] {
            return None;
        }
        let corner = [near(x, 0.0, w, CORNER), near(y, HEADER, h, CORNER)];
        let is_corner = !corner.contains(&Side::Neither);
        Some(Grip::Resize(if is_corner { corner } else { sides }))
    }

    pub fn dragged(&self, grip: Grip, by: [f32; 2], layout: Layout) -> Self {
        match grip {
            Grip::Move => {
                let at = [0, 1].map(|i| self.at[i] + by[i]);
                Self::fitted(self.entry, at, self.size, layout)
            }
            Grip::Resize(sides) => self.resized(sides, by, layout),
        }
    }

    fn resized(&self, sides: [Side; 2], by: [f32; 2], layout: Layout) -> Self {
        let [x, y, w, h] = layout.room();
        let (first, last) = ([x, y], [x + w, y + h]);
        let mut frame = *self;
        for i in [0, 1] {
            let end = self.at[i] + self.size[i] * self.scale;
            let least = smallest(self.entry)[i] * self.scale;
            match sides[i] {
                Side::Start => {
                    let start = (self.at[i] + by[i]).min(end - least).max(first[i]);
                    frame.at[i] = start;
                    frame.size[i] = (end - start) / self.scale;
                }
                Side::End => {
                    let end = (end + by[i]).max(self.at[i] + least).min(last[i]);
                    frame.size[i] = (end - self.at[i]) / self.scale;
                }
                Side::Neither => {}
            }
        }
        frame
    }
}
