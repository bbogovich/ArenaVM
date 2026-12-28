//! What a character says aloud, and the mouth that goes with it.
use crate::arena::actors::{Actor, parse_lip};
use crate::arena::script::talk;
use crate::arena::script::world::{Event, World, sound_length, sound_path};
use crate::assets::Assets;

/// A spoken line: the sound, how long the speaker is busy, and the mouth to go with it.
pub(in crate::arena::script) fn say(world: &mut World, assets: &mut Assets, id: usize, actor: Option<&mut Actor>, line: &str) {
    // A line may go by the name `alias` gave it.
    let path = sound_path(&talk::path_of(world, id, line).unwrap_or_else(|| line.to_owned()));
    world.ents[id].speaking_until = world.time + line_length(assets, &path);
    let origin = world.ents[id].origin;
    world.events.push(Event::Dialog(path.clone(), origin));
    if let Some(actor) = actor {
        mouth(assets, actor, &path);
    }
}

/// A remark of a character's own, called out from where it stands: no script waits for it, and
/// it is heard from there, not as a line of the story.
pub(in crate::arena::script) fn call_out(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, line: &str) {
    let path = sound_path(line);
    world.ents[id].remark_until = world.time + line_length(assets, &path);
    let origin = world.ents[id].origin;
    world.events.push(Event::Sound(path.clone(), origin));
    mouth(assets, actor, &path);
}

fn line_length(assets: &mut Assets, path: &str) -> f32 {
    assets.read(path).ok().and_then(|b| sound_length(&b)).unwrap_or(2.)
}

/// The mouth's movements for a sound, from the file beside it.
fn mouth(assets: &mut Assets, actor: &mut Actor, path: &str) {
    let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
    let lip = format!("{stem}.lip");
    let found = assets.contains(&lip).then(|| assets.read(&lip).ok()).flatten();
    actor.speak(found.map(|b| parse_lip(&String::from_utf8_lossy(&b))));
}

/// A line from something with no face, such as a computer or the player.
pub fn say_from(world: &mut World, assets: &mut Assets, id: usize, line: &str) {
    say(world, assets, id, None, line);
}
