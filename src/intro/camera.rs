use mod_api::{CameraPoseEvent, ClientHost, ClipBlock, ClipFluid, LevelRef};

pub const FOV: f32 = 70.0;
const WALL_GAP: f64 = 0.2;
const HEAD: Point = [0.0, 1.5, 0.0];

type Point = [f64; 3];

#[derive(Clone, Copy)]
enum Target {
    Chip,
    Body(Point),
}

struct Shot {
    until: f32,
    from: Point,
    to: Point,
    target: Target,
}

// --------- shots ---------

const SHOTS: [Shot; 5] = [
    Shot {
        until: 1.5,
        from: [-1.7, 2.0, 2.7],
        to: [-1.3, 1.9, 2.3],
        target: Target::Body([0.0, 1.6, 0.2]),
    },
    Shot {
        until: 3.2,
        from: [0.45, 0.2, 0.65],
        to: [0.35, 0.25, 0.5],
        target: Target::Chip,
    },
    Shot {
        until: 5.4,
        from: [0.5, 1.8, 0.75],
        to: [0.38, 1.65, 0.65],
        target: Target::Body([0.18, 1.37, 0.45]),
    },
    Shot {
        until: 7.0,
        from: [0.8, 2.05, -0.45],
        to: [0.65, 1.95, -0.25],
        target: Target::Body([0.18, 1.4, 0.42]),
    },
    Shot {
        until: f32::INFINITY,
        from: [0.2, 1.5, 2.2],
        to: [0.5, 1.6, 3.0],
        target: Target::Body([2.0, 1.3, 0.0]),
    },
];

// --------- camera ---------

pub fn film(
    host: &dyn ClientHost,
    event: &mut CameraPoseEvent<'_>,
    time: f32,
    end: f32,
    chip_distance: f32,
    body_yaw: Option<f32>,
) {
    let Some(entity) = host.local_player().map(|player| player.entity()) else {
        return;
    };
    let look_yaw = entity.rotation(host).map(|rotation| rotation[0]);
    let (Some(feet), Some(yaw)) = (entity.position(host), body_yaw.or(look_yaw)) else {
        return;
    };
    let index = SHOTS.iter().position(|shot| time < shot.until).unwrap_or(SHOTS.len() - 1);
    let shot = &SHOTS[index];
    let start = if index == 0 { 0.0 } else { SHOTS[index - 1].until };
    let progress = f64::from((time - start) / (shot.until.min(end) - start)).clamp(0.0, 1.0);
    let place = mix(shot.from, shot.to, progress);
    let (eye, target) = match shot.target {
        Target::Body(target) => (place, target),
        Target::Chip => {
            let chip = chip_point(f64::from(chip_distance));
            (add(chip, place), chip)
        }
    };
    let eye = to_world(feet, yaw, eye);
    let target = to_world(feet, yaw, target);
    let eye = match entity.level(host) {
        Some(level) => clear_of_blocks(host, level, to_world(feet, yaw, HEAD), eye),
        None => eye,
    };
    *event.position = eye;
    [event.yaw, event.pitch] = look_at(eye, target);
}

// --------- walls ---------

fn clear_of_blocks(host: &dyn ClientHost, level: LevelRef, head: Point, eye: Point) -> Point {
    let mut eye = first_block(host, level, head, eye).map_or(eye, |hit| step_back(hit, head));
    for axis in 0..3 {
        for gap in [-WALL_GAP, WALL_GAP] {
            let mut probe = eye;
            probe[axis] += gap;
            if let Some(hit) = first_block(host, level, eye, probe) {
                eye[axis] = hit[axis] - gap;
            }
        }
    }
    eye
}

fn first_block(host: &dyn ClientHost, level: LevelRef, from: Point, to: Point) -> Option<Point> {
    level
        .clip(host, from, to, ClipBlock::Visual, ClipFluid::None)
        .filter(|hit| !hit.miss)
        .map(|hit| hit.location)
}

// --------- geometry ---------

fn chip_point(distance: f64) -> Point {
    [
        0.185 - 0.023 * distance,
        1.374 + 0.935 * distance,
        0.467 + 0.062 * distance,
    ]
}

fn to_world(feet: Point, yaw: f32, [left, up, forward]: Point) -> Point {
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    [
        feet[0] + left * cos - forward * sin,
        feet[1] + up,
        feet[2] + left * sin + forward * cos,
    ]
}

fn step_back(hit: Point, target: Point) -> Point {
    let toward = [0, 1, 2].map(|axis| target[axis] - hit[axis]);
    let length = toward.iter().map(|value| value * value).sum::<f64>().sqrt();
    let share = (WALL_GAP / length.max(WALL_GAP)).min(0.9);
    [0, 1, 2].map(|axis| hit[axis] + toward[axis] * share)
}

fn look_at(eye: Point, target: Point) -> [f32; 2] {
    let [x, y, z] = [0, 1, 2].map(|axis| target[axis] - eye[axis]);
    let yaw = (-x).atan2(z).to_degrees();
    let pitch = (-y).atan2(x.hypot(z)).to_degrees();
    [yaw as f32, pitch as f32]
}

fn mix(from: Point, to: Point, progress: f64) -> Point {
    [0, 1, 2].map(|axis| from[axis] + (to[axis] - from[axis]) * progress)
}

fn add(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|axis| a[axis] + b[axis])
}
