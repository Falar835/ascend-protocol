use super::forms::{self, Form, Size, Tint};
use super::land::VolcanoField;
use super::landmarks::{self, Vent};
use super::noise::{At, mix_to, random, smooth, step};
use super::volcanoes::plain;
use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

pub struct Cone {
    pub x: f64,
    pub z: f64,
    pub base: f64,
    pub tall: f64,
    pub reach: f64,
    pub crater: f64,
    pub curve: f64,
    pub pool: f64,
    pub rim: f64,
    pub deep: f64,
    pub form: Form,
    pub tint: Tint,
    pub big: bool,
    pub live: bool,
    pub lava: bool,
    pub gap: Option<Gap>,
    pub flow: Option<f64>,
    pub vents: Vec<Vent>,
    pub salt: u64,
}

// --------- a gap in the rim ---------

pub struct Gap {
    pub ahead: [f64; 2],
    pub half: f64,
}

pub struct Volcanoes {
    pub cones: Vec<Cone>,
    pub caldera: Option<[f64; 3]>,
}

// --------- which volcanoes a field has, worked out once ---------

type Known = ((i64, [i32; 2]), Rc<Volcanoes>);

pub fn volcanoes(seed: i64, field: &VolcanoField) -> Rc<Volcanoes> {
    thread_local!(static LAST: RefCell<Option<Known>> = const { RefCell::new(None) });
    let key = (seed, field.id);
    LAST.with_borrow_mut(|last| match last {
        Some((known, all)) if *known == key => all.clone(),
        _ => {
            let all = Rc::new(build(seed, field));
            *last = Some((key, all.clone()));
            all
        }
    })
}

fn build(seed: i64, field: &VolcanoField) -> Volcanoes {
    let luck = |salt: u64, number: i32| {
        random(seed, 700 + salt + number as u64 * 16, field.id[0], field.id[1])
    };
    let count = 5 + (luck(8, 0) * 3.0) as i32 + 10 + (luck(8, 1) * 11.0) as i32;
    let forms = forms::deal(&luck);
    let mut cones: Vec<Cone> = Vec::new();
    for number in (0..count).filter(|number| *number != 1 || luck(2, 1) >= 0.4) {
        let form = forms.get(number as usize).copied().unwrap_or(Form::Cinder);
        let cone = cone(seed, field, &luck, number, form);
        let apart = |other: &Cone| (other.x - cone.x).hypot(other.z - cone.z) > other.closed() + cone.reach;
        if form != Form::Cinder || cones.iter().filter(|other| other.form != Form::Cinder).all(apart) {
            cones.push(cone);
        }
    }
    let caldera = (luck(9, 0) < 0.6).then(|| sunken(field, &cones, luck(5, 0), 190.0 + 110.0 * luck(6, 0))).flatten();
    for at in 0..cones.len() {
        if cones[at].flow.is_some() {
            let ahead = open_way(&cones, at, caldera, luck(12, at as i32) * TAU);
            let half = if cones[at].big { 9.0 } else { 6.0 };
            let half = if cones[at].form == Form::Breach { cones[at].crater * 0.60 } else { half };
            cones[at].gap = Some(Gap { ahead, half });
        }
        if cones[at].form == Form::Many {
            cones[at].vents = landmarks::vents(seed, &cones[at]);
        }
    }
    Volcanoes { cones, caldera }
}

// --------- the sunken volcano takes the emptiest side of the field ---------

fn sunken(field: &VolcanoField, cones: &[Cone], luck: f64, reach: f64) -> Option<[f64; 3]> {
    let room = |[x, z]: [f64; 2]| {
        let main = cones.iter().filter(|cone| cone.form != Form::Cinder);
        main.map(|cone| (cone.x - x).hypot(cone.z - z) - cone.closed() - 1.7 * reach).fold(f64::MAX, f64::min)
    };
    let ways = (0..12).map(|one| (luck + f64::from(one) / 12.0) * TAU);
    let places = ways.map(|turn| [field.x + turn.cos() * 0.66 * field.reach, field.z + turn.sin() * 0.66 * field.reach]);
    let [x, z] = places.max_by(|a, b| room(*a).total_cmp(&room(*b)))?;
    (room([x, z]) > 0.0).then_some([x, z, reach])
}

