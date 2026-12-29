//! Entities as things in the world: finding and spawning them, showing, solidity, looks and names.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, vector, Reply};
use crate::arena::script::world::*;
use macroquad::prelude::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "getentity" => Reply::Value(world.lookup(&text(a)).map_or(Value::Null, Value::Entity)),
        // The next entity with the same name, or nothing after the last (gamex86.dll
        // `0x1022e760`; m10's door scripts walk a door's triggers with it).
        "getnextentity" => {
            let next = world.entity_arg(a).and_then(|current| {
                let name = world.ents[current].name.clone();
                world.all_named(&name).into_iter().find(|&other| other > current)
            });
            Reply::Value(next.map_or(Value::Null, Value::Entity))
        }
        "doesentityexist" => {
            let exists = match a {
                Some(Value::Entity(id)) => world.ents.get(*id).is_some_and(|e| !e.removed),
                Some(Value::Str(s)) => world.lookup(s).is_some(),
                _ => false,
            };
            Reply::Value(Value::Float(exists as i32 as f32))
        }
        "spawn" => {
            let id = world.spawn(args);
            crate::arena::script::acting::spawned(world, binding.assets, id);
            if text(a).to_ascii_lowercase().ends_with(".tik") {
                crate::arena::script::acting::spawned_by_file(world, id);
            }
            Reply::Value(Value::Entity(id))
        }
        "createcinematic" => Reply::Value(Value::Entity(world.create_cinematic(binding.assets, &text(a)))),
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
        "forcealpha" => done,
        // From origin to origin, height too (gamex86.dll `0x101eb8b4`).
        "iswithindistanceof" => {
            let near = world.entity_arg(a).is_some_and(|other| {
                let (from, to) = (world.ents[id].origin, world.ents[other].origin);
                let within = |at: Vec3| at.distance_squared(to) < float(args.get(1)).powi(2);
                // gamex86.dll (`0x101eb8b4`) measures between the origins. m5l2c has Chell come
                // within 64 of a point 68 over the floor they stand on, or the level waits for
                // ever, so the middle of a character counts too (assumed; why the original's
                // passes isn't known).
                let middle = world.ents[id].actor.as_ref().filter(|a| a.rig.is_actor()).map(|_| from + vec3(0., 0., 40.));
                within(from) || middle.is_some_and(within)
            });
            Reply::Value(Value::Float(near as i32 as f32))
        }
        "displayeffect" => {
            crate::arena::script::fx::display_effect(world, binding.assets, id, &text(a), &text(args.get(1)));
            done
        }
        "alpha" => {
            world.ents[id].alpha = Some(float(a).clamp(0., 1.));
            world.ents[id].alpha_fade = None;
            world.collision_dirty = true;
            done
        }
        "fadein" | "fade" | "fadeout" => {
            let e = &mut world.ents[id];
            let time = float(a).max(0.);
            let to = match args.get(1) {
                Some(v) => float(Some(v)).clamp(0., 1.),
                None if name == "fadein" => 1.,
                None => 0.,
            };
            e.alpha_fade = Some((e.alpha.unwrap_or(1.), to, now, time));
            done
        }
        "anim" | "animonce" => {
            world.events.push(Event::VertexClip(id, text(a), name == "anim"));
            done
        }
        // A size makes a thing with no shape of its own something the tricorder can find.
        "setsize" => {
            let (min, max) = (vector(a), vector(args.get(1)));
            world.ents[id].size = (max.cmpgt(min).all()).then_some((min, max));
            done
        }
        // How large it is drawn, on top of its definition's own scale; the box it collides
        // with stays (gamex86.dll `0x101f1ae0`). A spawner hands its size on.
        "scale" => {
            let size = float(a);
            let e = &mut world.ents[id];
            e.keys.insert("scale".into(), size.to_string());
            if let Some(actor) = &mut e.actor {
                actor.scale = actor.rig.scale * size.max(0.);
            }
            done
        }
        // What a scan says of it: its object in the gameplay database.
        "archetype" if world.ents[id].actor.as_ref().is_none_or(|a| !a.rig.is_actor()) => {
            world.ents[id].keys.insert("archetype".into(), text(a));
            done
        }
        "missionobjective" => {
            world.ents[id].keys.insert("missionobjective".into(), if float(a) != 0. { "1" } else { "0" }.into());
            done
        }
        "hide" => {
            world.ents[id].hidden = true;
            world.collision_dirty = true;
            done
        }
        "show" => {
            world.ents[id].hidden = false;
            world.collision_dirty = true;
            done
        }
        "remove" => {
            world.ents[id].removed = true;
            world.collision_dirty = true;
            done
        }
        // `ghost` leaves it hidden if it was (gamex86.dll `0x101f1650`).
        "notsolid" | "ghost" => {
            world.ents[id].solid = false;
            world.collision_dirty = true;
            done
        }
        "solid" => {
            world.ents[id].solid = true;
            world.collision_dirty = true;
            done
        }
        // A light the entity carries, hidden or not. Its colour until a script sets one is assumed.
        "lighton" | "lightoff" => {
            world.ents[id].light.on = name == "lighton";
            done
        }
        "lightradius" => {
            world.ents[id].light.radius = float(a);
            done
        }
        "lightred" | "lightgreen" | "lightblue" => {
            let channel = ["lightred", "lightgreen", "lightblue"].iter().position(|n| *n == name).unwrap_or(0);
            world.ents[id].light.color[channel] = float(a);
            done
        }
        "light" if args.len() >= 4 => {
            world.ents[id].light = Lamp { on: true, color: vec3(float(a), float(args.get(1)), float(args.get(2))), radius: float(args.get(3)) };
            done
        }
        "getmins" | "getmaxs" if world.ents[id].size.is_some() => {
            let (min, max) = world.ents[id].size.unwrap_or_default();
            Reply::Value(Value::Vector(if name == "getmins" { min } else { max }))
        }
        "getmins" | "getmaxs" => {
            let (min, max) = world.ents[id]
                .model
                .and_then(|m| world.model_bounds.get(m).copied())
                .unwrap_or((Vec3::splat(-16.), Vec3::splat(16.)));
            let origin = world.ents[id].start_origin;
            Reply::Value(Value::Vector(if name == "getmins" { min - origin } else { max - origin }))
        }
        "gettarget" => Reply::Value(Value::Str(world.ents[id].target.clone())),
        "gettargetentity" => {
            let target = world.ents[id].target.clone();
            Reply::Value(world.lookup(&target).map_or(Value::Null, Value::Entity))
        }
        // `tag length entity`: whether a line that long ahead of the tag meets the entity
        // before anything else (gamex86.dll `0x101ee52c`).
        "tracehitsentity" => {
            let Some(target) = world.entity_arg(args.get(2)) else { return Some(done) };
            let now = world.time;
            let key = (id, text(a).to_ascii_lowercase());
            let beam = world.beams.entry(key).or_insert(Beam { length: 0., target, hits: false, asked: now });
            (beam.length, beam.target, beam.asked) = (float(args.get(1)), target, now);
            Reply::Value(Value::Float(f32::from(beam.hits)))
        }
        "getmodelname" => Reply::Value(Value::Str(world.ents[id].key("model").unwrap_or_default().to_owned())),
        // Scripts compare `getTargetName()` with "$name"; the raw form has no `$`.
        "gettargetname" => Reply::Value(Value::Str(format!("${}", world.ents[id].name))),
        "getrawtargetname" => Reply::Value(Value::Str(world.ents[id].name.clone())),
        "getlastactivatingentity" => Reply::Value(world.ents[id].activator.map_or(Value::Null, Value::Entity)),
        "targetname" => {
            let new = text(a).to_ascii_lowercase();
            let old = std::mem::replace(&mut world.ents[id].name, new.clone());
            if let Some(list) = world.by_name.get_mut(&old) {
                list.retain(|&i| i != id);
            }
            world.by_name.entry(new).or_default().push(id);
            done
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::ent;
    use crate::arena::script::world::tests::{world};

    #[test]
    fn removing_a_door_by_name_takes_every_leaf_of_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let leaves = [7, 113].map(|model| w.add(Ent { class: "func_door".into(), model: Some(model), ..ent("doors") }));
        assert!([7, 113].iter().all(|&m| w.door(m).is_some_and(|e| e.solid && !e.removed)));
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(leaves[0]), "remove", &[]);
        assert!([7, 113].iter().all(|&m| w.door(m).is_some_and(|e| e.removed)));
        assert!(w.collision_dirty && w.door(8).is_none());
    }
}
