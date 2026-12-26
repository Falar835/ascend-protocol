use super::noise::mix_to;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Steep,
    Shield,
    Breach,
    Many,
    Dome,
    Neck,
    Cinder,
}

pub const MAIN: i32 = 7;
const ALL: [Form; 6] = [Form::Steep, Form::Shield, Form::Breach, Form::Many, Form::Dome, Form::Neck];

// --------- every field deals out all six forms before one comes back ---------

pub fn deal(luck: &impl Fn(u64, i32) -> f64) -> [Form; MAIN as usize] {
    let mut forms = ALL;
    for last in (1..forms.len()).rev() {
        forms.swap(last, (luck(15, last as i32) * (last + 1) as f64) as usize);
    }
    let lake = forms.iter().position(|form| form.can_have_lake()).unwrap_or(0);
    forms.swap(0, lake);
    std::array::from_fn(|number| forms[number % forms.len()])
}

pub struct Size {
    pub tall: f64,
    pub reach: f64,
    pub crater: f64,
    pub curve: f64,
    pub pool: f64,
}

// --------- colours of one volcano: how far down red, dark and ash go ---------

pub struct Tint {
    pub red: f64,
    pub dark: f64,
    pub ash: f64,
}

impl Form {
    fn can_have_lake(self) -> bool {
        !matches!(self, Form::Dome | Form::Neck)
    }

    pub fn is_live(self, number: i32, luck: f64) -> bool {
        match number {
            _ if matches!(self, Form::Neck | Form::Cinder) => false,
            0 => true,
            6 => false,
            _ => luck < 0.5,
        }
    }

    // --------- each side of a form is drawn on its own, so no two match ---------

    pub fn size(self, big: bool, live: bool, luck: &impl Fn(u64) -> f64) -> Size {
        let pick = |salt, from, to| mix_to(from, to, luck(salt));
        let tall = |large: [f64; 2], small: [f64; 2]| {
            let [from, to] = if big { large } else { small };
            pick(1, from, to)
        };
        let (tall, wide, crater, curve, pool) = match self {
            Form::Steep if live => (tall([140.0, 185.0], [80.0, 120.0]), pick(16, 1.7, 2.2), pick(17, 0.075, 0.105), pick(18, 1.8, 2.5), 0.50),
            Form::Steep => (tall([115.0, 150.0], [60.0, 100.0]), pick(16, 1.9, 2.5), pick(17, 0.10, 0.15), pick(18, 1.5, 1.9), 0.0),
            Form::Shield => (tall([42.0, 64.0], [27.0, 42.0]), pick(16, 8.5, 10.5), pick(17, 0.095, 0.145), pick(18, 1.1, 1.7), 0.70),
            Form::Breach => (tall([115.0, 150.0], [65.0, 95.0]), pick(16, 2.2, 2.8), pick(17, 0.22, 0.29), pick(18, 1.3, 1.7), 0.32),
            Form::Many => (tall([100.0, 135.0], [62.0, 90.0]), pick(16, 2.6, 3.4), pick(17, 0.085, 0.115), pick(18, 1.2, 1.6), 0.50),
            Form::Dome => (tall([90.0, 120.0], [55.0, 85.0]), pick(16, 2.2, 2.9), pick(17, 0.19, 0.26), pick(18, 1.3, 1.8), 0.32),
            Form::Neck => (tall([80.0, 115.0], [55.0, 90.0]), pick(16, 1.6, 2.2), pick(17, 0.13, 0.18), 2.0, 0.0),
            Form::Cinder => (pick(1, 15.0, 30.0), 2.0, 0.24, 1.55, 0.0),
        };
        let reach = tall * wide;
        Size { tall, reach, crater: reach * crater, curve, pool }
    }

    pub fn deep(self, live: bool, rim: f64, crater: f64, luck: f64) -> f64 {
        match self {
            Form::Steep if live => (rim * 0.24).min(crater * 1.1),
            Form::Many if live => (rim * 0.24).min(26.0),
            Form::Steep | Form::Many => mix_to(4.0, 7.0, luck),
            Form::Shield => mix_to(8.0, 13.0, luck) * if live { 1.0 } else { 0.5 },
            Form::Breach => rim * mix_to(0.52, 0.66, luck),
            Form::Dome => (rim * mix_to(0.28, 0.38, luck)).min(30.0),
            Form::Neck => 0.0,
            Form::Cinder => rim * 0.50,
        }
    }

    pub fn tint(self, live: bool, luck: &impl Fn(u64) -> f64) -> Tint {
        let worn = if live { 1.0 } else { 0.55 };
        let red = (luck(21) * 0.75 - 0.15).max(0.0) * worn;
        let dark = red + (luck(22) * 0.80 - 0.20).max(0.0) * worn;
        let ash = (luck(23) * 1.1 - 0.25).max(0.0);
        match self {
            Form::Neck => Tint { red: 0.0, dark: dark * 0.5, ash },
            Form::Shield => Tint { red: red * 0.3, dark: dark * 0.4, ash: 0.0 },
            _ => Tint { red, dark, ash },
        }
    }
}
