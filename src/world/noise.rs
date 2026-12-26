// --------- random numbers from a position ---------

pub fn random(seed: i64, salt: u64, x: i32, z: i32) -> f64 {
    let mut bits = (seed as u64).wrapping_add(salt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    bits = mix(bits ^ (x as u32 as u64));
    bits = mix(bits ^ ((z as u32 as u64) << 32));
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

fn mix(mut bits: u64) -> u64 {
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}

// --------- smooth noise, 0 to 1 ---------

pub fn smooth(seed: i64, salt: u64, x: f64, z: f64) -> f64 {
    let [west, north] = [x.floor(), z.floor()];
    let [right, down] = [ease(x - west), ease(z - north)];
    let at = |dx: i32, dz: i32| random(seed, salt, west as i32 + dx, north as i32 + dz);
    let top = blend(at(0, 0), at(1, 0), right);
    let bottom = blend(at(0, 1), at(1, 1), right);
    blend(top, bottom, down)
}

pub fn layered(seed: i64, salt: u64, x: f64, z: f64, layers: u32) -> f64 {
    let mut total = 0.0;
    let mut most = 0.0;
    for layer in 0..layers {
        let zoom = f64::from(1u32 << layer);
        let part = 1.0 / zoom;
        total += part * smooth(seed, salt + u64::from(layer) * 101, x * zoom, z * zoom);
        most += part;
    }
    total / most
}

fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn blend(from: f64, to: f64, t: f64) -> f64 {
    from + (to - from) * t
}

// --------- plates: 0 on the line between two, larger towards the middle of one ---------

pub fn plates(seed: i64, salt: u64, x: f64, z: f64) -> f64 {
    let [west, north] = [x.floor() as i32, z.floor() as i32];
    let mut near = [f64::MAX; 2];
    for [dx, dz] in (0..9).map(|at| [at % 3 - 1, at / 3 - 1]) {
        let [column, row] = [west + dx, north + dz];
        let middle = |cell: i32, salt| f64::from(cell) + 0.1 + 0.8 * random(seed, salt, column, row);
        let away = (middle(column, salt) - x).hypot(middle(row, salt + 1) - z);
        if away < near[0] {
            near = [away, near[0]];
        } else if away < near[1] {
            near[1] = away;
        }
    }
    near[1] - near[0]
}

// --------- helpers ---------

pub fn step(from: f64, to: f64, at: f64) -> f64 {
    ease(((at - from) / (to - from)).clamp(0.0, 1.0))
}

pub fn mix_to(from: f64, to: f64, part: f64) -> f64 {
    blend(from, to, part)
}

pub fn even(raw: f64) -> f64 {
    1.0 / (1.0 + (-(raw - 0.5) / 0.105).exp())
}

#[derive(Clone, Copy)]
pub struct At {
    pub seed: i64,
    pub x: f64,
    pub z: f64,
}

impl At {
    pub fn noise(&self, salt: u64, size: f64, layers: u32) -> f64 {
        layered(self.seed, salt, self.x / size, self.z / size, layers)
    }

    pub fn wide(&self, salt: u64, size: f64, layers: u32) -> f64 {
        (0.5 + (self.noise(salt, size, layers) - 0.5) * 1.7).clamp(0.0, 1.0)
    }

    pub fn crest(&self, salt: u64, size: f64, layers: u32) -> f64 {
        1.0 - (2.0 * self.wide(salt, size, layers) - 1.0).abs()
    }

    pub fn patch(&self, salt: u64, size: f64, from: f64, to: f64) -> f64 {
        step(from, to, self.wide(salt, size, 2))
    }

    pub fn near_start(&self, reach: f64) -> f64 {
        (-(self.x * self.x + self.z * self.z) / (reach * reach)).exp()
    }

    pub fn moved(&self, x: f64, z: f64) -> At {
        At { seed: self.seed, x: self.x + x, z: self.z + z }
    }
}
