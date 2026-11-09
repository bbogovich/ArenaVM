//! Doors and other brush entities a map defines. Only what the map's own keys state. A door a
//! level script names is left to that script, once scripts run; opening it on approach would
//! undo a puzzle or a locked route.
use crate::bsp::Bsp;
use crate::collision::Collider;
use anyhow::Result;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Closed,
    Opening,
    Open { remaining: f32 },
    Closing,
}

#[derive(Debug)]
pub struct Door {
    pub model: usize,
    pub direction: Vec3,
    pub travel: f32,
    pub speed: f32,
    /// Seconds open before closing again; negative stays open.
    pub wait: f32,
    pub position: f32,
    pub state: State,
    pub min: Vec3,
    pub max: Vec3,
    pub sound_move: Option<String>,
    pub sound_stop: Option<String>,
    /// A script owns this door, so nearby players do not open it.
    pub scripted: bool,
    pub collider: Collider,
}

/// A map angle: yaw in degrees, with -1 up and -2 down.
pub fn direction(angle: f32) -> Vec3 {
    match angle {
        a if a == -1. => Vec3::Z,
        a if a == -2. => -Vec3::Z,
        a => vec3(a.to_radians().cos(), a.to_radians().sin(), 0.),
    }
}

/// How far a door slides: its own extent along its direction, less the part left showing.
pub fn travel(min: Vec3, max: Vec3, direction: Vec3, lip: f32) -> f32 {
    ((max - min) * direction.abs()).element_sum().abs() - lip
}

impl Door {
    pub fn offset(&self) -> Vec3 {
        self.direction * self.position
    }
    /// Advance one step. Returns the sound to start at this moment, if any.
    pub fn tick(&mut self, dt: f32, wanted: bool, blocked: bool) -> Option<&str> {
        match self.state {
            State::Closed => {
                if wanted {
                    self.state = State::Opening;
                    return self.sound_move.as_deref();
                }
            }
            State::Opening => {
                self.position = (self.position + self.speed * dt).min(self.travel);
                if self.position >= self.travel {
                    self.state = State::Open { remaining: self.wait };
                    return self.sound_stop.as_deref();
                }
            }
            State::Open { remaining } => {
                if remaining >= 0. {
                    let remaining = remaining - dt;
                    if remaining <= 0. && !wanted {
                        self.state = State::Closing;
                        return self.sound_move.as_deref();
                    }
                    self.state = State::Open { remaining: remaining.max(0.) };
                }
            }
            State::Closing => {
                if wanted || blocked {
                    self.state = State::Opening;
                    return self.sound_move.as_deref();
                }
                self.position = (self.position - self.speed * dt).max(0.);
                if self.position <= 0. {
                    self.state = State::Closed;
                    return self.sound_stop.as_deref();
                }
            }
        }
        None
    }
    pub fn moving(&self) -> bool {
        matches!(self.state, State::Opening | State::Closing)
    }
}

pub struct Movers {
    pub doors: Vec<Door>,
    pub teleports: Vec<(Vec3, Vec3, Vec3)>,
    pub level_exits: Vec<(Vec3, Vec3, String)>,
    /// Every solid brush entity that does not move, for collision.
    pub statics: Vec<Collider>,
}

fn float(e: &std::collections::BTreeMap<String, String>, key: &str) -> Option<f32> {
    e.get(key).and_then(|v| v.parse().ok()).filter(|v: &f32| v.is_finite())
}

