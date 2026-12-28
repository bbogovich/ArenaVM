//! Rain and snow (`$world.weather( "rain" , 400 )`), as the game's client module makes them
//! (cgamex86.dll `0x3004b89c`, `0x3004a720`, `0x3004b4a0`): a number of drops round the view, each
//! traced once from high above to what stops it and shown over the last of its way there, so it
//! doesn't rain under a roof.
use super::fx::{self, Draw, Shape};
use super::world::World;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    #[default]
    None,
    Rain,
    /// `rain_plain`: rain that doesn't splash.
    PlainRain,
    Snow,
}

/// What a level's scripts have asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Weather {
    pub kind: Kind,
    /// How many drops there are at once.
    pub intensity: f32,
    pub wind: Vec3,
    pub wind_speed: f32,
}

impl Weather {
    /// Any other name is no weather (gamex86.dll `0x103600fc`).
    pub fn set(&mut self, name: &str, intensity: f32) {
        self.kind = match name.to_ascii_lowercase().as_str() {
            "rain" => Kind::Rain,
            "rain_plain" => Kind::PlainRain,
            "snow" => Kind::Snow,
            _ => Kind::None,
        };
        self.intensity = intensity.clamp(0., MAX_DROPS);
    }
}

const MAX_DROPS: f32 = 1000.;
/// Drops gained and lost a second as the weather changes.
const GAIN: f32 = 100.;
const LOSS: f32 = 25.;
const RAIN_SPEED: f32 = 1250.;
/// How far up its path from the view a drop starts, how far it can fall from there, and how much
/// of its way it is seen for.
const RAIN_RISE: f32 = 2000.;
const SNOW_RISE: f32 = 1000.;
const FALL: f32 = 2500.;
const SEEN: f32 = 500.;
/// How far to each side drops fall, more by the speed the view moves at.
const SPREAD: f32 = 1000.;
const TRACES_A_FRAME: u32 = 20;
const SPLASH_RANGE: f32 = 500.;
/// The same drop splashes at most this often, in seconds.
const SPLASH_AGAIN: f32 = 2.;

#[derive(Clone, Debug, Default)]
struct Drop {
    start: Vec3,
    direction: Vec3,
    /// Where it lands, on a surface facing this way, if it lands at all.
    end: Vec3,
    normal: Vec3,
    lands: bool,
    velocity: Vec3,
    born: f32,
    dies: f32,
    /// How often it has fallen in this same place.
    again: u32,
    splashed: f32,
    scale: f32,
    roll: f32,
}

/// How a drop looks, from `global/emitters.scr` and the model it names.
#[derive(Clone, Debug, Default)]
struct Look {
    shader: String,
    scale: (f32, f32),
    /// A streak's tail, head and half width along its fall; none for a flake that faces the view.
    streak: Option<(f32, f32, f32)>,
}

#[derive(Default)]
pub struct Sky {
    look: Option<(Kind, Look)>,
    drops: Vec<Drop>,
    count: f32,
    last: f32,
    eye: Vec3,
    /// Splashes it may still make, small and large.
    splashes: (f32, f32),
}

fn look(world: &mut World, assets: &mut Assets, kind: Kind) -> Look {
    let wanted = if kind == Kind::Snow { "snow" } else { "rain" };
    let text = assets.read("global/emitters.scr").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let mut lines = text.lines().map(|l| l.split("//").next().unwrap_or("").split_whitespace().map(str::to_owned).collect::<Vec<_>>());
    let found = lines.any(|w| w.len() == 2 && w[0].eq_ignore_ascii_case("emitter") && w[1].eq_ignore_ascii_case(wanted));
    if !found {
        return Look::default();
    }
    let block: Vec<Vec<String>> = lines.take_while(|w| w.first().is_none_or(|w| w != "}")).filter(|w| w.first().is_some_and(|w| w != "{")).collect();
    let value = |key: &str| block.iter().find(|w| w[0].eq_ignore_ascii_case(key)).and_then(|w| w.get(1)).cloned();
    let number = |key: &str| value(key).and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.);
    let model = value("model").unwrap_or_default();
    // A streak is its model's own triangle, seen from the side.
    let streak = crate::arena::models::vertex_bounds(assets, &fx::model_path(&model)).map(|(lo, hi)| (lo.x, hi.x, (hi.y - lo.y) * 0.5));
    Look { shader: fx::model_shader(world, assets, &model), scale: (number("scalemin"), number("scalemax")), streak }
}

fn either(range: f32) -> f32 {
    gen_range(-range, range)
}

impl Drop {
    /// Let it fall again. False if there's no trace left for it this frame.
    fn fall(&mut self, solid: &Solid, from: Vec3, velocity: Vec3, spread: f32, now: f32, traces: &mut u32) -> bool {
        let direction = velocity.normalize_or_zero();
        // It may fall where it last did, less likely each time, unless the view has gone far.
        let near = (from - self.start).truncate().length() < SPREAD && direction.distance(self.direction) < 1e-4;
        if self.dies > 0. && near && gen_range(0f32, 1.) < 1. - 0.05 * self.again as f32 {
            self.again += 1;
        } else {
            if *traces == 0 {
                return false;
            }
            *traces -= 1;
            self.start = from + vec3(either(spread), either(spread), 0.);
            self.direction = direction;
            let far = self.start + direction * FALL;
            let hit = solid.shot_sweep(self.start, far, Vec3::ZERO);
            self.lands = hit.fraction < 1.;
            (self.end, self.normal) = (self.start.lerp(far, hit.fraction), hit.normal);
            self.again = 0;
            self.splashed = f32::NEG_INFINITY;
            self.velocity = velocity * (1. + either(0.1));
        }
        self.born = now;
        self.dies = now + SEEN / self.velocity.length().max(1.);
        true
    }
}

