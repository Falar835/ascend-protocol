use super::cones::Cone;
use super::noise::{At, mix_to, step};
use super::volcanoes::{VolcanoGround, VolcanoSpot};

const BANK: f64 = 3.5;

// --------- lava from the lake, out through the gap and down the side ---------

pub fn add_flow(at: &At, spot: &mut VolcanoSpot, cone: &Cone, cones: &[Cone]) {
    let (Some(long), Some([ahead, beside])) = (cone.flow, cone.through(at)) else {
        return;
    };
    if ahead < cone.crater * 0.35 || ahead > long || spot.lava.is_some() {
        return;
    }
    let ours = spot.cone.is_none_or(|number| std::ptr::eq(&cones[number], cone));
    if !ours {
        return;
    }
    let part = ahead / long;
    let ragged = 0.70 + 0.60 * at.wide(731, 11.0, 2);
    let end = (1.0 - ((part - 0.90) / 0.10).max(0.0).powi(2)).max(0.0).sqrt();
    let half = mix_to(4.0, 9.5, part) * ragged * end;
    let away = beside.abs();
    if away < half {
        if part > 0.93 {
            spot.height += 1.6;
            spot.ground = VolcanoGround::OldLava { seam: at.wide(732, 5.0, 2) > 0.66 };
            return;
        }
        spot.lava = Some(spot.height);
        spot.height -= 2.0;
        spot.ground = VolcanoGround::Lava { open: 1.0 - part };
    } else if away < half + BANK {
        spot.height += 1.8 * (1.0 - step(0.5, 1.0, (away - half) / BANK));
        spot.ground = VolcanoGround::Rock;
    }
}