impl Movers {
    /// `script` is the map's level script, consulted only for which entities it names.
    pub fn load(map: &Bsp, script: &str) -> Result<Self> {
        let mut result = Self { doors: vec![], teleports: vec![], level_exits: vec![], statics: vec![] };
        for e in &map.entities {
            let class = e.get("classname").map(String::as_str).unwrap_or("");
            let Some(index) = e
                .get("model")
                .and_then(|m| m.strip_prefix('*'))
                .and_then(|m| m.parse::<usize>().ok())
                .filter(|&i| i < map.models.len())
            else {
                continue;
            };
            let model = &map.models[index];
            let (min, max) = (model.min, model.max);
            match class {
                "func_door" => {
                    let direction = direction(float(e, "angle").unwrap_or(0.));
                    let scripted = e
                        .get("targetname")
                        .is_some_and(|name| script.contains(&format!("${name}")));
                    result.doors.push(Door {
                        model: index,
                        direction,
                        travel: travel(min, max, direction, float(e, "lip").unwrap_or(8.)).max(0.),
                        speed: float(e, "speed").filter(|s| *s > 0.).unwrap_or(100.),
                        wait: float(e, "wait").unwrap_or(3.),
                        position: 0.,
                        state: State::Closed,
                        min,
                        max,
                        sound_move: e.get("sound_move").cloned(),
                        sound_stop: e.get("sound_stop").cloned(),
                        scripted,
                        collider: Collider::model(map, index, Vec3::ZERO, Quat::IDENTITY, true)?,
                    });
                }
                "trigger_changelevel" => {
                    if let Some(next) = e.get("map") {
                        result.level_exits.push((min, max, next.clone()));
                    }
                }
                "trigger_teleport" => {
                    let destination = e
                        .get("target")
                        .and_then(|target| {
                            map.entities.iter().find(|d| d.get("targetname") == Some(target))
                        })
                        .and_then(|d| d.get("origin"))
                        .and_then(|o| crate::interaction::vector(o));
                    if let Some(destination) = destination {
                        result.teleports.push((min, max, destination));
                    }
                }
                c if c.starts_with("trigger_") => {}
                _ => result.statics.push(Collider::model(map, index, Vec3::ZERO, Quat::IDENTITY, true)?),
            }
        }
        Ok(result)
    }
    /// The whole set of moving and fixed brush colliders, as they stand now.
    pub fn colliders(&self) -> Vec<Collider> {
        let mut all = self.statics.clone();
        for door in &self.doors {
            all.push(door.collider.translated(door.offset()));
        }
        all
    }
    pub fn transforms(&self) -> Vec<(usize, Vec3, Quat)> {
        self.doors
            .iter()
            .filter(|d| d.position > 0.)
            .map(|d| (d.model, d.offset(), Quat::IDENTITY))
            .collect()
    }
}

/// Inside a box grown by `margin`. Triggers and door sensors both use it.
pub fn near(point: Vec3, min: Vec3, max: Vec3, margin: f32) -> bool {
    point.cmpge(min - Vec3::splat(margin)).all() && point.cmple(max + Vec3::splat(margin)).all()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_angles_follow_the_engine_convention() {
        assert_eq!(direction(-1.), Vec3::Z);
        assert_eq!(direction(-2.), -Vec3::Z);
        assert!((direction(90.) - Vec3::Y).length() < 1e-5);
    }
    #[test]
    fn a_door_slides_its_extent_less_the_lip() {
        let t = travel(Vec3::ZERO, vec3(64., 8., 96.), Vec3::X, 8.);
        assert_eq!(t, 56.);
        assert_eq!(travel(Vec3::ZERO, vec3(64., 8., 96.), Vec3::Z, 0.), 96.);
    }
    fn door() -> Door {
        Door {
            model: 1,
            direction: Vec3::X,
            travel: 10.,
            speed: 10.,
            wait: 1.,
            position: 0.,
            state: State::Closed,
            min: Vec3::ZERO,
            max: Vec3::ONE,
            sound_move: Some("move".into()),
            sound_stop: Some("stop".into()),
            scripted: false,
            collider: Collider::fixture(Vec3::ZERO, Vec3::ONE),
        }
    }
    #[test]
    fn a_door_opens_waits_closes_and_says_so() {
        let mut d = door();
        assert_eq!(d.tick(0.1, false, false), None);
        assert_eq!(d.tick(0.1, true, false), Some("move"));
        for _ in 0..9 {
            assert_eq!(d.tick(0.1, false, false), None);
        }
        assert_eq!(d.tick(0.11, false, false), Some("stop"));
        assert!(matches!(d.state, State::Open { .. }));
        assert_eq!(d.tick(1.01, false, false), Some("move"));
        assert_eq!(d.state, State::Closing);
        for _ in 0..12 {
            d.tick(0.1, false, false);
        }
        assert_eq!(d.state, State::Closed);
        assert_eq!(d.position, 0.);
    }
    #[test]
    fn a_door_stays_open_for_someone_near_and_reopens_when_blocked() {
        let mut d = door();
        d.tick(0.1, true, false);
        for _ in 0..11 {
            d.tick(0.1, true, false);
        }
        for _ in 0..50 {
            d.tick(0.1, true, false);
        }
        assert!(matches!(d.state, State::Open { .. }));
        d.tick(0.1, false, false);
        assert_eq!(d.state, State::Closing);
        d.tick(0.1, false, true);
        assert_eq!(d.state, State::Opening);
    }
    #[test]
    fn a_negative_wait_stays_open() {
        let mut d = door();
        d.wait = -1.;
        d.tick(0.1, true, false);
        for _ in 0..11 {
            d.tick(0.1, false, false);
        }
        for _ in 0..50 {
            d.tick(0.1, false, false);
        }
        assert!(matches!(d.state, State::Open { .. }));
    }
}
