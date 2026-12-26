use super::noise::{At, mix_to, step};

const MAIN: Kind = Kind { salt: 61, bend: 6500.0, valley: 1.0 };
const BRANCH: Kind = Kind { salt: 62, bend: 2600.0, valley: 2.2 };

struct Kind {
    salt: u64,
    bend: f64,
    valley: f64,
}

struct River {
    away: f64,
    side: f64,
    full: f64,
    width: f64,
    deep: f64,
    valley: f64,
}

pub struct Rivers {
    rivers: [River; 2],
    valley_left: f64,
    cliff: Cliff,
}

struct Cliff {
    hard: f64,
    foot: f64,
    tall: f64,
}

// --------- more rain, more rivers ---------

pub fn rivers(at: &At, rain: f64, range: f64, volcano: f64) -> Rivers {
    let wet = step(0.18, 0.72, rain);
    let dry = 1.0 - step(0.05, 0.35, wet);
    let great = at.noise(63, 9000.0, 2);
    let by_rain = 0.25 + 0.95 * wet;
    let long_ones = 1.05 * step(0.52, 0.56, great);
    let missing = 0.6 * dry * (1.0 - step(0.50, 0.55, great));
    let lake = 0.10 * (at.noise(71, 2600.0, 2) - 0.70 + 0.06 * wet).max(0.0);
    let main = 0.0068 * (by_rain.max(long_ones) - missing) + lake;
    let branch = 0.0085 * step(0.45, 0.90, wet);
    let depth = 3.0 + 3.0 * at.wide(303, 200.0, 2);
    let lake_depth = 6.0 * (lake / 0.012).min(1.0);
    let water_left = (1.0 - step(0.50, 0.68, range)) * (1.0 - step(0.0, 0.06, volcano));
    Rivers {
        rivers: [
            river(at, MAIN, [main, water_left], depth + lake_depth),
            river(at, BRANCH, [branch, water_left], depth * 0.7),
        ],
        valley_left: (1.0 - step(0.64, 0.98, range)) * (1.0 - step(0.03, 0.14, volcano)),
        cliff: cliff(at, range),
    }
}

// --------- towards mountains some stretches are hard rock: a low cliff in the slope ---------

fn cliff(at: &At, range: f64) -> Cliff {
    let hard = step(0.52, 0.58, at.noise(66, 520.0, 2)) * step(0.46, 0.56, range) * (1.0 - 0.9 * step(0.78, 0.92, range));
    let foot = 3.0 + 34.0 * step(0.3, 0.7, at.noise(67, 1100.0, 2));
    let tall = 16.0 + 18.0 * step(0.3, 0.7, at.noise(68, 700.0, 2));
    Cliff { hard, foot, tall }
}

impl Cliff {
    fn stand(&self, height: f64) -> f64 {
        let up = (height - self.foot) / self.tall;
        if self.hard <= 0.0 || up <= 0.0 || up >= 1.0 {
            return height;
        }
        let wall = 0.76 * step(0.45, 0.55, up);
        mix_to(height, self.foot + self.tall * (0.24 * up + wall), self.hard)
    }
}

// --------- towards mountains the water narrows to nothing, its valley climbs on ---------

fn river(at: &At, kind: Kind, [full, left]: [f64; 2], deep: f64) -> River {
    let side = at.noise(kind.salt, kind.bend, 2) - 0.5;
    River { away: side.abs(), side, full, width: full * left, deep, valley: kind.valley }
}

impl Rivers {
    // --------- which river runs here, and how far its edge is, minus inside ---------

    pub fn closest(&self) -> Option<usize> {
        let real = |at: &usize| self.rivers[*at].width > 0.0014;
        let near = |at: &usize| self.edge(*at) < 0.006;
        (0..2).filter(real).filter(near).min_by(|a, b| self.edge(*a).total_cmp(&self.edge(*b)))
    }

    pub fn edge(&self, river: usize) -> f64 {
        self.rivers[river].away - self.rivers[river].width
    }

    pub fn side(&self, river: usize) -> f64 {
        self.rivers[river].side
    }

    pub fn width(&self, river: usize) -> f64 {
        self.rivers[river].width
    }

    pub fn inside(&self) -> bool {
        self.rivers.iter().any(River::inside)
    }

    // --------- 1 beside a river, 0 far from it ---------

    pub fn nearness(&self, height: f64) -> f64 {
        self.rivers.iter().map(|river| river.open(height, self.valley_left)).fold(0.0, f64::max)
    }

    // --------- cut into the land ---------

    pub fn carve(&self, height: f64) -> f64 {
        let land = self.rivers.iter().fold(height, |height, river| river.carve(height, self.valley_left));
        self.cliff.stand(land)
    }
}

impl River {
    fn inside(&self) -> bool {
        self.width > 0.0014 && self.away < self.width
    }

    fn open(&self, height: f64, left: f64) -> f64 {
        let strength = left * step(0.0, 0.0014, self.full);
        let width = self.width.max(1e-6);
        let valley = (0.012 + 0.0006 * height.max(0.0)) * self.valley;
        strength * (1.0 - step(width, width + valley, self.away))
    }

    fn carve(&self, height: f64, left: f64) -> f64 {
        let width = self.width.max(1e-6);
        if self.inside() {
            let side = self.away / width;
            return height.min(0.4 - self.deep * (1.0 - side * side));
        }
        mix_to(height, height.min(1.0), self.open(height, left))
    }
}
