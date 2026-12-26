use crate::trees::tree::Pos;
use mod_api::Transformation;

// --------- direction ---------

pub fn direction_from(yaw: f32) -> [f64; 2] {
    match (yaw / 90.0).round().rem_euclid(4.0) as i32 {
        0 => [0.0, 1.0],
        1 => [-1.0, 0.0],
        2 => [0.0, -1.0],
        _ => [1.0, 0.0],
    }
}

// --------- turning around the base ---------

pub struct Hinge {
    pub at: [f64; 3],
    pub toward: [f64; 2],
}

impl Hinge {
    pub fn new(cut: Pos, toward: [f64; 2]) -> Self {
        let at = [
            cut[0] as f64 + 0.5 + toward[0] * 0.5,
            cut[1] as f64,
            cut[2] as f64 + 0.5 + toward[1] * 0.5,
        ];
        Self { at, toward }
    }

    pub fn centre(&self, pos: Pos, angle: f64) -> [f64; 3] {
        let turned = self.turn(self.offset(pos, 0.5), angle);
        [0, 1, 2].map(|i| self.at[i] + turned[i])
    }

    pub fn transformation(&self, pos: Pos, angle: f64) -> Transformation {
        let (sin, cos) = (angle / 2.0).sin_cos();
        let mut shape = Transformation::IDENTITY;
        shape.translation = self.turn(self.offset(pos, 0.0), angle).map(|v| v as f32);
        shape.left_rotation =
            [self.toward[1] * sin, 0.0, -self.toward[0] * sin, cos].map(|v| v as f32);
        shape
    }

    fn offset(&self, pos: Pos, inside: f64) -> [f64; 3] {
        [0, 1, 2].map(|i| pos[i] as f64 + inside - self.at[i])
    }

    fn turn(&self, [x, y, z]: [f64; 3], angle: f64) -> [f64; 3] {
        let [dx, dz] = self.toward;
        let (sin, cos) = angle.sin_cos();
        let ahead = x * dx + z * dz;
        let side = [x - ahead * dx, z - ahead * dz];
        let turned = ahead * cos + y * sin;
        [side[0] + turned * dx, y * cos - ahead * sin, side[1] + turned * dz]
    }
}
