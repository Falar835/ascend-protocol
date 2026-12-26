use super::noise::{At, mix_to, step};
use super::rivers::Rivers;

const LOOK: f64 = 14.0;
const WIDEST: f64 = 18.0;
const RING: [(f64, f64); 4] = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];

#[derive(Clone, Copy)]
pub struct Bank {
    pub away: f64,
    pub beach: f64,
    pub gorge: f64,
    pub spray: f64,
    pub stone: bool,
    pub moss: f64,
}

// --------- inside a bend the river leaves a beach, outside it cuts a bank ---------

pub fn river_bank(
    here: &At,
    rivers: &Rivers,
    height: f64,
    look: impl Fn(f64, f64) -> Rivers,
) -> Option<(f64, Bank)> {
    let river = rivers.closest()?;
    let around = RING.map(|(x, z)| look(x * LOOK, z * LOOK));
    let edges = around.each_ref().map(|other| other.edge(river));
    let sides = around.each_ref().map(|other| other.side(river));
    let steep = (edges[0] - edges[1]).hypot(edges[2] - edges[3]) / (2.0 * LOOK);
    let away = rivers.edge(river) / steep.max(1e-6);
    if !(-6.0..WIDEST).contains(&away) {
        return None;
    }
    let side = rivers.side(river);
    let bend = (sides.iter().sum::<f64>() / 4.0 - side) * -side.signum() / (steep.max(1e-6) * LOOK);
    let patchy = here.wide(5531, 60.0, 2) - 0.5;
    let beach = step(-0.03, 0.05, bend + 0.05 * patchy);
    let bank = Bank { away, beach, gorge: 0.0, spray: 0.0, stone: false, moss: 0.0 };
    if away <= 0.0 {
        let shallow = -0.6 - 0.22 * -away;
        let part = beach * step(-6.0, -1.0, away);
        return Some((mix_to(height, height.max(shallow), part), bank));
    }
    let wide = mix_to(2.0, 11.0, beach);
    let slope = 0.55 + away * mix_to(1.1, 0.16, beach);
    let low = mix_to(height, height.min(slope), 1.0 - step(wide, wide + 5.0, away));
    let cut = (1.0 - beach) * step(0.0, 1.5, away) * (1.0 - step(6.0, WIDEST, away));
    let raised = low + cut * (0.8 + 1.4 * here.wide(5532, 34.0, 2));
    Some((raised, bank))
}
