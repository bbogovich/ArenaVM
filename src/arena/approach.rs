//! Doors that open for whoever walks up to them, for a game that gives each doorway a volume of
//! its own to be walked into. A door without a `Manner` behaves as doors otherwise do.
use super::movers::{Door, State};
use super::script::world::World;
use macroquad::prelude::*;

/// Further off than this a door that asks for heading takes no notice; nearer than `AT_IT` it
/// opens whichever way they go (the game's figures: `games/ef1/doors.rs`).
const IN_REACH: f32 = 72.;
const AT_IT: f32 = 32.;
/// How closely they have to be going for it: the cosine of the angle off.
const HEADING: f32 = 0.8;
/// A door about to shut waits this much longer while someone stands there.
const HELD: f32 = 0.5;
/// How often a door that goes on against someone harms them.
const BEAT: f32 = 0.05;

/// What such a door does beyond what every door does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Manner {
    /// Touching this opens it; none for a door only something else opens.
    pub sensor: Option<(Vec3, Vec3)>,
    /// Only for one heading for this point: the middle of the door and those it moves with.
    pub heading: Option<Vec3>,
    /// What it takes from one it shuts on.
    pub harm: f32,
    /// Goes on shutting against them rather than opening again.
    pub crusher: bool,
    /// Until it next harms.
    wait_to_harm: f32,
}

impl Manner {
    pub fn new(sensor: Option<(Vec3, Vec3)>, heading: Option<Vec3>, harm: f32, crusher: bool) -> Self {
        Self { sensor, heading, harm, crusher, wait_to_harm: 0. }
    }
}

/// One a door may answer to.
#[derive(Clone, Copy, Debug)]
pub struct Visitor {
    /// Who to harm; none for one a door can't hurt or be held by, such as a flying camera.
    pub who: Option<usize>,
    pub low: Vec3,
    pub high: Vec3,
    /// The point a game measures from, 24 over the feet.
    pub origin: Vec3,
    /// Which way they go; none counts as heading anywhere.
    pub velocity: Option<Vec3>,
}

impl Visitor {
    fn calls(&self, sensor: (Vec3, Vec3), heading: Option<Vec3>) -> bool {
        if !(self.low.cmple(sensor.1).all() && self.high.cmpge(sensor.0).all()) {
            return false;
        }
        let (Some(to), Some(velocity)) = (heading, self.velocity) else { return true };
        let away = to - self.origin;
        let far = away.length();
        far <= AT_IT || (far <= IN_REACH && away.normalize().dot(velocity.normalize_or_zero()) >= HEADING)
    }
}

impl Door {
    /// Open, or stay open a little longer, for any of them who is at it.
    pub fn called(&mut self, visitors: &[Visitor]) {
        let Some(Manner { sensor: Some(sensor), heading, .. }) = self.manner else { return };
        if self.locked || !visitors.iter().any(|v| v.calls(sensor, heading)) {
            return;
        }
        match self.state {
            State::Closed | State::Closing => self.requested = true,
            State::Open { remaining } if remaining >= 0. => self.state = State::Open { remaining: remaining.max(HELD) },
            _ => {}
        }
    }

    /// For a door with a manner: whether someone holds it open, and whom it harms this step, by
    /// how much. None for any other door.
    pub fn meet(&mut self, dt: f32, visitors: &[Visitor]) -> Option<(bool, Vec<(usize, f32)>)> {
        let manner = self.manner.as_mut()?;
        let met: Vec<usize> = if self.state == State::Closing {
            let shape = self.collider.translated(self.moved + self.direction * self.position);
            visitors
                .iter()
                .filter_map(|v| {
                    let (middle, half) = ((v.low + v.high) * 0.5, (v.high - v.low) * 0.5 - Vec3::ONE);
                    v.who.filter(|_| shape.touches(middle, middle, half))
                })
                .collect()
        } else {
            vec![]
        };
        let mut struck = vec![];
        if met.is_empty() {
            manner.wait_to_harm = 0.;
        } else if manner.wait_to_harm > 0. {
            manner.wait_to_harm -= dt;
        } else {
            manner.wait_to_harm = BEAT;
            if manner.harm > 0. {
                struck = met.iter().map(|&who| (who, manner.harm)).collect();
            }
        }
        Some((!met.is_empty() && !manner.crusher, struck))
    }
}

