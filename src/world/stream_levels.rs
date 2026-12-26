use super::noise::random;
use super::streams::GAP;

const FALL_FROM: f64 = 4.0;
const SMALL_STEP: f64 = 2.0;
const POOL: usize = 7;

#[derive(Clone, Copy)]
pub struct Fall {
    pub x: f64,
    pub z: f64,
    pub to: [f64; 2],
    pub top: f64,
    pub foot: f64,
    pub at: usize,
}

pub struct Run {
    pub levels: Vec<f64>,
    pub wider: Vec<f64>,
    pub deeper: Vec<f64>,
    pub spray: Vec<f64>,
    pub falls: Vec<Fall>,
}

// --------- water only goes down: small steps on gentle ground, a fall where it is steep ---------

pub fn levels(seed: i64, line: &[[f64; 2]], water: &[f64], spring: f64) -> Run {
    let count = line.len();
    let last = count - 1;
    let low = |at: usize| water[at.min(last)].floor();
    let mut run = Run {
        levels: vec![0.0; count],
        wider: vec![0.0; count],
        deeper: vec![0.0; count],
        spray: vec![0.0; count],
        falls: Vec::new(),
    };
    let quiet = (((spring + 5.0) / GAP) as usize).min(last);
    let mut level = low(quiet);
    let mut hold = quiet;
    for at in 0..count {
        if at >= hold && at > 0 {
            let luck = random(seed, 5521, line[at][0] as i32, line[at][1] as i32);
            let pool = POOL + (luck * 5.0) as usize;
            let steep = level - low(at + pool) >= FALL_FROM && level - low(at + 2) >= 2.0;
            if steep {
                let foot = low(at + pool);
                run.fall(line, at, level, foot, pool);
                hold = at + pool;
                level = foot;
            } else {
                let long = 2 + (random(seed, 5522, line[at][0] as i32, line[at][1] as i32) * 5.0) as usize;
                let long = if level - low(at + long) > SMALL_STEP { 3 } else { long };
                if low(at + long) < level {
                    level = low(at + long);
                    hold = at + long;
                }
            }
        }
        run.levels[at] = level;
    }
    run
}

impl Run {
    fn fall(&mut self, line: &[[f64; 2]], at: usize, top: f64, foot: f64, pool: usize) {
        let tall = top - foot;
        let next = line[(at + 3).min(line.len() - 1)];
        self.falls.push(Fall { x: line[at][0], z: line[at][1], to: next, top, foot, at });
        for away in 0..pool.min(line.len() - at) {
            let left = 1.0 - away as f64 / pool as f64;
            let round = (left * 1.6).min(1.0);
            self.wider[at + away] = (1.2 + tall * 0.16).min(6.0) * round;
            self.deeper[at + away] = (0.6 + tall * 0.12).min(4.5) * round;
            self.spray[at + away] = left * (tall / 9.0).min(1.0);
        }
        let above = at.saturating_sub(3);
        self.spray[above..at].fill((tall / 14.0).min(0.7));
    }
}
