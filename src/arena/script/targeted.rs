//! Who is taking aim at the player, for a game that warns of it.
use super::world::World;

/// Is anyone living taking aim at the player, or said by a script to be?
pub fn targeted(world: &World) -> bool {
    world.ents.iter().filter(|e| !e.removed && !e.hidden).any(|e| {
        e.actor.as_ref().is_some_and(|a| a.health > 0. && a.brain.as_ref().is_some_and(|b| b.takes_aim_at(world.player)))
    })
}
