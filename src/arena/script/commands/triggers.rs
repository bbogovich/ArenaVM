//! What runs when: waits, threads, triggers and their hooks, doors and locks, and puzzles.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, Reply, Wake};
use crate::arena::script::world::*;
use macroquad::prelude::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, current: Option<usize>, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "waitfor" => match world.entity_arg(a) {
            Some(id) => Reply::Wait(Wake::Entity(id)),
            None => done,
        },
        "waitfordialog" => match world.entity_arg(a) {
            Some(id) => Reply::Wait(Wake::Dialog(id)),
            None => Reply::Wait(Wake::Condition("dialog".into())),
        },
        // The player appears once the level's first frame has run, so a thread the player's
        // start runs (Enterprise decks' `justLoadedDeckThread`) sees what `main` set up.
        "waitforplayer" => Reply::Wait(Wake::Condition("player".into())),
        "skipthread" => {
            let thread = text(a);
            world.skip_thread = if thread.is_empty() || thread.eq_ignore_ascii_case("null") { String::new() } else { thread };
            done
        }
        "trigger" | "triggerentity" => {
            match a {
                Some(Value::Entity(id)) => world.fire(*id),
                other => {
                    for id in world.all_named(&text(other)) {
                        world.fire(id);
                    }
                }
            }
            done
        }
        "runthreadnamed" => {
            world.start_threads.push((text(a), current));
            done
        }
        "waitforanimation" => crate::arena::script::acting::clip_wait(world, binding.assets, a, &text(args.get(1))),
        "waitdialoglength" => Reply::Wait(Wake::Time(f32::INFINITY.min(world.time + float(a)))),
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "setendthread" => {
            world.ents[id].on_end = text(a);
            done
        }
        // Kept under the names the map's own keys use, so placed puzzles read the same.
        "becomemodbarinskill" | "puzzleobject_itemtouse" | "puzzleobject_timetouse" | "puzzleobject_solvedthread" | "puzzleobject_itemusedthread"
        | "puzzleobject_canceledthread" | "puzzleobject_failedthread" | "puzzleobject_timerhudname" => {
            let e = &mut world.ents[id];
            e.keys.retain(|k, _| !k.eq_ignore_ascii_case(name));
            e.keys.insert(name.to_owned(), text(a));
            done
        }
        "puzzleobject_deactivate" | "puzzleobject_activate" | "puzzleobject_reset" => {
            world.ents[id].keys.insert("puzzle_done".into(), if name == "puzzleobject_deactivate" { "1".into() } else { "0".into() });
            done
        }
        // A minigame's own end: solved runs the solved thread, failed and canceled theirs.
        "puzzleobject_solved" | "puzzleobject_failed" | "puzzleobject_canceled" => {
            let key = format!("{name}thread");
            let thread = world.ents[id].key(&key).unwrap_or_default().to_owned();
            // Lost or given up, it can be tried again (assumed: most levels' threads reset it).
            let state = if name == "puzzleobject_solved" { "1" } else { "0" };
            world.ents[id].keys.insert("puzzle_done".into(), state.into());
            if world.puzzle.is_some_and(|(p, _)| p == id) {
                world.puzzle = None;
            }
            world.start_thread(&thread, Some(id));
            done
        }
        "ondamage" => {
            world.ents[id].keys.remove(crate::arena::script::acting::WENT_OFF);
            world.ents[id].on_damage = text(a);
            done
        }
        "triggerable" => {
            world.ents[id].triggerable = true;
            done
        }
        "nottriggerable" => {
            world.ents[id].triggerable = false;
            done
        }
        // Players and characters touch triggers without being told; that one told not to
        // stops isn't done (only m11l3b's boss is).
        "touchtriggers" => {
            world.ents[id].touches_triggers = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "requiredentity" => {
            world.ents[id].require(&text(a));
            done
        }
        "thread" => {
            world.ents[id].thread = text(a);
            done
        }
        // What using it asks for (gamex86.dll `0x10322868`; see `keys.rs`).
        "key" => {
            world.ents[id].keys.insert(crate::arena::script::keys::KEY.to_owned(), text(a));
            done
        }
        "onuse" => {
            world.ents[id].on_use = text(a);
            done
        }
        "nouse" => {
            world.ents[id].on_use.clear();
            done
        }
        "ontouch" => {
            world.ents[id].on_touch = text(a);
            done
        }
        "ontrigger" => {
            world.ents[id].thread = text(a);
            done
        }
        "lock" | "unlock" if world.vehicle.as_ref().is_some_and(|v| v.ent == id) => {
            if let Some(v) = &mut world.vehicle {
                v.locked = name == "lock";
            }
            done
        }
        // `wait` on a trigger is the time between triggerings; on a door, how long it stays
        // open, -1 for good (gamex86.dll Door `0x10322a78`; m2's turbolift panels and the
        // crew quarters' doors). `noise` on a door is the sound it makes when used.
        "wait" if world.ents[id].volume.is_some() => {
            world.ents[id].delay = float(a).max(0.);
            done
        }
        "wait" | "noise" | "sound_locked" if world.ents[id].model.is_some() => {
            let model = world.ents[id].model.unwrap_or_default();
            world.events.push(if name == "wait" { Event::DoorWait(model, float(a)) } else { Event::DoorNoise(model, text(a).trim().to_owned()) });
            done
        }
        "lock" | "unlock" | "open" | "close" => {
            if let Some(model) = world.ents[id].model {
                world.events.push(match name {
                    "lock" => Event::LockDoor(model, true),
                    "unlock" => Event::LockDoor(model, false),
                    "open" => Event::OpenDoor(model),
                    _ => Event::CloseDoor(model),
                });
            }
            done
        }
        "trigger" => {
            world.fire(id);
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
    use crate::arena::script::world::tests::{ent, world};

    #[test]
    fn a_puzzle_with_no_time_waits_for_its_own_screen_unless_holding_solves_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = World { plays_puzzles: true, ..World::default() };
        let keys = [("puzzleobject_itemtouse", "Tricorder"), ("puzzleobject_itemusedthread", "used"), ("puzzleobject_canceledthread", "lost"), ("puzzleobject_solvedthread", "won")];
        let puzzle = Ent { class: "puzzle_object".into(), keys: keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() };
        let id = w.add(puzzle);
        w.tick_puzzle(5., Vec3::ZERO, true, true, None);
        assert!(w.puzzle.is_none() && !w.puzzle_open(id));
        assert_eq!(w.start_threads.last().map(|t| t.0.as_str()), Some("used"));
        // Holding on does nothing more; giving up lets it be tried again.
        w.tick_puzzle(5., Vec3::ZERO, false, true, None);
        assert_eq!(w.start_threads.len(), 1);
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "puzzleobject_canceled", &[]);
        assert!(w.puzzle_open(id));
        // On a skill it is made easier in, holding is all it takes too.
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "becomemodbarinskill", &[Value::Float(0.)]);
        for (skill, held) in [(1., None), (0., Some(2.))] {
            w.skill = skill;
            assert_eq!(w.held_for(id), held);
        }
        w.ents[id].keys.remove("becomemodbarinskill");
        // With the setting off, holding solves it.
        w.plays_puzzles = false;
        w.tick_puzzle(1., Vec3::ZERO, true, true, None);
        w.tick_puzzle(9., Vec3::ZERO, false, true, None);
        assert_eq!(w.start_threads.last().map(|t| t.0.as_str()), Some("won"));
    }
    #[test]
    fn a_locked_vehicle_keeps_the_player_in_until_unlocked() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let turret = w.add(ent("turret"));
        w.vehicle = Some(super::super::vehicle::Vehicle { ent: turret, yaw: 180., ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(turret), "lock", &[]);
        assert!(w.vehicle.as_ref().unwrap().locked);
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(turret), "unlock", &[]);
        assert!(!w.vehicle.as_ref().unwrap().locked);
        w.leave_vehicle();
        assert!(w.vehicle.is_none());
    }
}