fn cone(seed: i64, field: &VolcanoField, luck: &impl Fn(u64, i32) -> f64, number: i32, form: Form) -> Cone {
    let own = |salt| luck(salt, number);
    let big = number < 2;
    let live = form.is_live(number, own(4));
    let Size { tall, reach, crater, curve, pool } = form.size(big, live, &own);
    let (turn, out) = match number {
        0 => (own(0), 0.03 + 0.12 * own(3)),
        1..forms::MAIN => (luck(0, 0) + (f64::from(number) + 0.6 * own(0)) / 6.0, 0.42 + 0.24 * own(3)),
        _ => (own(0), 0.15 + 0.62 * own(3)),
    };
    let [x, z] = [turn * TAU, turn * TAU + TAU / 4.0].map(f64::cos);
    let [x, z] = [field.x + x * out * field.reach, field.z - z * out * field.reach];
    let base = plain(&At { seed, x, z });
    let lava = live && (form != Form::Steep || number == 0 || own(10) < 0.5);
    let often = if form == Form::Shield { 0.75 } else { 0.45 };
    let far = if form == Form::Shield { 1.0 + 0.35 * own(13) } else { 1.05 + 0.55 * own(13) };
    let flow = (lava && form != Form::Dome && own(11) < often).then_some(reach * far);
    let way = own(12) * TAU;
    let gap = match form {
        Form::Breach => Some(crater * 0.60),
        Form::Cinder if own(14) < 0.45 => Some(crater * 0.45),
        _ => None,
    };
    let gap = gap.map(|half| Gap { ahead: [way.cos(), way.sin()], half });
    let tint = form.tint(live, &own);
    let salt = 7300 + number as u64 * 16;
    let mut cone = Cone {
        x, z, base, tall, reach, crater, curve, pool, form, tint, big, live, lava, gap, flow, salt,
        rim: 0.0, deep: 0.0, vents: Vec::new(),
    };
    cone.rim = cone.flank(crater);
    cone.deep = form.deep(live, cone.rim, crater, own(19));
    cone
}

// --------- lava runs where no other cone stands in the way ---------

fn open_way(cones: &[Cone], from: usize, caldera: Option<[f64; 3]>, start: f64) -> [f64; 2] {
    let cone = &cones[from];
    let room = |ahead: &[f64; 2]| {
        [0.7, 1.0, 1.3, 1.6].iter().fold(f64::MAX, |least, far| {
            let [x, z] = [cone.x + ahead[0] * cone.reach * far, cone.z + ahead[1] * cone.reach * far];
            let sunk = caldera.map_or(f64::MAX, |[sx, sz, wide]| (sx - x).hypot(sz - z) - 1.8 * wide);
            let others = cones.iter().enumerate().filter(|(at, _)| *at != from);
            others.fold(least.min(sunk), |least, (_, other)| {
                least.min((other.x - x).hypot(other.z - z) - other.reach)
            })
        })
    };
    let ways = (0..12).map(|one| start + f64::from(one) * TAU / 12.0).map(|way| [way.cos(), way.sin()]);
    ways.max_by(|a, b| room(a).total_cmp(&room(b))).unwrap_or([1.0, 0.0])
}

// --------- shape at one spot ---------

pub struct Shape {
    pub height: f64,
    pub across: f64,
    pub down: f64,
    pub cut: f64,
    pub lake: Option<f64>,
    pub skin: Skin,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Skin {
    Side,
    Crater,
    Dome { seam: bool },
    Core,
}

struct Spot<'a> {
    at: &'a At,
    out: [f64; 2],
    away: f64,
    down: f64,
}

impl Cone {
    pub fn lake(&self) -> f64 {
        self.base + self.rim - self.deep
    }

