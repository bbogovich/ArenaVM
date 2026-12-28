//! Spawners and groups: what is spawned and what is told to everyone of a group.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, Reply};
use macroquad::prelude::*;

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, current: Option<usize>, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // What a spawner's spawns arrive with: an effect and its kind, for `displayeffect`.
        "spawneffectname" => {
            let words = args.iter().map(|v| text(Some(v))).collect::<Vec<_>>().join(" ");
            world.ents[id].keys.insert("spawneffect".into(), words);
            done
        }
        // The group keeps it, whoever of it is told and wherever that one goes after
        // (gamex86.dll `0x100bb4a0`, `0x1023d4ec`).
        "groupdeaththread" => {
            if let Some(group) = world.ents[id].key("setgroupid").filter(|g| !g.is_empty()).map(str::to_owned) {
                world.group_threads.insert(group, text(a));
            }
            done
        }
        // The same group as `setgroupid` (one handler, gamex86.dll `0x10102ca8`). Definitions
        // give -1 for no group (assumed).
        "groupnumber" => {
            let group = float(a) as i64;
            if group < 0 {
                world.ents[id].keys.remove("setgroupid");
            } else {
                world.ents[id].keys.insert("setgroupid".into(), group.to_string());
            }
            done
        }
        // The rest of the line is a command for everyone in its group (gamex86.dll
        // `0x100ed470`), itself included (assumed).
        "sendeventtogroup" => {
            let command = text(a).to_ascii_lowercase();
            // One passing it on again would never end.
            if command.is_empty() || command == "sendeventtogroup" {
                return Some(done);
            }
            for member in world.group_of(id) {
                let _ = binding.method(current, member, &command, args.get(1..).unwrap_or_default());
            }
            done
        }
        // Its whole group changes sides (gamex86.dll `0x100bc5d8`): m10l1's alarm.
        "groupactortype" => {
            for member in world.group_of(id) {
                if let Some(actor) = &mut world.ents[member].actor {
                    actor.actor_type = text(a).to_ascii_lowercase();
                }
            }
            done
        }
        // From now on this spawner gives nothing while someone stands in its spot
        // (gamex86.dll `0x1030c1dc` only sets the flag).
        "checkforspace" => {
            world.ents[id].keys.insert("checkforspace".into(), "1".into());
            done
        }
        // A spawner is told what to spawn and what to say to it on spawning.
        "modelname" | "spawntargetname" => {
            world.ents[id].keys.insert(name.to_owned(), text(a));
            done
        }
        "setspawnkeyvalue" | "setspawngroupid" | "setspawngroupdeaththread" | "setspawnmasterstatemap" => {
            let (key, value) = match name {
                "setspawnkeyvalue" => (text(a).to_ascii_lowercase(), text(args.get(1))),
                "setspawngroupid" => ("setgroupid".to_owned(), text(a)),
                "setspawngroupdeaththread" => ("groupdeaththread".to_owned(), text(a)),
                _ => ("statemap".to_owned(), text(a)),
            };
            world.ents[id].keys.insert(format!("{}{key}", crate::arena::script::acting::SPAWN_KEY), value);
            done
        }
        "spawnnow" => Reply::Value(crate::arena::script::acting::spawn_from(world, binding.assets, id).map_or(Value::Null, Value::Entity)),
        "spawnspot" => {
            world.ents[id].keys.insert("spawnspot".into(), text(a));
            done
        }
        _ => return None,
    })
}