impl World {
    /// The characters about, as a door sees them.
    pub fn visitors(&self) -> Vec<Visitor> {
        self.ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.hidden && !e.removed)
            .filter_map(|(id, e)| {
                let (low, high) = super::script::figures::target(e)?;
                let walking = e.figure.as_ref().is_some_and(|f| f.state.walk.is_some());
                Some(Visitor { who: Some(id), low, high, origin: e.origin, velocity: (!walking).then_some(Vec3::ZERO) })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::movers::Movers;
    use crate::bsp::Bsp;

    /// The first door of the two-box map, with a volume round the origin.
    fn door(heading: Option<Vec3>) -> Door {
        let mut map = Bsp::two_boxes();
        map.entities = vec![[("classname", "func_door"), ("model", "*0"), ("angle", "-1")].map(|(k, v)| (k.to_owned(), v.to_owned())).into()];
        let mut door = Movers::load(&map).unwrap().doors.remove(0);
        door.manner = Some(Manner::new(Some((vec3(-120., -64., 0.), vec3(120., 64., 128.))), heading, 2., false));
        door
    }

    fn at(x: f32, velocity: Option<Vec3>) -> Visitor {
        let feet = vec3(x, 0., 0.);
        Visitor { who: Some(7), low: feet - vec3(12., 12., 0.), high: feet + vec3(12., 12., 56.), origin: feet + Vec3::Z * 24., velocity }
    }

    /// TC-7 (R-EF-004.C9): whoever touches the volume opens the door; nobody outside it does.
    #[test]
    fn whoever_walks_into_the_volume_opens_the_door() {
        let mut d = door(None);
        d.called(&[at(140., None)]);
        assert!(!d.requested);
        d.called(&[at(100., Some(Vec3::ZERO))]);
        assert!(d.requested);
    }

    /// TC-7: a door that asks for heading takes one near it and going at it, or all but in it.
    #[test]
    fn a_door_that_asks_for_heading_answers_one_who_is_coming() {
        let to = vec3(0., 0., 40.);
        let cases = [(100., -Vec3::X, false), (60., -Vec3::X, true), (60., Vec3::X, false), (60., Vec3::Y, false), (60., Vec3::ZERO, false), (20., Vec3::X, true)];
        for (x, velocity, opens) in cases {
            let mut d = door(Some(to));
            d.called(&[at(x, Some(velocity * 200.))]);
            assert_eq!(d.requested, opens, "at {x} going {velocity}");
        }
    }

    /// TC-7: a locked door stays shut, and one open stays so while someone is there.
    #[test]
    fn a_locked_door_stays_shut_and_an_open_one_waits_for_whoever_is_there() {
        let mut d = door(None);
        d.locked = true;
        d.called(&[at(0., None)]);
        assert!(!d.requested);
        d.locked = false;
        d.state = State::Open { remaining: 0.1 };
        d.called(&[at(0., None)]);
        assert_eq!(d.state, State::Open { remaining: HELD });
        // One that stays open goes on staying open.
        d.state = State::Open { remaining: -1. };
        d.called(&[at(0., None)]);
        assert_eq!(d.state, State::Open { remaining: -1. });
    }

    /// TC-9 (R-EF-004.C11): shutting on someone, it harms them and opens again, unless it is a
    /// crusher, which goes on and harms them again a beat later.
    #[test]
    fn a_door_that_shuts_on_someone_does_what_its_keys_say() {
        let mut d = door(None);
        let (min, max) = d.collider.extent().unwrap();
        let middle = (min + max) * 0.5;
        let inside = Visitor { who: Some(7), low: middle - Vec3::splat(12.), high: middle + Vec3::splat(12.), origin: middle, velocity: None };
        assert_eq!(d.meet(0.01, &[inside]), Some((false, vec![])), "only as it shuts");
        d.state = State::Closing;
        assert_eq!(d.meet(0.01, &[inside]), Some((true, vec![(7, 2.)])));
        d.manner.as_mut().unwrap().crusher = true;
        d.manner.as_mut().unwrap().wait_to_harm = 0.;
        assert_eq!(d.meet(0.03, &[inside]), Some((false, vec![(7, 2.)])));
        assert_eq!(d.meet(0.03, &[inside]), Some((false, vec![])));
        assert_eq!(d.meet(0.03, &[inside]), Some((false, vec![])));
        assert_eq!(d.meet(0.03, &[inside]), Some((false, vec![(7, 2.)])));
        d.manner = None;
        assert_eq!(d.meet(0.03, &[inside]), None);
    }
}
