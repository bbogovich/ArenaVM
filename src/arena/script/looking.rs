//! A character turns its head to what it has been told to look at, as far as its neck goes, and
//! back when it is told of nothing. The parts below the head don't turn with it.
use super::figures::{State, ABOVE_FEET};
use super::world::World;
use macroquad::prelude::*;

/// How far a head turns to the left and to the right, up and down, in degrees, for one whose game
/// gives no other figures.
const NECK: [f32; 4] = [80., 80., 45., 45.];
/// How fast it goes there, in degrees a second (assumed).
const SPEED: f32 = 240.;
/// How far the eyes are under the top of a character (assumed).
const EYES_UNDER_TOP: f32 = 6.;

/// Where a character's eyes are, and where anything else is looked at.
fn point(world: &World, id: usize) -> Vec3 {
    let e = &world.ents[id];
    if id == world.player {
        return e.origin + Vec3::Z * crate::games::active().eye;
    }
    match &e.figure {
        Some(f) => e.origin + Vec3::Z * ((f.state.height - ABOVE_FEET - EYES_UNDER_TOP) * f.state.scale),
        None => world.sounds_from(id),
    }
}

/// The yaw and pitch a head would have, against its body, to face what it looks at.
fn wanted(world: &World, id: usize, state: &State) -> Option<(f32, f32)> {
    let at = state.look.filter(|&at| !state.dead && at != id && world.ents.get(at).is_some_and(|e| !e.removed))?;
    let along = world.ents[id].rotation.inverse() * (point(world, at) - point(world, id));
    let [left, right, up, down] = state.neck.unwrap_or(NECK);
    let yaw = along.y.atan2(along.x).to_degrees().clamp(-right, left);
    let pitch = along.z.atan2(along.truncate().length()).to_degrees().clamp(-down, up);
    Some((yaw, pitch))
}

/// How far up one who looks at nothing holds its head, as it was told to.
fn tilted(state: &State) -> f32 {
    let [_, _, up, down] = state.neck.unwrap_or(NECK);
    if state.dead { 0. } else { state.tilt.clamp(-down, up) }
}

/// Bring every head on towards where it wants to be.
pub fn tick(world: &mut World, dt: f32) {
    for id in 0..world.ents.len() {
        let Some(figure) = world.ents[id].figure.as_ref() else { continue };
        let (yaw, pitch) = wanted(world, id, &figure.state).unwrap_or_else(|| (0., tilted(&figure.state)));
        let near = |now: f32, to: f32| now + (to - now).clamp(-SPEED * dt, SPEED * dt);
        if let Some(figure) = world.ents[id].figure.as_mut() {
            let head = &mut figure.state.head;
            *head = vec2(near(head.x, yaw), near(head.y, pitch));
        }
    }
}

/// The turn that puts a head there: up is a turn about the model's left axis that lifts its front.
pub(super) fn turned(head: Vec2) -> Quat {
    Quat::from_rotation_z(head.x.to_radians()) * Quat::from_rotation_y(-head.y.to_radians())
}
