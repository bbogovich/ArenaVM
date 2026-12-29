//! What scripts and maps ask of characters beyond walking, posing and fighting (`efgamex86.dll`,
//! read without running it).
//!
//! The use key: the player's hand reaches 64 units along the view, and what it meets first
//! answers. A character does only while it lives and a script has made it the player's to use
//! (`SET_PLAYER_USABLE`); spawning gives none that. How it answers is in `level/greeting.rs`.
use crate::arena::script::arsenal::ray_box;
use crate::arena::script::figures;
use crate::arena::script::world::World;
use macroquad::prelude::Vec3;

/// The key on a character that the player may use, `1` while they may.
pub const USABLE: &str = "player_usable";

/// The character that would answer the hand going from `eye` to `reach`, and how far along that
/// is, as a part of the whole. Nothing behind something solid does.
pub fn by_hand(world: &World, eye: Vec3, reach: Vec3) -> Option<(usize, f32)> {
    let along = reach - eye;
    let met = |id: usize| {
        let e = &world.ents[id];
        if e.removed || e.hidden || e.key(USABLE) != Some("1") {
            return None;
        }
        let (low, high) = figures::target(e)?;
        ray_box(eye, along, low, high).filter(|&far| far <= 1.).map(|far| (id, far))
    };
    let (id, far) = (0..world.ents.len()).filter_map(met).min_by(|a, b| a.1.total_cmp(&b.1))?;
    let walled = (0..world.ents.len()).any(|other| {
        let e = &world.ents[other];
        e.solid && !e.hidden && !e.removed && world.met(other, eye, reach).is_some_and(|wall| wall < far)
    });
    (!walled).then_some((id, far))
}