    pub fn flank(&self, away: f64) -> f64 {
        let down = (away / self.reach).clamp(0.0, 1.0);
        match self.form {
            Form::Shield => self.tall * (1.0 - down.powf(1.5)).powf(self.curve + 0.4),
            Form::Neck => 11.0 * (1.0 - down).powi(2),
            _ => self.tall * (1.0 - down).powf(self.curve),
        }
    }

    // --------- how far out nothing else may stand ---------

    pub fn closed(&self) -> f64 {
        match self.form {
            Form::Many => self.crater * 5.0 + self.reach * 0.06,
            Form::Neck => self.reach,
            _ => self.crater * 1.2,
        }
    }

    pub fn has_debris(&self) -> bool {
        self.form == Form::Breach && !self.live
    }

    pub fn has_lake(&self) -> bool {
        self.lava && self.form != Form::Dome
    }

    // --------- 0 in the middle of the crater, 1 on its rim ---------

    pub fn across(&self, at: &At) -> f64 {
        let [dx, dz] = [at.x - self.x, at.z - self.z];
        let long = dx.hypot(dz).max(0.01);
        let ring = |salt, zoom: f64| {
            smooth(at.seed, self.salt + salt, dx / long * zoom + 40.0, dz / long * zoom) - 0.5
        };
        long / self.crater * (1.0 + 0.16 * ring(1, 1.4) + 0.12 * ring(2, 5.0))
    }

    // --------- how far ahead through the gap, and how far beside it ---------

    pub fn through(&self, at: &At) -> Option<[f64; 2]> {
        let [ahead_x, ahead_z] = self.gap.as_ref()?.ahead;
        let [dx, dz] = [at.x - self.x, at.z - self.z];
        let ahead = dx * ahead_x + dz * ahead_z;
        let bend = smooth(at.seed, self.salt + 8, ahead / 130.0, 0.5) - 0.5;
        let beside = dz * ahead_x - dx * ahead_z - bend * 0.5 * (ahead - 1.3 * self.crater).clamp(0.0, 200.0);
        Some([ahead, beside])
    }

    pub fn shape(&self, at: &At, plain: f64) -> Shape {
        let [dx, dz] = [at.x - self.x, at.z - self.z];
        let long = dx.hypot(dz).max(0.01);
        let out = [dx / long, dz / long];
        let ring = |salt, zoom: f64| smooth(at.seed, self.salt + salt, out[0] * zoom + 40.0, out[1] * zoom) - 0.5;
        let away = long / (1.0 + 0.18 * ring(0, 1.6));
        let across = self.across(at);
        let down = ((away - self.crater) / (self.reach - self.crater)).clamp(0.0, 1.0);
        let base = mix_to(self.base, plain, step(0.30, 1.0, down));
        if self.form == Form::Neck {
            let up = landmarks::neck(at, self, across);
            let skin = if up > 0.5 { Skin::Core } else { Skin::Side };
            return Shape { height: base + self.flank(away) + up, across, down, cut: 0.0, lake: None, skin };
        }
        let spot = Spot { at, out, away, down };
        let flank = self.flank(away.max(self.crater));
        let lift = (self.rim * 0.26).min(self.deep * 0.8) * ring(3, 1.7) * (1.0 - down).powi(4);
        let through = self.through(at).filter(|[ahead, _]| *ahead > 0.0);
        let beside_flow = match (self.flow, through) {
            (Some(_), Some([_, beside])) => step(9.0, 26.0, beside.abs()),
            _ => 1.0,
        };
        let cut = self.gully(&spot) * beside_flow;
        let up = if across < 1.0 { self.crater_up(across) } else { 1.0 };
        let mut height = flank - cut - self.deep * (1.0 - up) + lift * up + self.boulder(&spot, across);
        if let (Some(gap), Some([ahead, beside])) = (&self.gap, through) {
            let slid = self.form == Form::Breach;
            let past = (ahead - 0.65 * self.crater).max(0.0);
            let half = gap.half + if slid { 0.25 * past } else { 0.0 };
            let soft = if slid { half * 1.35 + 3.0 } else { half * 1.7 + 3.0 };
            let open = 1.0 - step(half, soft, beside.abs());
            let floor = self.rim - self.deep - if slid { 0.10 * past } else { 0.0 };
            height += (floor.min(height) - height) * open;
        }
        if self.form == Form::Breach && self.flow.is_none() {
            height += self.rubble(at, across) * (1.0 - step(0.10, 0.40, down));
        }
        let mut skin = if across < 1.0 { Skin::Crater } else { Skin::Side };
        if let Some((up, plug)) = landmarks::dome(at, self, across).filter(|_| self.form == Form::Dome) {
            height = self.rim - self.deep + up;
            skin = plug;
        }
        let lake = (self.has_lake() && across < self.pool).then(|| self.lake());
        let mut shape = Shape { height: base + height, across, down, cut, lake, skin };
        landmarks::add_vents(at, self, &mut shape);
        shape
    }

