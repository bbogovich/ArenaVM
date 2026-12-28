//! What level scripts ask of characters: the one way through which they do. There are no characters
//! yet, so each thing asked is counted (`World::deferred`) and said once, and over after a time that
//! lets the script go on.
use super::icarus::Value;
use crate::arena::script::world::World;

/// How long a walk or a held pose counts as taking, in seconds, while nobody walks or poses
/// (assumed): long enough for a scene's lines not to fall on top of each other.
const NOMINAL: f32 = 1.;

/// Whether an entity is a character, or what makes one.
pub fn is(world: &World, id: usize) -> bool {
    world.ents[id].class.to_ascii_lowercase().starts_with("npc_")
}

/// Do something with a character: a script's `set` key, or `kill`. Says how many seconds that takes.
pub fn act(world: &mut World, _id: usize, key: &str, value: &Value) -> f32 {
    undone(world, format!("character {key}"));
    match key {
        "SET_NAVGOAL" => NOMINAL,
        // -1 holds a pose until told otherwise, which no script waits for.
        "SET_ANIM_HOLDTIME_BOTH" | "SET_ANIM_HOLDTIME_UPPER" | "SET_ANIM_HOLDTIME_LOWER" if value.number() > 0. => NOMINAL,
        _ => 0.,
    }
}

/// Count something scripts ask for that isn't done yet, and say so the first time.
pub fn undone(world: &mut World, what: String) {
    let count = world.deferred.entry(what.clone()).or_default();
    *count += 1;
    if *count == 1 {
        println!("level script: not done yet: {what}");
    }
}
