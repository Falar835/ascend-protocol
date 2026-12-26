use super::cones::{Cone, Shape, Skin};
use super::noise::{At, mix_to, plates, random, smooth, step};
use super::volcanoes::{VolcanoGround, VolcanoSpot};
use std::f64::consts::TAU;

const DOME_WIDE: f64 = 0.62;

// --------- a plug of stiff lava pushed up in the crater ---------

pub fn dome(at: &At, cone: &Cone, across: f64) -> Option<(f64, Skin)> {
    let out = across / DOME_WIDE;
    if out >= 1.0 {
        return None;
    }
    let [zoom, rough] = if cone.live { [8.0, 3.0] } else { [6.0, 6.5] };
    let edge = plates(at.seed, cone.salt + 11, at.x / zoom, at.z / zoom) * zoom;
    let grown = mix_to(0.75, 1.25, random(at.seed, cone.salt + 12, 0, 0)) * if cone.live { 1.0 } else { 0.8 };
    let bulge = cone.deep * grown * (1.0 - out * out).powf(0.55);
    let lump = rough * smooth(at.seed, cone.salt + 13, at.x / 5.0, at.z / 5.0) * (1.0 - out).min(0.4) * 2.5;
    let seam = edge < 0.8;
    let up = (bulge + lump - if seam { 1.6 } else { 0.0 }).max(0.0);
    Some((up, Skin::Dome { seam }))
}

// --------- only the hard pipe is left standing, with thin walls running out of it ---------

pub fn neck(at: &At, cone: &Cone, across: f64) -> f64 {
    let spire = |zoom: f64, salt| smooth(at.seed, cone.salt + salt, at.x / zoom, at.z / zoom);
    let tower = cone.tall * (1.0 - step(0.50, 1.05, across)) * (0.50 + 0.36 * spire(13.0, 11) + 0.22 * spire(5.0, 12));
    let [dx, dz] = [at.x - cone.x, at.z - cone.z];
    let walls = (0..4).map(|one| {
        let luck = |salt| random(at.seed, cone.salt + 14, one, salt);
        let turn = (f64::from(one) + 0.7 * luck(0)) / 4.0 * TAU;
        let long = cone.reach * mix_to(0.45, 0.95, luck(1));
        let ahead = dx * turn.cos() + dz * turn.sin();
        let bend = smooth(at.seed, cone.salt + 15, ahead / 40.0, f64::from(one) * 7.0 + 0.5) - 0.5;
        let beside = (dz * turn.cos() - dx * turn.sin() - 0.3 * bend * ahead).abs();
        if ahead < 0.0 || ahead > long || beside > mix_to(1.2, 2.2, luck(2)) {
            return 0.0;
        }
        cone.tall * 0.24 * (1.0 - ahead / long) * (0.45 + 0.9 * spire(7.0, 13))
    });
    walls.fold(tower, f64::max)
}

// --------- smaller craters on the side of one volcano ---------

pub struct Vent {
    pub out: [f64; 2],
    pub wide: f64,
    pub top: f64,
    pub deep: f64,
    pub lava: bool,
}

impl Vent {
    pub fn level(&self) -> f64 {
        self.top - self.deep
    }
}

pub fn vents(seed: i64, cone: &Cone) -> Vec<Vent> {
    let luck = |one: i32, salt| random(seed, cone.salt + 11, one, salt);
    let start = cone.gap.as_ref().map_or(luck(9, 0) * TAU, |gap| gap.ahead[1].atan2(gap.ahead[0]));
    let in_line = luck(9, 1) < 0.5;
    (0..3)
        .map(|one| {
            let wide = cone.crater * mix_to(0.50, 0.85, luck(one, 0));
            let sway = 0.5 * (luck(one, 1) - 0.5);
            let (turn, far) = match (in_line, one) {
                (true, 0) => (0.25, 1.0),
                (true, 1) => (0.75, 1.0),
                (true, _) => (0.25, 2.1),
                (false, _) => (0.24 + 0.26 * f64::from(one), 1.0),
            };
            let turn = start + turn * TAU + sway * if in_line { 0.5 } else { 1.0 };
            let away = (cone.crater * 1.25 + 1.5 * cone.crater * 0.85) * far + cone.reach * 0.06 * luck(one, 2);
            let lift = mix_to(4.0, 12.0, luck(one, 3)) * if cone.live { 1.0 } else { 0.5 };
            let deep = if cone.live { wide * mix_to(0.45, 0.70, luck(one, 4)) } else { 2.5 };
            Vent {
                out: [turn.cos() * away, turn.sin() * away],
                wide,
                top: cone.base + cone.flank(away) + lift,
                deep,
                lava: cone.live && (one == 1 || one == 2 && luck(one, 5) < 0.5),
            }
        })
        .collect()
}

pub fn add_vents(at: &At, cone: &Cone, shape: &mut Shape) {
    for (number, vent) in cone.vents.iter().enumerate() {
        let [dx, dz] = [at.x - cone.x - vent.out[0], at.z - cone.z - vent.out[1]];
        let long = dx.hypot(dz).max(0.01);
        let ring = smooth(at.seed, cone.salt + 13, dx / long * 1.6 + 40.0, dz / long * 1.6 + 9.0 * number as f64) - 0.5;
        let out = long / vent.wide * (1.0 + 0.2 * ring);
        if out >= 1.0 {
            let side = vent.top - (out - 1.0) * vent.wide * 0.75;
            if side > shape.height {
                shape.height = side;
                shape.cut = 0.0;
            }
            continue;
        }
        let wall = if cone.live { step(0.58, 0.97, out) } else { step(0.2, 1.0, out) };
        shape.height = vent.level() + vent.deep * wall;
        shape.skin = Skin::Crater;
        if vent.lava && out < 0.50 {
            shape.lake = Some(vent.level());
        }
    }
}

// --------- the side that slid away lies in heaps at the foot ---------

pub fn add_debris(at: &At, spot: &mut VolcanoSpot, cone: &Cone) {
    let Some([ahead, beside]) = cone.through(at).filter(|_| cone.has_debris()) else {
        return;
    };
    let far = ahead / cone.reach;
    if !(0.55..1.9).contains(&far) || spot.lava.is_some() {
        return;
    }
    let half = cone.reach * (0.20 + 0.30 * (far - 0.55));
    let inside = (1.0 - step(0.65, 1.0, beside.abs() / half)) * step(0.55, 0.85, far) * (1.0 - step(1.3, 1.9, far));
    let heap = smooth(at.seed, cone.salt + 12, at.x / 15.0, at.z / 15.0);
    let block = smooth(at.seed, cone.salt + 13, at.x / 4.5, at.z / 4.5);
    let up = inside * (13.0 * step(0.42, 0.95, heap) + 3.5 * step(0.62, 0.92, block));
    if up > 0.6 {
        spot.height += up;
        spot.ground = if heap > 0.72 { VolcanoGround::Ash } else { VolcanoGround::Rock };
    }
}
