use super::cones::{Cone, Shape, Skin, Volcanoes, volcanoes};
use super::forms::{Form, Tint};
use super::land::VolcanoField;
use super::landmarks::add_debris;
use super::lava_flows::add_flow;
use super::magma::{Magma, magma};
use super::noise::{At, plates, smooth, step};

#[derive(Clone, Copy, PartialEq)]
pub enum VolcanoGround {
    Rock,
    OldLava { seam: bool },
    Scoria { red: bool },
    Soil,
    Ash,
    Core,
    Dome { seam: bool, hot: bool },
    Pit,
    Vent,
    Lava { open: f64 },
}

pub struct VolcanoSpot {
    pub height: f64,
    pub lava: Option<f64>,
    pub ground: VolcanoGround,
    pub cone: Option<usize>,
    pub magma: Option<Magma>,
}

// --------- the whole field ---------

pub fn volcano_spot(at: &At, field: &VolcanoField) -> VolcanoSpot {
    let all = volcanoes(at.seed, field);
    let plain = plain(at);
    let mut spot = old_ground(at, field, plain);
    for (number, cone) in all.cones.iter().enumerate() {
        let away = (at.x - cone.x).hypot(at.z - cone.z);
        if away < cone.reach * 1.1 {
            add_cone(at, &mut spot, number, cone, plain);
        }
    }
    for cone in all.cones.iter().filter(|cone| cone.has_debris()) {
        add_debris(at, &mut spot, cone);
    }
    let in_lake = spot.lava.is_some();
    for cone in all.cones.iter().filter(|cone| cone.flow.is_some()) {
        add_flow(at, &mut spot, cone, &all.cones);
    }
    sink_caldera(at, &all, &mut spot);
    spot.magma = magma(at, &all.cones, in_lake && spot.lava.is_some());
    spot
}

pub fn plain(at: &At) -> f64 {
    7.0 + 8.0 * at.wide(711, 260.0, 4)
}

// --------- between the cones: swollen plates of old lava, and gravel ---------

fn old_ground(at: &At, field: &VolcanoField, plain: f64) -> VolcanoSpot {
    let lava = at.patch(712, 420.0, 0.44, 0.56);
    let edge = plates(at.seed, 713, at.x / 15.0, at.z / 15.0) * 15.0;
    let height = plain + 2.4 * lava * step(0.0, 5.0, edge);
    let ground = match lava {
        _ if field.inside < 0.10 => VolcanoGround::Soil,
        0.5.. => VolcanoGround::OldLava { seam: edge < 1.2 },
        _ if at.wide(714, 70.0, 3) > 0.42 => VolcanoGround::Scoria { red: at.wide(715, 110.0, 3) > 0.62 },
        _ => VolcanoGround::Rock,
    };
    VolcanoSpot { height, lava: None, ground, cone: None, magma: None }
}

// --------- one cone ---------

fn add_cone(at: &At, spot: &mut VolcanoSpot, number: usize, cone: &Cone, plain: f64) {
    let shape = cone.shape(at, plain);
    let inside = shape.across < 1.0;
    let higher = shape.height > spot.lava.unwrap_or(spot.height);
    let buried = cone.base + cone.rim < spot.height;
    if !higher && (!inside || buried) {
        return;
    }
    spot.height = shape.height;
    spot.lava = None;
    spot.cone = Some(number);
    spot.ground = cone_ground(at, cone, &shape);
    if let Some(level) = shape.lake {
        spot.height = level - 3.0;
        spot.lava = Some(level);
        spot.ground = VolcanoGround::Lava { open: 0.5 };
    }
}

fn cone_ground(at: &At, cone: &Cone, shape: &Shape) -> VolcanoGround {
    let patch = at.wide(716, 34.0, 3);
    let Tint { red, dark, ash } = cone.tint;
    let past_rim = shape.down * (cone.reach - cone.crater);
    let to = |far: f64| shape.down < 2.0 * far * patch;
    match shape.skin {
        _ if cone.form == Form::Cinder => VolcanoGround::Scoria { red: shape.down < 0.55 + 0.9 * (patch - 0.5) },
        Skin::Core => VolcanoGround::Core,
        Skin::Dome { seam } => VolcanoGround::Dome { seam, hot: cone.live },
        Skin::Crater if cone.has_lake() && shape.across < cone.pool + 0.16 => VolcanoGround::Pit,
        _ if cone.live && shape.across > 0.80 && past_rim < (0.09 * cone.reach).min(20.0) * (0.4 + 1.2 * patch) => VolcanoGround::Vent,
        Skin::Crater => VolcanoGround::Rock,
        _ if cone.form == Form::Shield && !cone.live => {
            VolcanoGround::OldLava { seam: plates(at.seed, 717, at.x / 13.0, at.z / 13.0) * 13.0 < 1.1 }
        }
        _ if to(red) => VolcanoGround::Scoria { red: true },
        _ if to(dark) || !cone.live && shape.cut > 4.0 => VolcanoGround::Scoria { red: false },
        _ if at.wide(718, 55.0, 3) < ash => VolcanoGround::Ash,
        _ => VolcanoGround::Rock,
    }
}

// --------- an old volcano that fell in, now a lake ---------

fn sink_caldera(at: &At, all: &Volcanoes, spot: &mut VolcanoSpot) {
    let Some([x, z, reach]) = all.caldera else {
        return;
    };
    let [dx, dz] = [at.x - x, at.z - z];
    let long = dx.hypot(dz).max(0.01);
    let ring = |salt, zoom: f64| smooth(at.seed, salt, dx / long * zoom + 40.0, dz / long * zoom);
    let away = long / (reach * (1.0 + 0.28 * (ring(721, 1.5) - 0.5) + 0.10 * (ring(722, 5.0) - 0.5)));
    if away > 1.7 {
        return;
    }
    let outside = step(1.0, 1.7, away);
    let wall = step(0.86, 0.93, away) * 0.55 + step(0.95, 1.0, away) * 0.45;
    let lake = 1.0 - step(0.70, 0.86, away);
    let tall = 24.0 + 26.0 * ring(723, 2.0);
    let bowl = tall * wall * (1.0 - outside) + 4.0 * (1.0 - lake) - 15.0 * lake;
    spot.height = bowl + (spot.height - bowl) * outside;
    if away < 1.0 {
        spot.lava = None;
        spot.ground = VolcanoGround::Rock;
    }
}
