use super::current::{Current, current};
use super::noise::random;
use mod_api::*;
use std::sync::{Arc, Mutex, OnceLock};

const FOAM: &str = "ascend_protocol:foam";
const REACH: f64 = 30.0;
const TRIES: i32 = 24;
const FASTEST: f64 = 0.30;
const SURFACE: f64 = 0.93;
const DROP: f64 = 0.7;

static KEY: OnceLock<ParticleKey> = OnceLock::new();

#[derive(Default)]
pub struct Foam {
    last: Mutex<i64>,
}

struct Drift;

pub fn register(registrar: &mut dyn Registrar) {
    let _ = KEY.set(registrar.particle_key(FOAM));
}

pub fn register_drift(event: &mut RegisterParticleProvidersEvent<'_>) {
    event.providers.register(FOAM.into(), Arc::new(Drift));
}

// --------- new flecks on fast water near the player ---------

impl Foam {
    pub fn tick(&self, host: &mut dyn ClientHost) {
        let Some(level) = host.client_session().client_level() else {
            return;
        };
        let eye = host.local_player().and_then(|player| player.entity().block_position(host));
        let (Some(time), Some([x, _, z]), Some(key)) = (level.game_time(host), eye, KEY.get()) else {
            return;
        };
        if std::mem::replace(&mut *self.last.lock().unwrap(), time) == time {
            return;
        }
        let options = ParticleOptions::simple(*key);
        for one in 0..TRIES {
            let luck = |salt| random(time, salt, one, 0);
            let place = |middle: i32, salt| f64::from(middle) + (luck(salt) * 2.0 - 1.0) * REACH;
            let [x, z] = [place(x, 5701), place(z, 5702)];
            let [block_x, block_z] = [x.floor() as i32, z.floor() as i32];
            let Some(Current { ahead, speed, top }) = current(block_x, block_z) else {
                continue;
            };
            if luck(5703) > speed * 1.3 {
                continue;
            }
            let wet = |y| level.fluid_state(host, [block_x, y, block_z]).is_some_and(|fluid| !fluid.is_empty());
            if wet(top) && !wet(top + 1) {
                let pace = speed * FASTEST;
                host.add_particle(
                    &options,
                    [x, f64::from(top) + SURFACE, z],
                    [ahead[0] * pace, 0.0, ahead[1] * pace],
                );
            }
        }
    }
}

// --------- a fleck follows the bends and goes over the falls ---------

impl ParticleProvider for Drift {
    fn tick(&self, particle: &mut ModParticle) {
        if particle.age <= 1 {
            let [x, _, z] = particle.position.map(|at| (at * 64.0) as i32);
            particle.lifetime = 50 + (random(1, 5711, x, z) * 40.0) as i32;
            particle.state[0] = 0.035 + 0.055 * random(1, 5712, x, z);
            particle.frame = (random(1, 5713, x, z) * 3.0) as u32;
        }
        let [x, y, z] = particle.position;
        match current(x.floor() as i32, z.floor() as i32) {
            Some(Current { ahead, speed, top }) => {
                let pace = speed * FASTEST;
                for (axis, ahead) in [(0, ahead[0]), (2, ahead[1])] {
                    particle.velocity[axis] += (ahead * pace - particle.velocity[axis]) * 0.25;
                }
                particle.position[1] = (f64::from(top) + SURFACE).max(y - DROP);
            }
            None => {
                particle.lifetime = particle.lifetime.min(particle.age + 10);
                particle.velocity = particle.velocity.map(|speed| speed * 0.92);
            }
        }
        particle.position[0] += particle.velocity[0];
        particle.position[2] += particle.velocity[2];
        let left = f64::from(particle.lifetime - particle.age) / 12.0;
        let seen = (f64::from(particle.age) / 6.0).min(left).clamp(0.0, 1.0);
        particle.size = particle.state[0] as f32;
        particle.rgba = [1.0, 1.0, 1.0, 0.8 * seen as f32];
    }
}