/// Run the weather round the view for this frame.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, eye: Vec3) {
    let now = world.time;
    let weather = world.weather;
    let mut sky = std::mem::take(&mut world.sky);
    let dt = (now - sky.last).clamp(0., 0.25);
    let moved = if dt > 0. { eye.distance(sky.eye) / dt } else { 0. };
    (sky.last, sky.eye) = (now, eye);
    let wanted = if weather.kind == Kind::None { 0. } else { weather.intensity };
    // The last weather's drops thin out before they are gone (its kind goes with the setting).
    sky.count = if wanted > sky.count { (sky.count + GAIN * dt).min(wanted) } else { (sky.count - LOSS * dt).max(wanted) };
    if weather.kind == Kind::None {
        sky.count = 0.;
    }
    sky.drops.resize(sky.count as usize, Drop::default());
    let (Some(solid), false, true) = (solid, sky.drops.is_empty(), dt > 0.) else {
        world.sky = sky;
        return;
    };
    if sky.look.as_ref().is_none_or(|(k, _)| *k != weather.kind) {
        sky.look = Some((weather.kind, look(world, assets, weather.kind)));
        sky.drops.fill(Drop::default());
    }
    let shape = sky.look.as_ref().map(|(_, l)| l.clone()).unwrap_or_default();
    let mut wind = weather.wind.normalize_or_zero();
    let snow = weather.kind == Kind::Snow;
    let fall = if snow {
        wind = (wind + vec3(either(0.2), either(0.2), 0.)).normalize_or_zero();
        200. + either(50.)
    } else {
        RAIN_SPEED
    };
    let velocity = vec3(wind.x * weather.wind_speed, wind.y * weather.wind_speed, -fall);
    let from = eye - velocity.normalize() * if snow { SNOW_RISE } else { RAIN_RISE };
    sky.splashes = ((sky.splashes.0 + 100. * dt).min(25.), (sky.splashes.1 + 10. * dt).min(25.));
    let mut traces = TRACES_A_FRAME;
    let mut splashes = Vec::new();
    for drop in &mut sky.drops {
        if drop.dies > now {
            continue;
        }
        // It has landed: a splash, if it's near enough to see.
        if weather.kind == Kind::Rain && drop.lands && drop.dies > 0. && now - drop.splashed > SPLASH_AGAIN && (eye - drop.end).truncate().length() <= SPLASH_RANGE && sky.splashes.0 >= 1. {
            drop.splashed = now;
            sky.splashes.0 -= 1.;
            splashes.extend(world.rules.rain_splashes.map(|[small, _]| (small, drop.end, drop.normal)));
            if sky.splashes.1 >= 1. {
                sky.splashes.1 -= 1.;
                splashes.extend(world.rules.rain_splashes.map(|[_, large]| (large, drop.end, drop.normal)));
            }
        }
        if drop.fall(solid, from, velocity, SPREAD + moved, now, &mut traces) {
            drop.scale = if shape.scale.1 > shape.scale.0 { gen_range(shape.scale.0, shape.scale.1) } else { shape.scale.0 };
            drop.roll = gen_range(0., 360.);
        }
    }
    world.sky = sky;
    for (path, at, normal) in splashes {
        fx::burst(world, assets, path, at, normal);
    }
}

/// The drops to draw.
pub fn draws(world: &World, out: &mut Vec<Draw>) {
    let now = world.time;
    let Some((_, look)) = &world.sky.look else { return };
    for drop in world.sky.drops.iter().filter(|d| d.dies > now) {
        let along = drop.velocity.normalize_or_zero();
        let at = drop.end - along * SEEN + drop.velocity * (now - drop.born);
        let shape = match look.streak {
            Some((tail, head, half)) => {
                let side = Quat::from_axis_angle(along, drop.roll.to_radians()) * along.any_orthonormal_vector() * half * drop.scale;
                let (tail, head) = (at + along * tail * drop.scale, at + along * head * drop.scale);
                // A triangle in the game, with its point at the tail.
                Shape::Quad { corners: [tail - side * 0.05, tail + side * 0.05, head + side, head - side] }
            }
            None => Shape::Sprite { center: at, scale: drop.scale, absolute: false, roll: 0., facing: None },
        };
        out.push(Draw { shader: look.shader.clone(), shape, color: [255; 4] });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drop_falls_to_what_is_below_it_and_then_there_again() {
        let floor = Solid::fixture(&[(vec3(-9000., -9000., -20.), vec3(9000., 9000., 0.))]);
        let (mut drop, mut traces) = (Drop::default(), 1);
        let down = vec3(0., 0., -1250.);
        assert!(drop.fall(&floor, vec3(0., 0., 2000.), down, 100., 1., &mut traces));
        assert!(drop.lands && drop.end.z.abs() < 1. && drop.normal.z > 0.9, "{drop:?}");
        assert!((drop.dies - 1.4).abs() < 0.05);
        let end = drop.end;
        assert!(drop.fall(&floor, vec3(50., 0., 2000.), down, 100., 2., &mut traces), "no new trace needed");
        assert_eq!(drop.end, end);
        assert!(!drop.fall(&floor, vec3(5000., 0., 2000.), down, 100., 3., &mut traces), "too far away, and no trace left");
    }

    #[test]
    fn weather_is_known_by_name() {
        let mut w = Weather::default();
        w.set("Snow", 4000.);
        assert_eq!((w.kind, w.intensity), (Kind::Snow, 1000.));
        w.set("sunny", 5.);
        assert_eq!(w.kind, Kind::None);
    }
}
