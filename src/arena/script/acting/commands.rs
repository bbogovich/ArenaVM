//! What level scripts tell a character or an animated prop to do: clips, walking, facing,
//! speech and faces.
use super::CUSTOM_THREAD;
use crate::arena::actors::{Actor, Walk};
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{Reply, Wake, float, text};
use crate::arena::script::world::{Binding, Ent, Event, World};
use crate::assets::Assets;
use macroquad::prelude::*;
use std::collections::VecDeque;
use super::speaking::say;

pub(super) fn walk_to(actor: &mut Actor, assets: &mut Assets, goal: Vec3, clip: &str) {
    let clip = if clip.is_empty() { "walk" } else { clip };
    actor.play(assets, clip, true);
    actor.walk = Some(Walk { path: VecDeque::from([goal]), clip: clip.to_owned(), after: None, careful: false, faces_enemy: false, stalled: 0., failed: false });
    actor.turn = None;
}

pub fn busy(e: &Ent) -> bool {
    e.actor.as_ref().is_some_and(|a| a.walk.is_some() || a.turn.is_some())
}

/// Answer a command aimed at a character; `None` if it's not an actor's business.
pub fn command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let world = &mut *binding.world;
    let assets = &mut *binding.assets;
    let mut actor = world.ents[id].actor.take()?;
    let reply = run(world, assets, id, &mut actor, name, args);
    world.ents[id].actor = Some(actor);
    // `suicide`: the character dies where it stands, as if killed (m4l1a's barricade Attrexian,
    // whose death lets the chewer turn on the player).
    if name == "suicide" {
        if let Some(actor) = &mut world.ents[id].actor {
            actor.immortal = false;
            actor.invulnerable = false;
            let health = actor.health.max(1.);
            world.hurt_at(id, health, None, "suicide", None);
        }
        return Some(Reply::Value(Value::Float(0.)));
    }
    reply
}