    // --------- crater: steep walls with a ledge while alive, a filled bowl when dead ---------

    fn crater_up(&self, across: f64) -> f64 {
        match (self.form, self.live) {
            (Form::Shield, true) => step(self.pool + 0.07, self.pool + 0.22, across),
            (Form::Breach | Form::Dome, _) => step(0.68, 0.98, across),
            (Form::Cinder, _) => across * across,
            (_, true) => 0.40 * step(0.60, 0.70, across) + 0.60 * step(0.84, 0.98, across),
            (_, false) => step(0.25, 1.0, across),
        }
    }

    // --------- rain cuts gullies from the rim to the foot, deeper with age ---------

    fn gully(&self, spot: &Spot) -> f64 {
        let Spot { at, out, away, down } = *spot;
        let most = match (self.form, self.live) {
            (Form::Cinder, _) => 0.8,
            (Form::Shield, _) => 1.4,
            (Form::Steep, false) => 6.0 + self.tall * 0.10,
            (_, false) => 5.0 + self.tall * 0.05,
            (Form::Steep, true) => 5.0,
            (_, true) => 3.2,
        };
        let grown = step(0.02, if self.live { 0.22 } else { 0.32 }, down) * (1.0 - step(0.70, 1.0, down));
        if grown <= 0.0 {
            return 0.0;
        }
        let count = (TAU * 0.45 * self.reach / 24.0).round();
        let uneven = smooth(at.seed, self.salt + 4, out[0] * 4.0 + 40.0, out[1] * 4.0) - 0.5;
        let bend = smooth(at.seed, self.salt + 5, at.x / 42.0, at.z / 42.0) - 0.5;
        let turn = out[1].atan2(out[0]) / TAU + 0.5;
        let along = turn * count + 1.8 * uneven + 0.8 * bend;
        let number = along.floor().rem_euclid(count) as i32;
        let strength = 0.45 + 0.55 * random(at.seed, self.salt + 6, number, 0);
        let middle = 1.0 - (2.0 * along.rem_euclid(1.0) - 1.0).abs();
        let room = TAU * away / count * 0.40;
        most.min(room) * strength * grown * middle.powf(1.2)
    }

    // --------- fallen rock all over the floor of a side that slid away ---------

    fn rubble(&self, at: &At, across: f64) -> f64 {
        let from = if self.lava { self.pool + 0.12 } else { -0.4 };
        let lump = |salt, zoom: f64| smooth(at.seed, self.salt + salt, at.x / zoom, at.z / zoom);
        let heap = 7.0 * (lump(9, 14.0) - 0.30).max(0.0) + 4.0 * step(0.66, 0.92, lump(10, 4.5));
        heap * step(from, from + 0.35, across)
    }

    // --------- broken rock along the rim ---------

    fn boulder(&self, spot: &Spot, across: f64) -> f64 {
        if !self.live || self.form == Form::Shield || across < 0.97 || spot.down > 0.09 {
            return 0.0;
        }
        let lump = smooth(spot.at.seed, self.salt + 7, spot.at.x / 3.4, spot.at.z / 3.4);
        3.0 * step(0.74, 0.90, lump)
    }
}
