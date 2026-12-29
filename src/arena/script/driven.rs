//! A character a script crouches, or drives forwards or back as if its own keys were held.
use super::acting::pushing::crowds;
use super::figures::{sweep, State, STEP};
use super::world::Ent;
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// A script's push at its full strength, as a key held down gives.
const FULL: f32 = 127.;

/// Go the way it faces (back, when the push is negative) at its pace, unless something is there. A
/// walk of its own has it instead.
pub(super) fn drive(e: &mut Ent, state: &mut State, solid: Option<&Solid>, player: Vec3, dt: f32) {
    if state.drive == 0. || state.dead || state.walk.is_some() {
        return;
    }
    let pace = if state.runs { state.run_speed } else { state.walk_speed };
    let ahead = (e.rotation * Vec3::X).truncate().normalize_or_zero();
    let to = e.origin + (ahead * (state.drive / FULL).clamp(-1., 1.) * pace * dt).extend(0.);
    let clear = !(e.solid && crowds(e.origin, to, player))
        && solid.is_none_or(|s| {
            let trace = sweep(s, state, e.origin, to, STEP);
            trace.start_solid || trace.fraction >= 1.
        });
    if clear {
        e.origin = to;
    }
}
