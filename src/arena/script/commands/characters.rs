//! Characters: their health, bodies, weapons, sides and what they do.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, Reply};
use macroquad::prelude::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // What skipping the scene now runs; the scripts clear it with "Null".
        "level_ai" => {
            world.ai_held = float(a) == 0.;
            done
        }
        // `killclass class except`, `removeclass class except`: only these two are asked for.
        "killclass" if text(a).eq_ignore_ascii_case("actor") => {
            let except = world.entity_arg(args.get(1));
            for id in 0..world.ents.len() {
                let e = &world.ents[id];
                let living = !e.is_script_object() && e.actor.as_ref().is_some_and(|actor| actor.rig.is_actor() && actor.health > 0.);
                if living && !e.removed && id != world.player && Some(id) != except {
                    world.hurt_at(id, 100_000., None, "script", None);
                }
            }
            done
        }
        // By its own name, without the `$` (gamex86.dll `0x10231cd0`: there, not dead, and with
        // health left).
        "isactoralive" => {
            let actor = world.lookup(&text(a)).and_then(|id| world.ents[id].actor.as_ref());
            Reply::Value(Value::Float(f32::from(actor.is_some_and(|actor| actor.health > 0.))))
        }
        // Every character of a kind, by its definition's `name` (gamex86.dll `0x1022e220`).
        // Scenes clear the level's creatures away with it.
        "removeactorsnamed" => {
            let kind = text(a);
            for e in &mut world.ents {
                if e.actor.as_ref().is_some_and(|actor| actor.type_name.eq_ignore_ascii_case(&kind)) {
                    e.removed = true;
                    world.collision_dirty = true;
                }
            }
            done
        }
        "useactorweapon" => done,
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // More health, or less, up to a most; at the most already, nothing changes, not even
        // downwards (gamex86.dll `0x102fe8c8`), so scripts set `maxhealth` one above it.
        "addhealth" => {
            let most = float(args.get(1));
            let (health, own) = if id == world.player {
                (&mut world.player_health, 100.)
            } else if let Some(actor) = &mut world.ents[id].actor {
                (&mut actor.health, actor.max_health)
            } else {
                return Some(done);
            };
            let most = if most != 0. { most } else { own };
            if *health < most {
                *health = (*health + float(a)).min(most);
            }
            done
        }
        // Puts the warning that it takes aim up, or takes it down (gamex86.dll `0x1010116b`).
        "setenemytargeted" => {
            if let Some(brain) = world.ents[id].actor.as_mut().and_then(|a| a.brain.as_mut()) {
                brain.marked = Some(float(a) != 0.);
            }
            done
        }
        "maxhealth" | "maxbosshealth" | "updatebosshealth" => {
            if let Some(actor) = &mut world.ents[id].actor {
                match name {
                    "maxhealth" => actor.max_health = float(a),
                    "maxbosshealth" => actor.boss_health = float(a),
                    _ => {
                        actor.set_flag("updatebosshealth", a.is_none() || float(a) != 0.);
                        actor.set_flag("forceupdatebosshealth", float(args.get(1)) != 0.);
                    }
                }
            }
            done
        }
        "model" if id != world.player && world.ents[id].actor.is_some() => {
            crate::arena::script::acting::change_body(world, binding.assets, id, &text(a));
            done
        }
        // How much more, or less, those looking for an enemy want this one (sentient `+0x264`).
        "sethatemodifier" => {
            world.ents[id].keys.insert(crate::arena::script::brain::HATE.into(), float(a).to_string());
            world.hate_changes += 1;
            done
        }
        "settargettype" => {
            world.ents[id].keys.insert(crate::arena::script::brain::TARGETS.into(), float(a).to_string());
            world.hate_changes += 1;
            done
        }
        // One frame of a clip, the one playing if none is named, held.
        "setframe" => {
            if let Some(actor) = &mut world.ents[id].actor {
                if args.len() > 1 {
                    actor.play(binding.assets, &text(args.get(1)), false);
                }
                actor.hold_at(float(a));
            }
            done
        }
        "setbloodmodel" | "bloodmodel" => {
            world.ents[id].keys.insert("bloodmodel".into(), text(a));
            done
        }
        // The player's model gives the sounds their body makes: pain, landing.
        "model" if id == world.player => {
            world.player_model = text(a);
            done
        }
        "useactorweapon" => {
            world.ents[id].weapon = Some(text(a));
            done
        }
        "getactiveweaponname" => {
            Reply::Value(Value::Str(world.ents[id].weapon.clone().unwrap_or_else(|| "None".into())))
        }
        // What a character's death sets off, kept as keys as the map would give them.
        "killthread" | "setgroupid" | "setnodeid" => {
            let value = if name == "setgroupid" || name == "setnodeid" { text(a).trim().parse::<f32>().map_or(text(a), |n| (n as i64).to_string()) } else { text(a) };
            // A script names a new arrival's death thread a moment after it spawns, by when a shot
            // may have killed it, and its count would then come up one short for good. So one who
            // died with none named runs the one named now, once (assumed: the original's way isn't
            // known).
            if name == "killthread" && !value.is_empty() && world.ents[id].actor.as_mut().is_some_and(|a| std::mem::take(&mut a.unheard_death)) {
                world.start_thread(&value, Some(id));
            }
            world.ents[id].keys.insert(name.to_owned(), value);
            done
        }
        // `projectileattackentity ( tiki , target [, angle , life] )`: a projectile straight at
        // the target or, given an angle, lobbed at it (gamex86.dll `0x101ddfcc`).
        "projectileattackentity" => {
            let Some(target) = world.entity_arg(args.get(1)).filter(|t| *t != id && !world.ents[*t].removed) else { return Some(done) };
            let (from, to) = (world.ents[id].origin, world.middle_of(target));
            let ahead = (to - from).normalize_or_zero();
            match args.get(2).map(|v| float(Some(v))) {
                Some(angle) => crate::arena::script::arsenal::launch_lobbed(world, binding.assets, &text(a), from, to, id, angle, args.get(3).map(|v| float(Some(v)))),
                None if ahead != Vec3::ZERO => crate::arena::script::arsenal::launch(world, binding.assets, &text(a), from, ahead, id),
                None => {}
            }
            done
        }
        _ => return None,
    })
}
