//! What a door and a trigger fire beyond their `target` as they go off: a door's targets as it
//! opens and shuts, and a trigger's `target2` once it is left alone (read from the game's program
//! without running it: efgamex86.dll `0x2006e760`, `0x2006e630`, `0x2007e6d0`, `0x2007e820`).
use super::{named, number};
use crate::arena::approach::{OPENED, SHUT, STARTED};
use crate::arena::script::world::{Ent, World};
use std::collections::{BTreeMap, BTreeSet};

/// Where a door's `target` is kept, so that firing the door doesn't fire it.
const TARGET: &str = "$target";

/// Only the first door of a team, in the map's order, has a `target` that counts: the others send
/// a use on to it.
pub(super) fn door_targets(door: &mut Ent, teams: &mut BTreeSet<String>) {
    let first = door.key("team").is_none_or(|team| teams.insert(team.to_ascii_lowercase()));
    if let Some(target) = door.key("target").map(str::to_owned) {
        if first {
            door.put_key(TARGET, &target);
        }
        door.put_key("target", "");
    }
}

/// `target` as a door starts to open from shut, `opentarget` as each leaf gets open and
/// `closetarget` as each gets shut.
pub(super) fn doors(world: &mut World) {
    for (model, done) in std::mem::take(&mut world.stage.doors) {
        let Some(id) = world.ents.iter().position(|e| e.class == "func_door" && e.model == Some(model)) else { continue };
        let by = world.ents[id].activator().or(Some(world.player));
        for (what, key) in [(STARTED, TARGET), (OPENED, "opentarget"), (SHUT, "closetarget")] {
            if let Some(name) = named(world, id, key).filter(|_| done & what != 0) {
                world.fire_named(&name, by);
            }
        }
    }
}

/// Whether a trigger has a second thing to fire.
pub(super) fn awaits(world: &World, id: usize) -> bool {
    named(world, id, "target2").is_some()
}

/// How long it has to be left alone, in seconds.
pub(super) fn quiet(world: &World, id: usize) -> f32 {
    number(world, id, "speed").filter(|s| *s > 0.).unwrap_or(1.)
}

/// Fire the `target2` of each trigger that has been left alone long enough; any touch of one
/// waiting puts it off.
pub(super) fn second_targets(world: &mut World, awaiting: &mut BTreeMap<usize, f32>) {
    let now = world.time;
    let mut due = vec![];
    awaiting.retain(|&id, at| {
        if world.ents[id].removed {
            return false;
        }
        if world.ents[id].touched() {
            *at = now + quiet(world, id);
        }
        let waits = now < *at;
        if !waits {
            due.push(id);
        }
        waits
    });
    for id in due {
        if let Some(name) = named(world, id, "target2") {
            let by = world.ents[id].activator();
            world.fire_named(&name, by);
        }
    }
}
