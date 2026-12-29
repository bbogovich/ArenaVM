//! A `func_train` goes from one `path_corner` to the next by itself, from the level's start on,
//! whether it has a name or not (`efgamex86.dll` `0x2006f950`, `0x2006f810`, `0x2006f6a0`, read
//! without running it). It begins at the corner it targets. A corner's `speed` is for the way on
//! from there, else the train's own counts; its `wait` holds the train there first; and getting
//! there sets off whatever else has the name of the corner's `target`. A path that goes back to
//! its beginning goes round, one that doesn't leaves the train at its end. What a train does to
//! one in its way (`dmg`, flag 4) isn't done: the shared code decides what holds a mover.
use super::number;
use crate::arena::script::world::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const SPEED: f32 = 100.;

/// A train's present leg.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Leg {
    /// The corner it goes to, or stands at.
    corner: usize,
    /// When it gets there, or when it leaves; none once there is nowhere to go.
    until: Option<f32>,
    going: bool,
}

/// What a saved game keeps of them. A train that isn't here has yet to begin.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trains {
    on: BTreeMap<usize, Leg>,
    #[serde(skip)]
    known: Option<Vec<usize>>,
}

/// The corner something's `target` names, and the other things of that name.
fn onward(world: &World, id: usize) -> (Option<usize>, Vec<usize>) {
    let target = world.ents[id].target();
    if target.is_empty() {
        return (None, Vec::new());
    }
    let (corners, others): (Vec<_>, Vec<_>) = world.named(target).into_iter().partition(|&id| world.ents[id].class == "path_corner");
    (corners.first().copied(), others)
}

impl Trains {
    /// Take them on. Says what they set off, and which train did it.
    pub fn tick(&mut self, world: &mut World) -> Vec<(usize, usize)> {
        let trains = self.known.get_or_insert_with(|| (0..world.ents.len()).filter(|&id| world.ents[id].class.eq_ignore_ascii_case("func_train")).collect());
        let mut set_off = Vec::new();
        for &id in trains.iter() {
            if world.ents[id].removed {
                continue;
            }
            let mut leg = match self.on.get(&id) {
                Some(leg) => *leg,
                None => {
                    let Some(first) = onward(world, id).0 else { continue };
                    let there = world.ents[first].origin;
                    world.send(id, Some(there), None, 0.);
                    Leg { corner: first, until: Some(world.time), going: true }
                }
            };
            if leg.until.is_some_and(|until| world.time >= until) {
                if leg.going {
                    set_off.extend(onward(world, leg.corner).1.into_iter().map(|other| (other, id)));
                    let wait = number(world, leg.corner, "wait").unwrap_or(0.).max(0.);
                    (leg.going, leg.until) = (false, Some(world.time + wait));
                }
                if leg.until.is_some_and(|until| world.time >= until) {
                    leg = depart(world, id, leg.corner);
                }
            }
            self.on.insert(id, leg);
        }
        set_off
    }
}

/// Leave a corner for the next.
fn depart(world: &mut World, id: usize, from: usize) -> Leg {
    let Some(next) = onward(world, from).0 else { return Leg { corner: from, until: None, going: false } };
    let speed = |id| number(world, id, "speed").filter(|&speed| speed != 0.);
    let speed = speed(from).or(speed(id)).unwrap_or(SPEED).max(1.);
    let to = world.ents[next].origin;
    let seconds = world.ents[id].origin.distance(to) / speed;
    // Two corners in one place would otherwise be gone round within a tick for ever.
    world.send(id, Some(to), None, seconds);
    Leg { corner: next, until: Some(world.time + seconds), going: true }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Play, START};
    use super::super::{restore, save};
    use crate::bsp::Bsp;
    use macroquad::prelude::{vec3, Vec3};

    type Thing = &'static [(&'static str, &'static str)];
    const LIFT: Thing = &[("classname", "func_train"), ("model", "*1"), ("origin", "0 0 6"), ("target", "low")];
    const LOW: Thing = &[("classname", "path_corner"), ("targetname", "low"), ("origin", "0 0 0"), ("target", "high")];
    const HIGH: Thing = &[("classname", "path_corner"), ("targetname", "high"), ("origin", "0 0 200"), ("target", "low"), ("wait", "1"), ("speed", "50")];
    const LAMP: Thing = &[("classname", "func_usable"), ("targetname", "low")];

    fn lift(play: &Play) -> usize {
        play.world.ents.iter().position(|e| e.class == "func_train").unwrap()
    }
    fn at(play: &Play) -> Vec3 {
        play.world.ents[lift(play)].origin
    }
    fn near(play: &Play, z: f32) {
        assert!((at(play) - vec3(0., 0., z)).length() < 11., "{} for {z}", at(play));
    }

    /// TC-4 (R-EF-009.C10): a train goes round its corners by itself, by the corner's speed or its
    /// own, waits where one says so, and sets off what else the corner targets.
    #[test]
    fn a_train_goes_round_its_corners_by_itself() {
        let mut play = Play::new("train", &[START, LIFT, LOW, HIGH, LAMP], &[]);
        let lamp = play.world.ents.iter().position(|e| e.class == "func_usable").unwrap();
        play.go(0.05);
        near(&play, 0.);
        play.go(1.);
        near(&play, 100.);
        assert!(!play.world.ents[lamp].hidden);
        play.go(1.5);
        near(&play, 200.);
        assert!(play.world.ents[lamp].hidden);
        // A second there, then back at 50 a second.
        play.go(2.5);
        near(&play, 100.);
        play.go(3.);
        near(&play, 100.);
    }

    /// TC-4 (R-EF-009.C10): it carries whoever stands on it.
    #[test]
    fn a_train_carries_whoever_stands_on_it() {
        let mut play = Play::new("aboard", &[START, LIFT, LOW, HIGH], &[]);
        play.go(0.5);
        let id = lift(&play);
        let e = &play.world.ents[id];
        let high = Bsp::two_boxes().models[1].max.z;
        let feet = vec3(32., 0., high + e.origin.z);
        let before = vec![(id, e.origin, e.rotation)];
        play.go(0.05);
        assert!((play.world.carried(&before, feet) - (at(&play) - before[0].1)).length() < 0.5);
        assert!(at(&play).z > before[0].1.z);
    }

    /// TC-4 (R-EF-009.C10): a path with an end leaves it there, and a saved game goes on from
    /// where the train was.
    #[test]
    fn a_train_stops_at_the_end_and_is_saved_on_its_way() {
        const END: Thing = &[("classname", "path_corner"), ("targetname", "high"), ("origin", "0 0 200")];
        let mut play = Play::new("trainend", &[START, LIFT, LOW, END], &[]);
        play.go(1.);
        let kept = save(&play.world).unwrap();
        restore(&mut play.world, &kept);
        play.go(0.5);
        near(&play, 150.);
        play.go(4.);
        assert_eq!(at(&play), vec3(0., 0., 200.));
    }
}
