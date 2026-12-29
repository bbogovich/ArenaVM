//! Those who go after the same one spread round them, where there is room: one that finds a friend
//! before it on its side of the enemy makes for another side. All of this is assumed.
use super::figures::{self, State};
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// A friend within so many degrees of its own side of the enemy has that side.
const ASIDE: f32 = 40.;
/// The other sides it thinks of, in degrees from its own. Further round it would run into them.
const SIDES: [f32; 4] = [50., -50., 100., -100.];
/// How far from the enemy those who fight from afar come up, at most.
const RING: f32 = 200.;
/// A place a friend goes to within so many times that is beside them.
const ABOUT: f32 = 2.;

/// Where one goes to come within `near` of an enemy whose place is `at`, if not straight there.
pub(super) fn place(world: &World, solid: Option<&Solid>, id: usize, state: &State, enemy: usize, at: Vec3, near: f32) -> Option<Vec3> {
    let here = world.ents[id].origin;
    let ring = (near * 0.9).min(RING);
    let bearing = |from: Vec3| (from.y - at.y).atan2(from.x - at.x).to_degrees();
    let apart = |a: f32, b: f32| ((a - b + 180.).rem_euclid(360.) - 180.).abs();
    // Which side each friend about them has, or is going to.
    let sides: Vec<f32> = world
        .ents
        .iter()
        .enumerate()
        .filter(|(other, e)| *other != id && !e.removed && !e.hidden)
        .filter_map(|(other, e)| {
            let its = &e.figure.as_ref()?.state;
            let after = its.fight.as_ref().is_some_and(|f| f.mind.enemy == Some(enemy));
            if its.dead || !after || its.team != state.team {
                return None;
            }
            let goal = its.walk.as_ref().filter(|w| w.pursuit.is_some()).map(|w| w.goal).filter(|g| (8.0..ring * ABOUT).contains(&g.distance(at)));
            // Who is nearer comes first to the side it is on.
            let first = e.origin.distance(at).total_cmp(&here.distance(at)).then(other.cmp(&id)).is_lt();
            (goal.is_some() || first).then(|| bearing(goal.unwrap_or(e.origin)))
        })
        .collect();
    let free = |side: f32| sides.iter().all(|s| apart(*s, side) >= ASIDE);
    let own = bearing(here);
    if free(own) {
        return None;
    }
    SIDES.iter().map(|by| own + by).filter(|side| free(*side)).map(|side| at + Vec2::from_angle(side.to_radians()).extend(0.) * ring).find(|spot| {
        !figures::taken(world, *spot, state.half_width, state.height) && solid.is_none_or(|s| figures::passes(s, state, at, *spot))
    })
}

#[cfg(test)]
#[path = "spreading_tests.rs"]
mod tests;
