//! Sounds, music and dialogue.

use super::Binding;
use crate::assets::Assets;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{text, Reply};
use crate::arena::script::world::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // The level's soundtrack was chosen when it loaded; these pick a mood within it.
        "music" | "forcemusic" => {
            world.events.push(Event::Music(text(a).to_ascii_lowercase()));
            done
        }
        "soundtrack" => done,
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    let now = world.time;
    Some(match name {
        "killalldialog" => {
            for e in &mut world.ents {
                if let Some(actor) = &mut e.actor {
                    actor.speak(None);
                }
                e.speaking_until = 0.;
                e.remark_until = 0.;
            }
            world.events.push(Event::StopVoices);
            done
        }
        "branchdialog" => {
            let name = text(a);
            match find_branch(binding.assets, &name) {
                Some(branch) => world.branch = Some(branch),
                None => println!("Branch dialog {name} isn't in the data"),
            }
            done
        }
        "simpleplaydialog" => {
            crate::arena::script::acting::say_from(world, binding.assets, id, &text(a));
            done
        }
        "playsound" => {
            let origin = world.ents[id].origin;
            world.events.push(Event::Sound(sound_path(&text(a)), origin));
            done
        }
        "loopsound" => {
            world.loops.insert(id, sound_path(&text(a)));
            done
        }
        // A one-shot sound can't be stopped once queued; `stopsound` ends a loop, as a lift's.
        "stoploopsound" | "stopsound" => {
            world.loops.remove(&id);
            done
        }
        "playdialog" => {
            let path = sound_path(&text(a));
            let length = binding.assets.read(&path).ok().and_then(|b| sound_length(&b)).unwrap_or(2.);
            world.ents[id].speaking_until = now + length;
            let origin = world.ents[id].origin;
            world.events.push(Event::Dialog(path, origin));
            done
        }
        _ => return None,
    })
}

/// A branch dialog by name, from whichever `dialog/*.blg` defines it: visits to a deck share the
/// deck's file, so the level's own name isn't enough.
fn find_branch(assets: &mut Assets, name: &str) -> Option<Branch> {
    let key = name.to_ascii_lowercase();
    let files = assets.names().filter(|n| n.starts_with("dialog/") && n.ends_with(".blg")).map(str::to_owned).collect::<Vec<_>>();
    files.into_iter().find_map(|file| {
        let text = String::from_utf8_lossy(&assets.read(&file).ok()?).into_owned();
        parse_branches(&text).remove(&key)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{ent, world};

    #[test]
    fn a_loop_lasts_until_stopped_and_target_names_carry_their_dollar() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let sparks = w.add(ent("sparks"));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(sparks), "loopsound", &[Value::Str("Sound\\Fritz.wav".into())]);
        assert_eq!(binding.world.loops.get(&sparks).map(String::as_str), Some("sound/fritz.wav"));
        let name = binding.command(None, Some(sparks), "gettargetname", &[]);
        assert!(matches!(name, Reply::Value(Value::Str(n)) if n == "$sparks"));
        binding.command(None, Some(sparks), "stopsound", &[]);
        assert!(binding.world.loops.is_empty());
    }
}
