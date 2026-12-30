//! Health of things, harm done to them and what may harm them.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, Reply};
use macroquad::prelude::*;

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // On a script object (`script_object`, `script_model`…) `nodamage` and `notouch`
        // take away its `ondamage` and `ontouch` threads (gamex86.dll ScriptSlave events
        // `0x103e5ca0`, `0x103e59a0`); on anything else `nodamage` stops harm (Entity,
        // `0x104d5d40`).
        "nodamage" | "takedamage" | "notouch" => {
            let e = &mut world.ents[id];
            let script_object = e.is_script_object();
            match name {
                "nodamage" if script_object => e.on_damage.clear(),
                "nodamage" => e.no_damage = true,
                "takedamage" => e.no_damage = false,
                _ => {
                    if script_object {
                        e.on_touch.clear();
                    }
                }
            }
            done
        }
        "addrequireddamagemod" => {
            let means = text(a).to_ascii_lowercase();
            let list = &mut world.ents[id].required_means;
            if !means.is_empty() && !list.contains(&means) {
                list.push(means);
            }
            done
        }
        "allowattackfromotherscriptobjects" => {
            let keys = &mut world.ents[id].keys;
            if float(a) != 0. {
                keys.remove(crate::arena::script::acting::NO_SCRIPT_HARM);
            } else {
                keys.insert(crate::arena::script::acting::NO_SCRIPT_HARM.into(), "1".into());
            }
            done
        }
        // A blow all round it, from a script (m6's flyers as they crash).
        "doradiusdamage" => {
            let harm = crate::arena::script::quake::Harm { at: world.ents[id].origin, by: Some(id), damage: float(a), radius: float(args.get(2)), means: text(args.get(1)).to_ascii_lowercase(), flat: false };
            world.harms.push(harm);
            done
        }
        // Another effect for what is to break than its map gave it.
        "doexplosion" => {
            world.ents[id].keys.insert("doexplosion".into(), text(a));
            done
        }
        "health" => {
            world.ents[id].durability = Some(float(a));
            done
        }
        "gethealth" => Reply::Value(Value::Float(world.ents[id].durability.unwrap_or(0.))),
        "handlesdamage" => {
            world.ents[id].handles_damage = float(a) != 0.;
            done
        }
        // A trigger set off by any damage: one with no health of its own goes at the first hit.
        "triggerondamage" => {
            let e = &mut world.ents[id];
            if float(a) != 0. && e.volume.is_some() && e.durability.is_none() {
                e.durability = Some(f32::MIN_POSITIVE);
            }
            done
        }
        // `hurt <amount>` and `kill`: damage from the script itself, as m4l1a's air supply
        // running out hurts the player in growing steps and then kills them.
        "hurt" | "kill" => {
            let amount = if name == "kill" { 100_000. } else { float(a) };
            if amount > 0. {
                world.hurt_at(id, amount, None, "script", None);
            }
            done
        }
        _ => return None,
    })
}
