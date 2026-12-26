use super::cones::Cone;
use super::forms::Form;
use super::noise::{At, mix_to, random, smooth, step};
use std::f64::consts::TAU;

const MIDDLE: f64 = -97.0;
const TALL: f64 = 20.0;
const TALL_MELT: f64 = 13.0;
const FUNNEL: f64 = 16.0;
const ARM: f64 = 90.0;
const COVER: i32 = 3;
const STEEPEST: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Melt {
    Lava,
    Hot,
    Frozen,
    Open,
}

#[derive(Clone, Copy)]
struct Crack {
    top: f64,
    melt: bool,
    open: bool,
}

// --------- what lies under one spot of a volcano ---------

#[derive(Clone, Copy)]
pub struct Magma {
    away: f64,
    lake: f64,
    lake_half: f64,
    pipe: f64,
    wide: f64,
    live: bool,
    in_lake: bool,
    crack: Option<Crack>,
    branch: Option<Branch>,
}

pub fn magma(at: &At, cones: &[Cone], in_lake: bool) -> Option<Magma> {
    let near = |cone: &Cone| (at.x - cone.x).hypot(at.z - cone.z) / wide(cone);
    let deep = cones.iter().filter(|cone| cone.form != Form::Cinder);
    let cone = deep
        .filter(|cone| near(cone) < 1.3 || near(cone) * wide(cone) < longest(cone))
        .min_by(|a, b| near(a).total_cmp(&near(b)))?;
    Some(Magma {
        away: cone.across(at) * cone.crater,
        lake: cone.lake(),
        lake_half: cone.crater * if cone.pool > 0.0 { cone.pool } else { 0.50 },
        pipe: if cone.big { 10.5 } else { 7.5 },
        wide: wide(cone),
        live: cone.lava,
        in_lake,
        crack: if cone.lava { crack(at, cone) } else { None },
        branch: branch(at, cone),
    })
}

// --------- a side crater gets its own arm of the pipe ---------

#[derive(Clone, Copy)]
struct Branch {
    from: [f64; 2],
    out: [f64; 2],
    level: f64,
    half: f64,
}

fn branch(at: &At, cone: &Cone) -> Option<Branch> {
    let from = [at.x - cone.x, at.z - cone.z];
    let beside = |out: &[f64; 2]| {
        let part = (from[0] * out[0] + from[1] * out[1]) / (out[0] * out[0] + out[1] * out[1]);
        let part = part.clamp(0.0, 1.0);
        (from[0] - part * out[0]).hypot(from[1] - part * out[1])
    };
    let vents = cone.vents.iter().filter(|vent| vent.lava);
    let vent = vents.min_by(|a, b| beside(&a.out).total_cmp(&beside(&b.out)))?;
    (beside(&vent.out) < vent.wide)
        .then(|| Branch { from, out: vent.out, level: vent.level(), half: vent.wide * 0.50 })
}

impl Branch {
    fn at(&self, up: f64) -> Option<Melt> {
        let joined = (self.level - up) / ARM;
        if !(0.0..1.0).contains(&joined) {
            return None;
        }
        let away = (self.from[0] - self.out[0] * (1.0 - joined)).hypot(self.from[1] - self.out[1] * (1.0 - joined));
        let half = mix_to(4.0, self.half, step(self.level - 9.0, self.level - 1.0, up));
        match away {
            _ if away < half => Some(Melt::Lava),
            _ if away < half + 2.5 => Some(Melt::Hot),
            _ => None,
        }
    }
}

fn wide(cone: &Cone) -> f64 {
    if cone.big { 72.0 } else { 44.0 }
}

fn longest(cone: &Cone) -> f64 {
    (cone.reach * 0.62).min(230.0)
}

// --------- thin sheets of lava that leave the pipe sideways ---------

fn crack(at: &At, cone: &Cone) -> Option<Crack> {
    let count = if cone.big { 5 } else { 3 };
    let [dx, dz] = [at.x - cone.x, at.z - cone.z];
    (0..count).filter_map(|one| {
        let luck = |salt| random(at.seed, cone.salt + 9, one, salt);
        let turn = (f64::from(one) + 0.7 * luck(1)) / f64::from(count) * TAU;
        let ahead = dx * turn.cos() + dz * turn.sin();
        let long = longest(cone) * (0.55 + 0.45 * luck(2));
        if ahead < 0.0 || ahead > long {
            return None;
        }
        let bend = smooth(at.seed, cone.salt + 10, ahead / 38.0, f64::from(one) * 7.0 + 0.5) - 0.5;
        let beside = (dz * turn.cos() - dx * turn.sin() - bend * 0.7 * ahead.min(40.0)).abs();
        let half = (0.7 + 0.9 * luck(3)) * (1.0 - 0.6 * ahead / long);
        if beside > half + 1.6 {
            return None;
        }
        let melt = beside < half.max(0.6);
        let smooth_side = cone.vents.is_empty() && cone.form != Form::Breach;
        let breaks_out = one == 0 && cone.flow.is_none() && smooth_side && luck(4) < 0.85;
        let far = ahead / long;
        Some(Crack {
            top: cone.lake() - 12.0 - 0.30 * ahead,
            melt,
            open: melt && breaks_out && far > 0.55 && far < 0.95 && ahead > cone.crater * 1.35,
        })
    })
    .max_by_key(|crack| (crack.open, crack.melt))
}

// --------- block by block, heights above the sea ---------

impl Magma {
    pub fn at(&self, y: i32, floor: i32, drop: i32) -> Option<Melt> {
        let up = f64::from(y);
        if let Some(Crack { open: true, .. }) = self.crack.filter(|_| drop <= STEEPEST && !self.in_lake) {
            let level = floor - 1 - drop;
            if y > level {
                return Some(Melt::Open);
            }
            if up > MIDDLE {
                return Some(Melt::Lava);
            }
        }
        let roof = if self.in_lake { floor } else { floor - COVER - drop };
        if y > roof {
            return None;
        }
        let arm = self.branch.and_then(|branch| branch.at(up));
        if up > self.lake || arm == Some(Melt::Lava) {
            return arm;
        }
        let ball = |wide: f64, tall: f64| (self.away / wide).powi(2) + ((up - MIDDLE) / tall).powi(2) < 1.0;
        let half = self.pipe_half(up);
        let in_pipe = up > MIDDLE && self.away < half;
        if !self.live {
            return (in_pipe || ball(self.wide * 0.8, TALL_MELT)).then_some(Melt::Frozen);
        }
        let crack = self.crack.filter(|crack| up > MIDDLE && up < crack.top);
        if in_pipe || ball(self.wide * 0.70, TALL_MELT) || crack.is_some_and(|crack| crack.melt) {
            return Some(Melt::Lava);
        }
        let near_pipe = up > MIDDLE && self.away < half + 3.5;
        (near_pipe || ball(self.wide, TALL) || crack.is_some()).then_some(Melt::Hot).or(arm)
    }

    fn pipe_half(&self, up: f64) -> f64 {
        let funnel = step(self.lake - FUNNEL, self.lake - 1.0, up) * f64::from(u8::from(self.live));
        let foot = 1.0 - step(MIDDLE + 14.0, MIDDLE + 40.0, up);
        self.pipe + (self.lake_half - self.pipe) * funnel + 0.8 * self.pipe * foot
    }
}
