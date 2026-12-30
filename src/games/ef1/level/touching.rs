//! Whom a trigger is for. Read from the game's program without running it: the player and every
//! living character set triggers off alike, unless the trigger says otherwise.
use super::super::fighting::team;
use super::{flags, named, World};
use crate::arena::script::fighters::PLAYER_TEAM;

const PLAYER_ONLY: u32 = 1;
const USED: u32 = 4;
const FIRED_IN: u32 = 8;
const CHARACTERS_ONLY: u32 = 16;
/// What scripts call the player.
const PLAYER: &str = "Munro";

/// Whether what the map placed there answers someone in it. Things other than the two kinds of
/// trigger answer the player alone here.
pub(super) fn answers(world: &World, id: usize, who: usize) -> bool {
    let player = who == world.player;
    let class = world.ents[id].class.as_str();
    if !["trigger_once", "trigger_multiple", super::USED_TRIGGER].iter().any(|c| class.eq_ignore_ascii_case(c)) {
        return player;
    }
    let flags = flags(world, id);
    let has = |flag: u32| flags & flag != 0;
    // Its side comes first, whatever else it asks.
    if named(world, id, "team").map(|side| team(&side)).is_some_and(|side| !side.is_empty() && side != side_of(world, who)) {
        return false;
    }
    if has(PLAYER_ONLY) {
        return player;
    }
    // Nobody but the player presses Use, and that a character fires in one isn't looked at (assumed
    // to matter nowhere).
    if player && has(CHARACTERS_ONLY) || !player && has(USED | FIRED_IN) {
        return false;
    }
    named(world, id, "npc_targetname").is_none_or(|name| called(world, who).is_some_and(|own| own.eq_ignore_ascii_case(&name)))
}

/// One who was there from the start goes by the name of the place that brought them.
fn called(world: &World, who: usize) -> Option<String> {
    if who == world.player {
        return Some(PLAYER.into());
    }
    named(world, who, "npc_targetname").or_else(|| named(world, who, "script_targetname"))
}

fn side_of(world: &World, who: usize) -> String {
    let e = &world.ents[who];
    team(e.figure.as_ref().map_or_else(|| e.key(PLAYER_TEAM).unwrap_or(""), |f| &f.state.team))
}

#[cfg(test)]
#[path = "touching_tests.rs"]
mod tests;
