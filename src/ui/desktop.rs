use crate::ui::entry::{ENTRIES, Entry};
use crate::ui::frame::{Frame, Grip};
use crate::ui::layout::Layout;
use crate::ui::settings::{read_file, write_file};
use mod_api::ClientHost;

const FILE: &str = "ascend_protocol-windows.txt";

// --------- all open windows, the last one is in front ---------

#[derive(Default)]
pub struct Desktop {
    open: Vec<Entry>,
    places: Vec<Place>,
    held: Option<Held>,
}

#[derive(Clone, Copy)]
struct Place {
    entry: Entry,
    at: [f32; 2],
    size: [f32; 2],
}

#[derive(Clone, Copy)]
struct Held {
    grip: Grip,
    frame: Frame,
    mouse: [f32; 2],
}

impl Desktop {
    pub fn show(&mut self, entry: Entry) {
        self.close(entry);
        self.open.push(entry);
    }

    pub fn close(&mut self, entry: Entry) {
        self.open.retain(|other| *other != entry);
    }

    pub fn is_shown(&self, entry: Entry) -> bool {
        self.open.contains(&entry)
    }

    pub fn frames(&self, layout: Layout) -> Vec<Frame> {
        self.open.iter().map(|entry| self.frame(*entry, layout)).collect()
    }

    pub fn frame(&self, entry: Entry, layout: Layout) -> Frame {
        match self.places.iter().find(|place| place.entry == entry) {
            Some(place) => {
                let at = place.at.map(|side| side * layout.fit);
                Frame::fitted(entry, at, place.size, layout)
            }
            None => Frame::first(entry, layout),
        }
    }

    pub fn at(&self, mouse: [f32; 2], layout: Layout) -> Option<Frame> {
        self.frames(layout).into_iter().rev().find(|frame| frame.is_at(mouse))
    }

    // --------- drag with the mouse ---------

    pub fn hold(&mut self, mouse: [f32; 2], layout: Layout) {
        self.held = self.at(mouse, layout).and_then(|frame| {
            let grip = frame.grip(mouse)?;
            Some(Held { grip, frame, mouse })
        });
    }

    pub fn held(&self) -> Option<(Entry, Grip)> {
        self.held.map(|held| (held.frame.entry, held.grip))
    }

    pub fn follow(&mut self, mouse: [f32; 2], layout: Layout) {
        let Some(Held { grip, frame, mouse: start }) = self.held else {
            return;
        };
        if mouse != start {
            let by = [0, 1].map(|i| mouse[i] - start[i]);
            self.keep(frame.dragged(grip, by, layout), layout);
        }
    }

    pub fn release(&mut self) -> bool {
        self.held.take().is_some()
    }

    fn keep(&mut self, frame: Frame, layout: Layout) {
        let at = frame.at.map(|side| side / layout.fit);
        self.places.retain(|place| place.entry != frame.entry);
        self.places.push(Place { entry: frame.entry, at, size: frame.size });
    }

    // --------- file ---------

    pub fn load(&mut self, host: &dyn ClientHost) {
        if let Some(text) = read_file(host, FILE) {
            self.places = text.lines().filter_map(place_from).collect();
        }
    }

    pub fn save(&self, host: &dyn ClientHost) {
        let lines: Vec<String> = self.places.iter().map(line_from).collect();
        write_file(host, FILE, &lines.join("\n"));
    }
}

fn line_from(Place { entry, at: [x, y], size: [w, h] }: &Place) -> String {
    format!("{} {x:.1} {y:.1} {w:.1} {h:.1}", entry.name())
}

fn place_from(line: &str) -> Option<Place> {
    let mut words = line.split_whitespace();
    let name = words.next()?;
    let entry = ENTRIES.into_iter().find(|entry| entry.name() == name)?;
    let mut number = || words.next()?.parse::<f32>().ok().filter(|number| number.is_finite());
    Some(Place { entry, at: [number()?, number()?], size: [number()?, number()?] })
}