pub(super) fn run(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Some(Reply::Value(Value::Float(0.)));
    let a = args.first();
    let place = |world: &World, value: Option<&Value>| -> Option<Vec3> {
        match value {
            Some(Value::Vector(v)) => Some(*v),
            other => world.entity_arg(other).map(|e| world.ents[e].origin),
        }
    };
    // Told by a script to move, turn or be quiet, it is no longer talking with the player. A
    // gesture doesn't end it: people in the Academy make them all the time.
    if matches!(name, "followpath" | "blindlyfollowpath" | "warpto" | "warp" | "headwatch" | "headwatchtarget" | "lookat" | "watch" | "resethead" | "stopdialog") || name.starts_with("turnto") || name.starts_with("walkto") || name.starts_with("runto") {
        if let Some(head) = world.ents[id].lines.as_mut().and_then(|l| l.break_off()) {
            actor.head_target = head;
        }
    }
    match name {
        "anim" | "animonce" | "animateonce" => {
            actor.walk = None;
            let clip = text(a);
            if actor.play(assets, &clip, name == "anim") {
                actor.scripted_until = world.time + actor.clip_length(assets, &clip).unwrap_or(0.);
            }
            done
        }
        // A boss's stage, which its state machine moves on (`gotonextstage`, `gotostage`).
        "getstage" => Some(Reply::Value(Value::Float(actor.brain.as_ref().map_or(1, |b| b.stage) as f32))),
        // gamex86.dll `0x10101650`, `0x101016e0`, `0x101016b0`: a level moves its boss on.
        "gotostage" | "gotonextstage" | "gotoprevstage" => {
            if let Some(brain) = &mut actor.brain {
                brain.stage = match name {
                    "gotostage" => float(a) as i32,
                    "gotonextstage" => brain.stage + 1,
                    _ => (brain.stage - 1).max(1),
                };
            }
            done
        }
        "setanim" => {
            actor.play(assets, &text(a), true);
            done
        }
        "walkto" | "runto" => {
            let clip = match args.get(1) {
                Some(c) => text(Some(c)),
                None if name == "runto" => "run".to_owned(),
                None => "walk".to_owned(),
            };
            if let Some(goal) = place(world, a) {
                walk_to(actor, assets, goal, &clip);
            } else {
                world.missing_targets += 1;
            }
            done
        }
        // A character runs a chain of nodes: `blindlyfollowpath(clip, flag, path)` or
        // `followpath(path)`. Waiting for the character waits for the end of the path.
        "blindlyfollowpath" | "followpath" if name != "followpath" || !world.ents[id].on_rails() => {
            let (clip, path) = match name {
                "blindlyfollowpath" => (text(a), args.get(2)),
                _ => (String::new(), a),
            };
            match world.entity_arg(path) {
                Some(first) => {
                    let nodes = world.chain_nodes(first).into_iter().map(|n| n.origin).collect::<VecDeque<_>>();
                    let clip = if clip.is_empty() { "walk".to_owned() } else { clip };
                    actor.play(assets, &clip, true);
                    actor.walk = Some(Walk { path: nodes, clip, after: None, careful: false, faces_enemy: false, stalled: 0., failed: false });
                }
                None if matches!(path, Some(Value::Entity(_) | Value::Str(_))) => world.missing_targets += 1,
                None => {}
            }
            done
        }
        "warpto" | "warp" => {
            if let Some(goal) = place(world, a) {
                world.ents[id].origin = goal;
                actor.walk = None;
            }
            // It takes the node's direction too, even one the map gave none (gamex86.dll
            // `0x100d2604`).
            if let Some(node) = world.entity_arg(a).filter(|node| world.ents[*node].class == "info_pathnode") {
                let ahead = crate::arena::script::world::map_angles(&world.ents[node].keys) * Vec3::X;
                actor.facing = ahead.y.atan2(ahead.x).to_degrees();
                actor.turn = None;
                world.ents[id].rotation = Quat::from_rotation_z(actor.facing.to_radians());
            }
            done
        }
        "turntowardsentity" | "lookat" if name == "turntowardsentity" => {
            if let Some(goal) = place(world, a) {
                let d = goal - world.ents[id].origin;
                actor.turn = Some(d.y.atan2(d.x).to_degrees());
            }
            done
        }
        "turntowardsplayer" => {
            let d = world.ents[world.player].origin - world.ents[id].origin;
            actor.turn = Some(d.y.atan2(d.x).to_degrees());
            done
        }
        "turntoangle" => {
            actor.turn = Some(float(a));
            done
        }
        "headwatch" | "headwatchtarget" | "lookat" | "watch" => {
            actor.head_target = world.entity_arg(a);
            done
        }
        "resethead" => {
            actor.head_target = None;
            done
        }
        "morph" => {
            actor.morph(&text(a), args.get(1).map(|v| float(Some(v)) / 100.));
            done
        }
        "unmorph" => {
            actor.unmorph(&text(a));
            done
        }
        "playdialog" | "simpleplaydialog" => {
            say(world, assets, id, Some(actor), &text(a));
            done
        }
        "stopdialog" => {
            actor.speak(None);
            world.ents[id].speaking_until = 0.;
            world.ents[id].remark_until = 0.;
            world.events.push(Event::StopVoices);
            done
        }
        "followrange" => {
            if let Some(brain) = &mut actor.brain {
                brain.follow_range.0 = float(a);
            }
            done
        }
        "followrangemin" => {
            if let Some(brain) = &mut actor.brain {
                brain.follow_range.1 = float(a);
            }
            done
        }
        "followcombatrange" | "followcombatrangemin" => {
            if let Some(brain) = &mut actor.brain {
                if name == "followcombatrange" {
                    brain.follow_combat_range.0 = float(a);
                } else {
                    brain.follow_combat_range.1 = float(a);
                }
            }
            done
        }
        "setactivationdelay" => {
            if let Some(brain) = &mut actor.brain {
                brain.activation.1 = float(a);
            }
            done
        }
        "startactivationtimer" => {
            if let Some(brain) = &mut actor.brain {
                brain.activation.0 = world.time;
            }
            done
        }
        "removeactorweapon" => {
            actor.weapon.clear();
            done
        }
        "attackplayer" => {
            if let Some(brain) = &mut actor.brain {
                brain.enemy = Some(world.player);
            }
            done
        }
        // `attack ( who [, force] )`: its enemy from now on, seen or not, until one of them dies or
        // its machine forgets it (gamex86.dll `0x100d30ec`). Without force, which no script asks
        // for, the game only draws its attention to them; that isn't done.
        "attack" => {
            let target = world.entity_arg(a).filter(|t| *t != id && !world.ents[*t].removed);
            if let (Some(target), Some(brain), true) = (target, &mut actor.brain, args.get(1).is_none_or(|v| float(Some(v)) != 0.)) {
                brain.ordered_against(target);
            }
            done
        }
        "setbehaviorpackage" => {
            if let Some(brain) = &mut actor.brain {
                brain.told_package = Some(text(a));
            }
            done
        }
        // What `CHECK_VAR` in its machine asks for (`0x100b9110`).
        "setvar" => {
            if let Some(brain) = &mut actor.brain {
                brain.words.insert(text(a).to_ascii_lowercase(), text(args.get(1)).to_ascii_lowercase());
            }
            done
        }
        "ai_on" => {
            actor.ai = true;
            done
        }
        "ai_off" => {
            actor.ai = false;
            // What it was in the middle of stops; the script takes over from here.
            if actor.walk.as_ref().is_some_and(|w| w.careful) {
                actor.walk = None;
                actor.rest(assets);
            }
            actor.torso = None;
            if let Some(brain) = &mut actor.brain {
                brain.master = None;
                brain.package = None;
            }
            done
        }
        "immortal" => {
            actor.set_flag("immortal", a.is_none_or(|v| float(Some(v)) != 0.));
            done
        }
        "nodamage" => {
            actor.invulnerable = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "takedamage" => {
            actor.invulnerable = false;
            done
        }
        // `addcustomthread ( "damaged" , thread )`: run when it is hurt; an empty name clears it
        // (gamex86.dll `0x100bd470`); `meleehit` when a swing of its own lands.
        "addcustomthread" => {
            let kind = text(a).to_ascii_lowercase();
            let thread = text(args.get(1));
            let key = format!("{CUSTOM_THREAD}{kind}");
            if thread.is_empty() {
                world.ents[id].keys.remove(&key);
            } else {
                world.ents[id].keys.insert(key, thread);
            }
            done
        }
        "pushable" => {
            actor.pushable = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "health" => {
            actor.health = float(a);
            actor.max_health = actor.max_health.max(actor.health);
            done
        }
        "gethealth" => Some(Reply::Value(Value::Float(actor.health))),
        "settendency" => {
            actor.tendencies.insert(text(a).to_ascii_lowercase(), args.get(1).map_or(1., |v| float(Some(v))));
            done
        }
        "giveactorweapon" => {
            actor.weapons.push(text(a));
            done
        }
        "ai_think" => done,
        "useactorweapon" => {
            actor.weapon = text(a).to_ascii_lowercase();
            done
        }
        "actortype" => {
            actor.actor_type = text(a).to_ascii_lowercase();
            done
        }
        "statemap" => {
            actor.statemap = text(a).replace('\\', "/").to_ascii_lowercase();
            done
        }
        // `setactorflag`, `disable`, `cripple`, `setturretmode`, `flags "+notarget"`...
        other => {
            let words: Vec<String> = args.iter().map(|v| text(Some(v))).collect();
            if actor.flag_command(other, &words) { done } else { None }
        }
    }
}

/// How long a script should wait for a clip to play out.
pub fn clip_wait(world: &World, assets: &mut Assets, value: Option<&Value>, clip: &str) -> Reply {
    let Some(id) = world.entity_arg(value) else { return Reply::Value(Value::Float(0.)) };
    let Some(actor) = &world.ents[id].actor else { return Reply::Value(Value::Float(0.)) };
    let name = clip.to_ascii_lowercase();
    let remaining = match &actor.body {
        Some(track) if track.name == name => track.animation.duration() - track.time.min(track.animation.duration()),
        _ => actor.clip_length(assets, &name).unwrap_or(0.),
    };
    Reply::Wait(Wake::Time(world.time + remaining))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::run;
    use super::super::testing::*;

    #[test]
    fn a_scripted_walk_ends_at_its_goal_and_waiters_are_released() {
        let (mut world, mut assets) = world();
        let id = cast(&mut world, &mut assets, &[("idle", 10), ("walk", 10)], "", None);
        let goal = vec3(100., 0., 0.);
        let mut actor = world.ents[id].actor.take().unwrap();
        walk_to(&mut actor, &mut assets, goal, "walk");
        world.ents[id].actor = Some(actor);
        assert!(world.busy(id), "scripts wait on a walker");
        run(&mut world, &mut assets, None, 5.);
        assert!(!world.busy(id));
        assert!(world.ents[id].origin.distance(goal) < 8., "{:?}", world.ents[id].origin);
        assert_eq!(world.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "idle", "rests on arrival");
    }

    #[test]
    fn a_script_sets_a_doors_stay_open_time_and_use_sound() {
        let (mut world, mut assets) = world();
        let door = world.add_named(Ent { name: "door".into(), class: "func_door".into(), model: Some(3), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(door), "wait", &[Value::Float(-1.)]);
        let _ = binding.command(None, Some(door), "noise", &[Value::Str("sound/doors/door_locked.wav".into())]);
        assert!(world.events.iter().any(|e| matches!(e, Event::DoorWait(3, w) if *w == -1.)));
        assert!(world.events.iter().any(|e| matches!(e, Event::DoorNoise(3, n) if n.ends_with("door_locked.wav"))));
    }

    #[test]
    fn get_next_entity_walks_the_entities_of_one_name() {
        let (mut world, mut assets) = world();
        let a = world.add_named(Ent { name: "door1open".into(), class: "trigger_use".into(), ..Default::default() });
        let _other = world.add_named(Ent { name: "door2open".into(), class: "trigger_use".into(), ..Default::default() });
        let b = world.add_named(Ent { name: "door1open".into(), class: "trigger_use".into(), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let next = |binding: &mut Binding<'_>, e: usize| Some(binding.command(None, None, "getnextentity", &[Value::Entity(e)]));
        assert!(matches!(next(&mut binding, a), Some(Reply::Value(Value::Entity(x))) if x == b));
        assert!(matches!(next(&mut binding, b), Some(Reply::Value(Value::Null))));
    }

    #[test]
    fn a_script_holds_a_body_on_one_frame_of_a_clip() {
        let (mut world, mut assets) = world();
        let actor = Actor::new(Rc::new(Rig::fixture(&[("idle", 4), ("death", 40)])), 1.);
        let id = world.add_named(Ent { name: "boss".into(), actor: Some(Box::new(actor)), ..Default::default() });
        let _ = Binding { world: &mut world, assets: &mut assets }.command(None, Some(id), "setframe", &[Value::Float(20.), Value::Str("death".into())]);
        let actor = world.ents[id].actor.as_mut().expect("still there");
        actor.advance(1.);
        let track = actor.body.as_ref().expect("in a clip");
        assert_eq!(track.name, "death");
        assert!((track.time - 20. * track.animation.frame_time).abs() < 1e-4 && actor.held());
    }

    #[test]
    fn the_player_is_turned_by_so_much_and_a_class_is_killed_but_for_one() {
        let (mut w, mut assets) = world();
        let (a, b) = (cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None), cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None));
        w.arsenal.forward = Vec3::Y;
        let player = w.player;
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let Reply::Value(Value::Vector(angles)) = binding.command(None, Some(player), "getangles", &[]) else { panic!("no angles") };
        assert!((angles.y - 90.).abs() < 0.01);
        binding.command(None, Some(player), "turn", &[Value::Float(-90.), Value::Float(0.)]);
        binding.command(None, None, "killclass", &[Value::Str("Actor".into()), Value::Entity(b)]);
        let (pitch, yaw) = w.player_turn.unwrap();
        assert!(pitch.abs() < 0.01 && yaw.abs() < 0.01, "{pitch} {yaw}");
        let health = |id: usize| w.ents[id].actor.as_ref().unwrap().health;
        assert!(health(a) <= 0. && health(b) > 0.);
    }

    #[test]
    fn rotate_to_entity_turns_at_its_speed_until_it_faces_the_target() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n Behavior RotateToEntity ( 15 , \"idle\" , \"player\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
        w.ents[0].origin = vec3(0., 500., 0.);
        // A quarter turn at 15 (90 degrees a second here) takes about a second, not 15.
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!(master_state(&w, id), "START", "still turning");
        run(&mut w, &mut assets, Some(&open), 1.5);
        assert_eq!(master_state(&w, id), "DONE");
        let facing = w.ents[id].actor.as_ref().unwrap().facing;
        assert!((facing - 90.).abs() < 1.5, "{facing}");
    }

    #[test]
    fn a_side_is_clear_with_room_and_floor_there() {
        // A wall 40 units to its left; floor everywhere.
        let solid = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.)), (vec3(-100., 40., 0.), vec3(100., 60., 200.))]);
        let machine = |cond: &str| format!("state START\n{{\n states\n {{\n YES : {cond}\n }}\n}}\nstate YES\n{{\n states\n {{\n }}\n}}\n");
        let clear = |cond: &str| {
            let (mut w, mut assets) = world();
            let m = machine(cond);
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(Box::leak(m.into_boxed_str())));
            w.ents[0].origin = vec3(-1000., 0., 0.);
            run(&mut w, &mut assets, Some(&solid), 0.3);
            master_state(&w, id) == "YES"
        };
        assert!(!clear("LEFT_CLEAR ( 64 )"), "the wall");
        assert!(clear("RIGHT_CLEAR ( 64 )"));
        assert!(clear("REAR_CLEAR ( 64 )"));
    }

    #[test]
    fn a_watch_told_to_ends_with_its_clip() {
        let open = Solid::fixture(&[]);
        let state = |once: u8| {
            let machine = format!("state START\n{{\n behavior WatchEntity ( 100 , 20 , \"wave\" , {once} , \"wave\" )\n states\n {{\n OVER : BEHAVIOR_SUCCESS\n }}\n}}\nstate OVER\n{{\n states\n {{\n }}\n}}\n");
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("wave", 8)], "enemy", Some(&machine));
            w.ents[0].origin = vec3(500., 0., 0.);
            run(&mut w, &mut assets, Some(&open), 4.);
            master_state(&w, id)
        };
        assert_eq!(state(1), "OVER");
        assert_eq!(state(0), "START", "without it, its time counts");
    }

    #[test]
    fn scripts_can_ask_whether_a_character_is_alive() {
        let (mut w, mut assets) = world();
        let cast = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let actor = w.ents[cast].actor.take();
        let id = w.add_named(Ent { name: "patrol6".into(), actor, ..Default::default() });
        let alive = |w: &mut World, assets: &mut Assets, name: &str| {
            let reply = Binding { world: w, assets }.command(None, None, "isactoralive", &[Value::Str(name.into())]);
            matches!(reply, Reply::Value(Value::Float(yes)) if yes == 1.)
        };
        assert!(alive(&mut w, &mut assets, "Patrol6"));
        assert!(!alive(&mut w, &mut assets, "patrol7"), "never there");
        w.ents[id].actor.as_mut().unwrap().health = 0.;
        assert!(!alive(&mut w, &mut assets, "patrol6"));
    }

    #[test]
    fn a_kind_of_character_is_removed_by_its_definitions_name() {
        let (mut w, mut assets) = world();
        let ids = ["crab", "crab", "lurker"].map(|kind| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            w.ents[id].actor.as_mut().unwrap().type_name = kind.into();
            id
        });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, None, "removeactorsnamed", &[Value::Str("Crab".into())]);
        assert_eq!(ids.map(|id| w.ents[id].removed), [true, true, false]);
    }

    #[test]
    fn a_character_with_ai_off_keeps_the_clip_a_script_gave_it() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("sit", 4)], "friend", Some(machine));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        command(&mut binding, id, "ai_off", &[]);
        command(&mut binding, id, "anim", &[Value::Str("sit".into())]);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "sit");
    }

    #[test]
    fn a_machine_taken_up_again_goes_where_its_ai_off_state_sends_it() {
        // The Klingon boss rig's: START adds armour, and must do so only once.
        let machine = "state START\n{\n entrycommands\n {\n addtomyarmor 250\n }\n states\n {\n AUTO : default\n }\n}\n\
            state AI_OFF\n{\n states\n {\n STAGE_4 : STAGE ( 4 )\n AUTO : IN_AI_MODE\n }\n}\n\
            state AUTO\n{\n states\n {\n }\n}\nstate STAGE_4\n{\n states\n {\n }\n}\n";
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        w.ents[id].actor.as_mut().unwrap().guard = Some(crate::arena::actors::Guard { amount: 0., up: true, multiplier: 0., cover: None, open_to: Vec::new() });
        let armour = |w: &World| w.ents[id].actor.as_ref().unwrap().guard.as_ref().unwrap().amount;
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!((master_state(&w, id).as_str(), armour(&w)), ("AUTO", 250.));
        for (stage, expect) in [(1, "AUTO"), (4, "STAGE_4")] {
            w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().stage = stage;
            let mut binding = Binding { world: &mut w, assets: &mut assets };
            command(&mut binding, id, "ai_off", &[]);
            command(&mut binding, id, "ai_on", &[]);
            run(&mut w, &mut assets, Some(&open), 0.5);
            assert_eq!((master_state(&w, id).as_str(), armour(&w)), (expect, 250.));
        }
    }

    #[test]
    fn a_script_clip_holds_off_a_working_machine_until_it_has_played() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("wave", 40)], "friend", Some(machine));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        command(&mut binding, id, "anim", &[Value::Str("wave".into())]);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "wave", "1 s into a 2 s clip");
        run(&mut w, &mut assets, Some(&open), 1.5);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "idle", "the machine resumes");
    }

    #[test]
    fn a_script_sets_death_threads_and_the_last_of_a_group_runs_the_groups() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let b = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        w.ents[a].name = "a".into();
        w.ents[b].name = "b".into();
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        for id in [a, b] {
            binding.command(None, Some(id), "setgroupid", &[Value::Float(123.)]);
            binding.command(None, Some(id), "groupdeaththread", &[Value::Str("allGone".into())]);
        }
        binding.command(None, Some(a), "killthread", &[Value::Str("aDied".into())]);
        w.hurt(a, 500., Some(0));
        assert_eq!(w.take_threads(), [("aDied".to_owned(), Some(a))], "one left alive: no group thread");
        w.hurt(a, 500., Some(0));
        assert!(w.take_threads().is_empty(), "the dead don't die twice");
        w.hurt(b, 500., Some(0));
        assert_eq!(w.take_threads(), [("allGone".to_owned(), Some(b))]);
    }

    #[test]
    fn a_death_thread_named_too_late_runs_once() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let early = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let heard = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let living = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let name = |w: &mut World, assets: &mut Assets, id: usize, thread: &str| {
            Binding { world: w, assets }.command(None, Some(id), "killthread", &[Value::Str(thread.into())]);
            w.take_threads()
        };
        // Killed before the script names its thread, as one shot on beaming in does.
        w.hurt(early, 500., Some(0));
        assert!(w.take_threads().is_empty());
        assert!(name(&mut w, &mut assets, early, "").is_empty(), "naming none is nothing to run");
        assert_eq!(name(&mut w, &mut assets, early, "counted"), [("counted".to_owned(), Some(early))]);
        assert!(name(&mut w, &mut assets, early, "counted").is_empty(), "once");
        assert!(name(&mut w, &mut assets, early, "another").is_empty(), "it has had its thread");
        // One whose thread ran as it died has no second.
        assert!(name(&mut w, &mut assets, heard, "first").is_empty(), "alive: kept for later");
        w.hurt(heard, 500., Some(0));
        assert_eq!(w.take_threads(), [("first".to_owned(), Some(heard))]);
        assert!(name(&mut w, &mut assets, heard, "first").is_empty());
        assert!(name(&mut w, &mut assets, heard, "second").is_empty());
        // The living are only told.
        assert!(name(&mut w, &mut assets, living, "later").is_empty());
    }

    #[test]
    fn a_group_s_thread_stays_with_the_group() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let b = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        // Both leave a group that had a thread for another, whose thread only one is told.
        for id in [a, b] {
            binding.command(None, Some(id), "setgroupid", &[Value::Float(999.)]);
            binding.command(None, Some(id), "groupdeaththread", &[Value::Str("oldGroup".into())]);
            binding.command(None, Some(id), "setgroupid", &[Value::Float(123.)]);
        }
        binding.command(None, Some(a), "groupdeaththread", &[Value::Str("allGone".into())]);
        w.hurt(a, 500., Some(0));
        // Its body is gone by the time the other falls.
        w.ents[a].removed = true;
        w.ents[a].actor = None;
        assert!(w.take_threads().is_empty());
        w.hurt(b, 500., Some(0));
        assert_eq!(w.take_threads(), [("allGone".to_owned(), Some(b))]);
    }

    #[test]
    fn a_group_order_reaches_its_group_and_no_one_else() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let ids = [1., 1., 2., -1.].map(|group| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            w.ents[id].name = format!("e{id}");
            let mut binding = Binding { world: &mut w, assets: &mut assets };
            binding.command(None, Some(id), "groupnumber", &[Value::Float(group)]);
            id
        });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[0]), "sendeventtogroup", &[Value::Str("hide".into())]);
        assert_eq!(ids.map(|id| w.ents[id].hidden), [true, true, false, false]);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[3]), "sendeventtogroup", &[Value::Str("hide".into())]);
        assert_eq!(ids.map(|id| w.ents[id].hidden), [true, true, false, true], "one with no group is alone");
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[1]), "groupactortype", &[Value::Str("Friend".into())]);
        assert_eq!(ids.map(|id| w.ents[id].actor.as_ref().unwrap().actor_type.clone()), ["friend", "friend", "enemy", "enemy"]);
    }

    #[test]
    fn a_command_to_a_shared_name_reaches_the_whole_group() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = w.add_named(Ent { name: "pipes".into(), ..Default::default() });
        let b = w.add_named(Ent { name: "pipes".into(), ..Default::default() });
        let other = w.add_named(Ent { name: "else".into(), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(a), "alpha", &[Value::Float(0.)]);
        assert_eq!(w.ents[a].alpha, Some(0.));
        assert_eq!(w.ents[b].alpha, Some(0.), "the rest of the group too");
        assert_eq!(w.ents[other].alpha, None);
    }

    #[test]
    fn a_script_fade_hides_a_thing_once_it_has_gone() {
        let mut w = World::default();
        w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let id = w.add_named(Ent { map_index: Some(1), name: "wall".into(), alpha: Some(1.), alpha_fade: Some((1., 0., 0., 2.)), ..Default::default() });
        let shown = |w: &World| w.transforms(&|_| Vec3::ZERO).iter().any(|t| t.0 == crate::arena::script::world::PLACED_BASE + id);
        assert!(shown(&w));
        w.tick(1., Vec3::ZERO, false);
        assert!(shown(&w), "half way");
        w.tick(1.5, Vec3::ZERO, false);
        assert!(!shown(&w), "gone");
    }

    const STAGED: &str = "state START\n{\n states\n {\n SECOND : STAGE ( 2 )\n }\n}\nstate SECOND\n{\n states\n {\n }\n}\n";

    #[test]
    fn a_boss_starts_at_stage_one_and_a_level_moves_it_on() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(STAGED));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let stage = |b: &mut Binding<'_>| match b.command(None, Some(id), "getstage", &[]) {
            Reply::Value(Value::Float(n)) => n,
            _ => panic!("no stage"),
        };
        assert_eq!(stage(&mut binding), 1.);
        binding.command(None, Some(id), "gotonextstage", &[]);
        assert_eq!(stage(&mut binding), 2.);
        binding.command(None, Some(id), "gotostage", &[Value::Float(4.)]);
        assert_eq!(stage(&mut binding), 4.);
        for _ in 0..6 {
            binding.command(None, Some(id), "gotoprevstage", &[]);
        }
        assert_eq!(stage(&mut binding), 1., "never below the first");
    }

    #[test]
    fn a_teleport_goes_to_a_named_place_or_beside_the_player() {
        for (behavior, near) in [
            ("AnimatedTeleportToPosition ( \"spot\" , 2 , \"gone\" , \"back\" )", false),
            ("AnimatedTeleportToPlayer ( \"gone\" , \"back\" )", true),
            ("TeleportToPlayer", true),
        ] {
            let map = format!("state START\n{{\n behavior {behavior}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\n");
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("gone", 4), ("back", 4)], "enemy", Some(&map));
            w.ents[id].origin = vec3(900., 0., 0.);
            for (name, y) in [("spot1", 400.), ("spot2", 500.)] {
                w.add_named(Ent { name: name.into(), class: "info_pathnode".into(), origin: vec3(0., y, 0.), ..Default::default() });
            }
            for _ in 0..80 {
                w.time += 0.05;
                tick(&mut w, &mut assets, None, Vec3::ZERO, 0.05);
            }
            let at = w.ents[id].origin;
            if near {
                assert!((at.distance(w.ents[w.player].origin) - 75.).abs() < 1., "{behavior}: {at:?}");
            } else {
                assert!(at.x == 0. && (at.y == 400. || at.y == 500.), "{behavior}: {at:?}");
            }
            let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
            assert!(brain.master.as_ref().is_some_and(|l| l.map.states[l.state].name.eq_ignore_ascii_case("done")), "{behavior}: not done");
        }
    }

    /// m9l2's boss folds up for its scan, then goes back to its own machine by itself.
    #[test]
    fn a_script_sets_a_characters_machine_aside_for_a_package() {
        let (mut w, mut assets) = world();
        let master = "state START\n{\n states\n {\n FIGHT : default\n }\n}\nstate FIGHT\n{\n entrycommands\n {\n usebehaviorpackage ( \"fight\" )\n }\n}\nstate SCRIPTED\n{\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(master));
        let mut none = |_: &str| None;
        w.library.insert("fight.st", StateMap::parse(&expand("state START\n{\n}\n", &mut none, 0)));
        w.library.insert("scan.st", StateMap::parse(&expand("state START\n{\n time ( 1 )\n states\n {\n OVER : TIME_DONE\n }\n exitcommands\n {\n setmasterstate \"FIGHT\"\n }\n}\nstate OVER\n{\n}\n", &mut none, 0)));
        w.library.packages = Some([("fight".to_owned(), "fight.st".to_owned()), ("scan".to_owned(), "scan.st".to_owned())].into());
        let solid = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(master_state(&w, id), "FIGHT");
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "setbehaviorpackage", &[Value::Str("scan".into())]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(master_state(&w, id), "SCRIPTED");
        run(&mut w, &mut assets, Some(&solid), 1.);
        assert_eq!(master_state(&w, id), "FIGHT");
    }

    #[test]
    fn a_variable_holds_the_word_it_was_set_to() {
        let machine = "state START\n{\n states\n {\n WRONG : CHECK_VAR ( \"pulled\" , \"true\" )\n SET : default\n }\n}\nstate SET\n{\n entrycommands\n {\n setvar ( \"pulled\" , \"true\" )\n }\n states\n {\n RIGHT : CHECK_VAR ( \"Pulled\" , \"true\" )\n }\n}\nstate RIGHT\n{\n states\n {\n }\n}\nstate WRONG\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.);
        assert_eq!(master_state(&w, id), "RIGHT");
    }

    #[test]
    fn a_script_sets_one_character_on_another() {
        let machine = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY CHECK_VAR ( \"manual_state\" , \"combat\" )\n }\n}\nstate FIGHT\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
        let thing = w.add_named(Ent { name: "crate".into(), class: "trigger_once".into(), model: Some(0), durability: Some(5.), ..Default::default() });
        w.model_bounds = std::sync::Arc::new(vec![(vec3(8990., -10., 0.), vec3(9010., 10., 20.))]);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(id), "attack", &[Value::Entity(thing)]);
        binding.command(None, Some(id), "setvar", &[Value::Str("manual_state".into()), Value::Str("combat".into())]);
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.);
        assert_eq!(master_state(&w, id), "FIGHT");
        assert_eq!(w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy, Some(thing), "kept, however far and unseen");
        assert_eq!(w.stance(thing) + super::super::brain::HEIGHT, vec3(9000., 0., 10.));
    }
}
