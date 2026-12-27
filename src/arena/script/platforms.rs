//! Platforms that answer to the weight of the player: `func_fulcrum` tips towards whoever stands
//! on it and rights itself afterwards, and `func_sinkobject` sinks under them. How each moves is
//! read from gamex86.dll (the fulcrum's touch at `0x1030d888` and `_adjust_fulcrum` at
//! `0x1030dc9c`; the sinking one's at `0x1030ec60`, `0x1030ef40` and `0x1030f1a4`).
//! Only the player weighs anything here (assumed; the original asks only that what touches it
//! has it for ground).
use super::world::{turn, Ent, World};
use crate::collision::{Collider, PLAYER_HALF};
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// The original eases a platform back once a server frame.
const STEP: f32 = 0.05;
/// It pushes a sinking one down once for each of the player's own moves: one a drawn frame, taken
/// as 60 a second (assumed).
const TOUCHES: f32 = 60.;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Platform {
    /// Where it rests.
    home: Vec3,
    flags: u32,
    /// How much of its way back it gains as speed each step, and how much speed it keeps.
    back: f32,
    keeps: f32,
    /// Time not yet stepped through.
    owed: f32,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Kind {
    /// Tips at up to half `speed` degrees a second at its edge, to `limit` degrees. Flags 1 and 2
    /// keep it from tipping along its length and its width.
    Tip { speed: f32, limit: f32, size: Vec3, angles: Vec3, turning: Vec3 },
    /// Sinks faster by `gains` for each touch, to `depth` below its rest. Flag 2: once touched it
    /// falls all the way. Flag 4: left alone, it stops where it is.
    Sink { gains: f32, depth: f32, delay: f32, back_delay: f32, speed: f32, sinks_at: Option<f32>, back_at: Option<f32>, falling: bool, moving: bool },
}

impl Platform {
    pub(super) fn of(class: &str, keys: &BTreeMap<String, String>, home: Vec3, size: Vec3) -> Option<Self> {
        let key = |name: &str| keys.get(name).and_then(|v| v.trim().parse::<f32>().ok());
        let speed = key("speed");
        let (back, kind) = match class {
            "func_fulcrum" => (
                speed.map_or(0.096, |s| s * 0.002),
                Kind::Tip { speed: speed.unwrap_or(48.), limit: key("limit").unwrap_or(90.), size: size.max(Vec3::ONE), angles: Vec3::ZERO, turning: Vec3::ZERO },
            ),
            "func_sinkobject" => (
                speed.map_or(0.02, |s| s * 0.0004),
                Kind::Sink {
                    gains: speed.map_or(0.2, |s| s * 0.004),
                    depth: key("limit").unwrap_or(1000.),
                    delay: key("delay").unwrap_or(0.),
                    back_delay: key("resetdelay").unwrap_or(0.),
                    speed: 0.,
                    sinks_at: None,
                    back_at: None,
                    falling: false,
                    moving: false,
                },
            ),
            _ => return None,
        };
        // The sinking one's `resetspeed` is given as a speed too.
        let back = key("resetspeed").map_or(back, |r| if class == "func_sinkobject" { r * 0.004 } else { r });
        Some(Self { home, flags: key("spawnflags").unwrap_or(0.) as u32, back, keeps: key("dampening").unwrap_or(0.95), owed: 0., kind })
    }
    /// Move on by `dt`, with the player at `on` if they stand on it. Gives where it is now, and
    /// its turn if it is one that tips.
    fn advance(&mut self, now: f32, dt: f32, origin: Vec3, on: Option<Vec3>) -> (Vec3, Option<Quat>) {
        self.owed += dt;
        let steps = (self.owed / STEP) as u32;
        self.owed -= steps as f32 * STEP;
        let (flags, back, keeps, home) = (self.flags, self.back, self.keeps, self.home);
        match &mut self.kind {
            Kind::Tip { speed, limit, size, angles, turning } => {
                if let Some(feet) = on {
                    let at = turn(*angles).inverse() * (feet - origin);
                    let pitch = if flags & 1 == 0 { *speed * at.x / size.x } else { 0. };
                    let roll = if flags & 2 == 0 { -*speed * at.y / size.y } else { 0. };
                    // At its limit it turns only back.
                    let held = |angle: f32, turning: f32| if angle.abs() >= *limit && angle * turning > 0. { 0. } else { turning };
                    *turning = vec3(held(angles.x, pitch), 0., held(angles.z, roll));
                } else {
                    for _ in 0..steps {
                        *turning = (*turning - *angles * back) * keeps;
                        if turning.abs().max_element() <= 0.01 {
                            *turning = Vec3::ZERO;
                        }
                    }
                }
                *angles += *turning * dt;
                (origin, Some(turn(*angles)))
            }
            Kind::Sink { gains, depth, delay, back_delay, speed, sinks_at, back_at, falling, moving } => {
                let bottom = home.z - *depth;
                let touched = on.is_some() && (*delay <= 0. || *sinks_at.get_or_insert(now + *delay) <= now);
                if touched {
                    *speed -= *gains * TOUCHES * dt;
                    *moving = true;
                    *falling |= flags & 2 != 0;
                } else if *falling {
                    *speed -= *gains * steps as f32;
                } else if *moving && flags & 4 != 0 {
                    *speed = 0.;
                    *sinks_at = None;
                    *moving = false;
                } else if *moving {
                    for _ in 0..steps {
                        if *back_delay > 0. {
                            *speed = 0.;
                            if *back_at.get_or_insert(now + *back_delay) >= now {
                                continue;
                            }
                        }
                        let way = home.z - origin.z;
                        *speed = (*speed + way * back) * keeps;
                        if way.abs() < 0.5 && speed.abs() < 1. {
                            (*speed, *sinks_at, *back_at, *moving) = (0., None, None, false);
                            return (home, None);
                        }
                    }
                }
                let mut z = origin.z + *speed * dt;
                if z <= bottom && *speed < 0. {
                    (z, *speed) = (bottom, 0.);
                }
                (origin.with_z(z), None)
            }
        }
    }
}

/// Whether a body at `feet` rests on this: its whole base, as a tilted top meets it at an edge.
pub(super) fn rests_on(shape: &Collider, feet: Vec3) -> bool {
    let half = vec3(PLAYER_HALF.x, PLAYER_HALF.y, 1.);
    let hit = shape.trace(feet + Vec3::Z * 3., feet, half);
    // Ground steeper than this is no footing (the original's slope limit).
    !hit.start_solid && hit.fraction < 1. && hit.normal.z >= 0.7
}
/// Whether the base of a body at `feet` is inside this.
pub(super) fn under(shape: &Collider, feet: Vec3) -> bool {
    // A hair lower than the feet, so that what clears this clears the body.
    let at = feet + Vec3::Z * 0.98;
    shape.trace(at, at, vec3(PLAYER_HALF.x, PLAYER_HALF.y, 1.)).start_solid
}

impl World {
    /// Tip and sink what the player stands on, and let the rest come back. Whether any moved.
    pub(super) fn platforms_tick(&mut self, dt: f32, feet: Vec3) -> bool {
        if dt <= 0. {
            return false;
        }
        let mut moved = false;
        for e in self.ents.iter_mut().filter(|e| e.platform.is_some() && !e.removed) {
            let on = e.solid && !e.hidden && e.solid_shape().is_some_and(|s| rests_on(&s, feet));
            let Some(mut platform) = e.platform.take() else { continue };
            let (origin, rotation) = platform.advance(self.time, dt, e.origin, on.then_some(feet));
            e.platform = Some(platform);
            let rotation = rotation.unwrap_or(e.rotation);
            moved |= origin != e.origin || rotation != e.rotation;
            (e.origin, e.rotation) = (origin, rotation);
        }
        moved
    }
}

impl World {
    /// How far what the player stands on has turned since `before`, if it tips: their run goes
    /// on along it, or a slope falling away in front of them would count as leaving the ground.
    pub fn tipped_under(&self, before: &[(usize, Vec3, Quat)], feet: Vec3) -> Option<Quat> {
        before.iter().find_map(|&(id, was, faced)| {
            let e = self.ents.get(id).filter(|e| e.platform.is_some() && e.rotation != faced && e.solid && !e.removed)?;
            let on = rests_on(&e.collider.as_ref()?.placed(e.start_origin, was, faced), feet);
            on.then(|| e.rotation * faced.inverse())
        })
    }
}

/// Where one standing at `feet` on something that was at `was` is once it has moved and turned.
pub(super) fn taken(e: &Ent, was: (Vec3, Quat), feet: Vec3) -> Vec3 {
    e.origin + e.rotation * (was.1.inverse() * (feet - was.0)) - feet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(class: &str, keys: &[(&str, &str)]) -> World {
        let mut w = World::default();
        let keys = keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let platform = Platform::of(class, &keys, Vec3::ZERO, vec3(200., 200., 20.));
        assert!(platform.is_some());
        w.ents.push(Ent { class: "player".into(), ..Default::default() });
        w.ents.push(Ent {
            class: class.into(),
            solid: true,
            model: Some(1),
            collider: Some(Collider::fixture(vec3(-100., -100., -20.), vec3(100., 100., 0.))),
            platform,
            ..Default::default()
        });
        w
    }
    /// Play on with the player carried by it, as the viewer does, and falling to it.
    fn stand(w: &mut World, mut feet: Vec3, seconds: f32) -> Vec3 {
        for _ in 0..(seconds * 60.) as usize {
            let places = w.solid_places();
            w.tick(1. / 60., feet, false);
            feet += w.carried(&places, feet);
            let shape = w.ents[1].solid_shape().unwrap();
            for _ in 0..40 {
                if rests_on(&shape, feet - Vec3::Z * 0.1) || under(&shape, feet) {
                    break;
                }
                feet.z -= 0.1;
            }
        }
        feet
    }

    #[test]
    fn a_fulcrum_tips_towards_the_player_and_rights_itself() {
        let mut w = world("func_fulcrum", &[]);
        // 50 of 200 units out at 48 degrees a second: 12 a second.
        stand(&mut w, vec3(50., 0., 0.1), 1.);
        let down = w.ents[1].rotation * Vec3::X;
        assert!((8.0..14.).contains(&-down.z.asin().to_degrees()), "tipped {down}");
        for _ in 0..1200 {
            w.tick(1. / 60., vec3(0., 0., 500.), false);
        }
        assert!(w.ents[1].rotation.angle_between(Quat::IDENTITY).to_degrees() < 1., "level again");
        let mut w = world("func_fulcrum", &[]);
        stand(&mut w, vec3(0., 50., 0.1), 1.);
        assert!((w.ents[1].rotation * Vec3::Y).z < -0.1, "and to the side");
    }
    #[test]
    fn one_carried_by_a_tipping_platform_is_clear_of_it_and_turns_with_it() {
        let mut w = world("func_fulcrum", &[]);
        let mut feet = vec3(60., 20., 0.1);
        for _ in 0..40 {
            let places = w.solid_places();
            w.tick(1. / 60., feet, false);
            let turn = w.tipped_under(&places, feet).expect("stood on");
            assert!((turn * Vec3::X).z < 0., "a run outwards bends down");
            feet += w.carried(&places, feet);
            let half = vec3(PLAYER_HALF.x, PLAYER_HALF.y, 28.);
            let body = feet + Vec3::Z * 28.;
            assert!(!w.ents[1].solid_shape().unwrap().trace(body, body, half).start_solid);
        }
        assert_eq!(w.tipped_under(&[(1, Vec3::ZERO, Quat::IDENTITY)], vec3(0., 0., 300.)), None);
    }
    #[test]
    fn a_fulcrum_stops_at_its_limit_and_flags_hold_an_axis() {
        let mut p = Platform::of("func_fulcrum", &BTreeMap::from([("limit".into(), "20".into())]), Vec3::ZERO, vec3(200., 200., 20.)).unwrap();
        let mut last = Quat::IDENTITY;
        for i in 0..600 {
            last = p.advance(i as f32 / 60., 1. / 60., Vec3::ZERO, Some(vec3(90., 0., 0.))).1.unwrap();
        }
        assert!((19.5..21.).contains(&last.angle_between(Quat::IDENTITY).to_degrees()));
        let mut p = Platform::of("func_fulcrum", &BTreeMap::from([("spawnflags".into(), "1".into())]), Vec3::ZERO, vec3(200., 200., 20.)).unwrap();
        let turned = p.advance(0., 0.5, Vec3::ZERO, Some(vec3(90., 0., 0.))).1.unwrap();
        assert_eq!(turned, Quat::IDENTITY);
    }
    #[test]
    fn a_sinking_platform_carries_the_player_down_and_flag_four_leaves_it_there() {
        let mut w = world("func_sinkobject", &[("speed", "100"), ("spawnflags", "4")]);
        let feet = stand(&mut w, vec3(20., 0., 0.1), 2.);
        let sunk = w.ents[1].origin.z;
        assert!((-55.0..-40.).contains(&sunk), "sank to {sunk}");
        assert!((feet.z - sunk).abs() < 1., "player at {} on it", feet.z);
        for _ in 0..300 {
            w.tick(1. / 60., vec3(0., 0., 500.), false);
        }
        assert!((w.ents[1].origin.z - sunk).abs() < 1., "stays");
        // Without the flag it comes back up.
        let mut w = world("func_sinkobject", &[("speed", "100")]);
        stand(&mut w, vec3(20., 0., 0.1), 2.);
        for _ in 0..3600 {
            w.tick(1. / 60., vec3(0., 0., 500.), false);
        }
        assert_eq!(w.ents[1].origin, Vec3::ZERO);
    }
}
