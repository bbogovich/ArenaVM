//! Whether the player would see something happen: a game asks after an entity by putting it in
//! `World::watched`, and each tick is told whether the player stands by it, or faces it with
//! nothing solid between.
use super::fighters::clear;
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::{Vec2, Vec3};

/// This close is as good as seen.
const BY: f32 = 128.;
/// How far to each side of the view, and above and below it, still counts, in degrees.
const WIDE: Vec2 = Vec2::new(80., 64.);

/// Yaw and pitch of a way, in degrees.
fn angles(way: Vec3) -> Vec2 {
    Vec2::new(way.y.atan2(way.x).to_degrees(), way.z.atan2(way.truncate().length()).to_degrees())
}

/// Whether one standing at `feet` and looking along `forward` is by `at` or sees it.
fn sees(solid: Option<&Solid>, feet: Vec3, forward: Vec3, at: Vec3) -> bool {
    if feet.distance(at) <= BY {
        return true;
    }
    let eye = feet + Vec3::Z * crate::games::active().eye;
    let (to, ahead) = (angles(at - eye), angles(forward));
    let aside = (to.x - ahead.x + 180.).rem_euclid(360.) - 180.;
    aside.abs() <= WIDE.x && (to.y - ahead.y).abs() <= WIDE.y && clear(solid, eye, at)
}

pub(super) fn tick(world: &mut World, solid: Option<&Solid>) {
    if world.watched.is_empty() {
        return;
    }
    let (feet, forward) = (world.ents[world.player].origin, world.arsenal.forward);
    for (&id, seen) in world.watched.iter_mut() {
        *seen = sees(solid, feet, forward, world.ents[id].origin);
    }
}
