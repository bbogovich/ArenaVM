//! What characters notice and decide as each frame runs.
use super::testing::*;
use super::*;

#[test]
fn an_enemy_notices_the_player_only_when_it_can_see_them() {
    let open = Solid::fixture(&[]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
    w.ents[0].origin = vec3(500., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 1.);
    assert_eq!(master_state(&w, id), "FIGHT");
    assert_eq!(w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy, Some(0));

    let wall = Solid::fixture(&[(vec3(200., -500., -100.), vec3(220., 500., 500.))]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
    w.ents[0].origin = vec3(500., 0., 0.);
    run(&mut w, &mut assets, Some(&wall), 1.);
    assert_eq!(master_state(&w, id), "WAIT", "the wall hides the player");

    // It sees 75 degrees either side of the way it faces, and 1536 units (gamex86.dll
    // `0x10119edc`): not behind it, and not past that.
    for (at, why) in [(vec3(-500., 0., 0.), "behind it"), (vec3(100., -500., 0.), "off to the side, 79 degrees out"), (vec3(1600., 0., 0.), "too far")] {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        w.ents[0].origin = at;
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(master_state(&w, id), "WAIT", "{why}");
    }
}

#[test]
fn ranges_are_strict_and_height_bands_go_flat() {
    let open = Solid::fixture(&[]);
    let machine = |cond: &str| format!("state START\n{{\n states\n {{\n NEAR : {cond}\n }}\n}}\nstate NEAR\n{{\n states\n {{\n }}\n}}\n");
    let near = |cond: &str, player: Vec3| {
        let (mut w, mut assets) = world();
        let m = machine(cond);
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(Box::leak(m.into_boxed_str())));
        w.ents[0].origin = player;
        run(&mut w, &mut assets, Some(&open), 0.5);
        master_state(&w, id) == "NEAR"
    };
    assert!(!near("PLAYER_RANGE ( 100 )", vec3(100., 0., 0.)), "strictly nearer");
    assert!(near("PLAYER_RANGE ( 100 )", vec3(99., 0., 0.)));
    assert!(!near("PLAYER_RANGE ( 100 , 32 )", vec3(50., 0., 40.)), "above the band");
    assert!(near("PLAYER_RANGE ( 100 , 32 )", vec3(99., 0., 30.)), "within the band, measured flat");
}

#[test]
fn a_tripwire_sees_the_player_only_in_its_line_and_before_a_wall() {
    let (mut w, mut assets) = world();
    let wire = w.add_named(super::super::world::Ent { name: "wire".into(), rotation: Quat::IDENTITY, origin: vec3(0., 0., 40.), ..Default::default() });
    let wall = Solid::fixture(&[(vec3(50., -100., -100.), vec3(60., 100., 200.))]);
    let open = Solid::fixture(&[]);
    for (solid, at, seen) in [(&open, vec3(100., 0., 0.), 1.), (&open, vec3(100., 60., 0.), 0.), (&wall, vec3(100., 0., 0.), 0.), (&open, vec3(400., 0., 0.), 0.)] {
        let player = w.player;
        w.ents[player].origin = at;
        let mut ask = |w: &mut World| Binding { world: w, assets: &mut assets }.command(None, Some(wire), "tracehitsentity", &[Value::Str("tag_horizontal".into()), Value::Float(300.), Value::Entity(player)]);
        ask(&mut w);
        measure_beams(&mut w, Some(solid));
        let Reply::Value(Value::Float(hit)) = ask(&mut w) else { panic!("no answer") };
        assert_eq!(hit, seen, "player at {at}");
    }
}

#[test]
fn a_hidden_character_goes_on_thinking() {
    let open = Solid::fixture(&[]);
    let machine = "state START\n{\n states\n {\n UP : default\n }\n}\nstate UP\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
    w.ents[id].hidden = true;
    w.ents[0].origin = vec3(500., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 1.);
    assert_eq!(master_state(&w, id), "UP");
}

#[test]
fn a_chance_rolled_once_a_state_is_false_after_its_roll() {
    let open = Solid::fixture(&[]);
    let machine = "state START\n{\n states\n {\n HIT : CHANCE ( 0.05 , 1 )\n }\n}\nstate HIT\n{\n states\n {\n }\n}\n";
    let mut hits = 0;
    for _ in 0..40 {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
        w.ents[0].origin = vec3(500., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 3.);
        hits += (master_state(&w, id) == "HIT") as u32;
    }
    // Rolled every think for 3 s, a 5% chance would all but always come up; once, rarely.
    assert!(hits < 12, "{hits} of 40");
}

#[test]
fn a_friend_does_not_fight_the_player() {
    let open = Solid::fixture(&[]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(MACHINE));
    w.ents[0].origin = vec3(100., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 1.);
    assert_eq!(master_state(&w, id), "WAIT");
}

#[test]
fn one_whose_machine_changes_sides_takes_its_group_along() {
    // As mission 10's snow guards do once the player has attacked one.
    let machine = "state START\n{\n entrycommands\n {\n groupactortype \"enemy\"\n }\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    let ids = [(1, Some(machine)), (1, None), (2, None)].map(|(group, machine)| {
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "civilian", machine);
        w.ents[id].name = format!("e{id}");
        w.ents[id].keys.insert("setgroupid".into(), group.to_string());
        id
    });
    run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 0.5);
    assert_eq!(ids.map(|id| w.ents[id].actor.as_ref().unwrap().actor_type.clone()), ["enemy", "enemy", "civilian"]);
}

#[test]
fn a_state_finds_a_numbered_clip_which_moves_the_body_until_it_says() {
    use actors::rig::{ClipEvent, When};
    let floor = Solid::fixture(&[(vec3(-900., -900., -20.), vec3(900., 900., 0.))]);
    let map = "state START\n{\n legs\n {\n sidestep_left : default\n }\n states\n {\n AGAIN : ANIM_DONE\n }\n}\nstate AGAIN\n{\n legs\n {\n sidestep_left : default\n }\n states\n {\n STAND : ANIM_DONE\n }\n}\nstate STAND\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
    let step = |moves: bool| {
        let (mut w, mut assets) = world();
        w.ents[w.player].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle1", 4), ("sidestep_left2", 10)], "enemy", Some(map));
        let actor = w.ents[id].actor.as_mut().unwrap();
        if moves {
            let mode = |when, to: &str| ClipEvent { when, command: "movementmode".into(), args: vec![to.into()], block: None };
            let rig = Rc::get_mut(&mut actor.rig).expect("its own");
            rig.clips.get_mut("sidestep_left2").unwrap().events = vec![mode(When::First, "anim"), mode(When::Last, "normal")];
        }
        run(&mut w, &mut assets, Some(&floor), 3.);
        assert_eq!(master_state(&w, id), "STAND");
        w.ents[id].origin
    };
    let at = step(true);
    // Two steps of 50 units, and what it covers before its next thought.
    assert!((85. ..130.).contains(&at.y) && at.x.abs() < 1., "{at}");
    assert!(step(false).y.abs() < 1., "a clip that doesn't say so leaves it where it is");
}

#[test]
fn a_state_with_no_behaviour_counts_it_as_done() {
    let (mut w, mut assets) = world();
    let map = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n DONE : BEHAVIOR_DONE\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    let id = cast(&mut w, &mut assets, &[("idle", 10)], "enemy", Some(map));
    run(&mut w, &mut assets, None, 0.3);
    let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
    let layer = brain.master.as_ref().unwrap();
    assert_eq!(layer.map.states[layer.state].name, "DONE");
}

#[test]
fn a_sniper_holds_its_aim_before_the_shot_and_misses_when_told() {
    let open = Solid::fixture(&[]);
    // Where one shot passes the player's distance, with the player stepping aside at `step`.
    let shot = |args: &str, step: f32| {
        let (mut w, mut assets) = world();
        w.player_health = 100.;
        w.ents[w.player].origin = vec3(500., 0., 0.);
        w.rounds.insert("models/projectile/bolt.tik".into(), Some(super::super::arsenal::Round { speed: 100., ..Default::default() }));
        let rifle = Weapon { name: "rifle".into(), projectile: "models/projectile/bolt.tik".into(), range: 4000., ..Default::default() };
        w.weapons.insert("models/weapons/rifle.tik".into(), Some(Rc::new(rifle)));
        let snipe = format!("state START\n{{\n TorsoBehavior SnipeEnemy ( {args} )\n states\n {{\n DONE : TORSO_BEHAVIOR_DONE\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\n");
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(&snipe));
        let player = w.player;
        let actor = w.ents[id].actor.as_mut().unwrap();
        actor.weapons = vec!["weapons/rifle.tik".into()];
        actor.weapon = "rifle".into();
        actor.brain.as_mut().unwrap().enemy = Some(player);
        let mut stepped = false;
        for _ in 0..60 {
            if !stepped && w.time >= step {
                w.ents[player].origin.y = 100.;
                stepped = true;
            }
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            if let Some(round) = w.flying.first() {
                assert!(w.time > 1.9, "it aims first");
                let v = round.velocity;
                return vec3(0., 0., 56.) + v * (500. / v.x);
            }
        }
        panic!("no shot");
    };
    assert!(shot("2.0 , 1.0 , 0 , 0 , 0", 0.5).distance(vec3(500., 100., 56.)) < 1., "followed until the hold");
    assert!(shot("2.0 , 1.0 , 0 , 0 , 0", 1.5).distance(vec3(500., 0., 56.)) < 1., "then held where it was");
    for _ in 0..20 {
        let aside = shot("2.0 , 1.0 , 0 , 20 , 20", 9.) - vec3(500., 0., 56.);
        assert!((-0.5..40.5).contains(&aside.y) && (-0.5..40.5).contains(&aside.z), "{aside}");
    }
    assert!((0..20).any(|_| shot("2.0 , 1.0 , 0 , 20 , 20", 9.).y > 16.), "some go wide of the body");
}

/// The small bugs of m5 stood still for good: their machine has no START, and its first state no way out.
#[test]
fn a_machine_without_a_start_begins_at_idle() {
    let (mut w, mut assets) = world();
    let map = "state SCRIPTED\n{\n}\nstate IDLE\n{\n states\n {\n FIGHT : default\n }\n}\nstate FIGHT\n{\n}\n";
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(map));
    let solid = Solid::fixture(&[]);
    run(&mut w, &mut assets, Some(&solid), 0.5);
    assert_eq!(master_state(&w, id), "FIGHT");
}

#[test]
fn the_more_hated_enemy_is_chosen_though_further() {
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some("state START\n{\n}\n"));
    let near = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
    let far = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
    let player = w.player;
    w.ents[player].origin = vec3(-500., 0., 10.);
    for other in [near, far] {
        w.ents[other].actor.as_mut().unwrap().health = 100.;
    }
    // A command to a name is to all who share it.
    w.ents[near].name = "near".into();
    w.ents[far].name = "far".into();
    w.ents[near].origin = vec3(200., 0., 10.);
    w.ents[far].origin = vec3(300., 60., 10.);
    let solid = Solid::fixture(&[]);
    let enemy = |w: &World| w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
    run(&mut w, &mut assets, Some(&solid), 0.5);
    assert_eq!(enemy(&w), Some(near));
    Binding { world: &mut w, assets: &mut assets }.command(None, Some(far), "sethatemodifier", &[Value::Float(3.)]);
    run(&mut w, &mut assets, Some(&solid), 0.5);
    assert_eq!(enemy(&w), Some(far), "chosen again at once");
    for other in [far, near] {
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(other), "sethatemodifier", &[Value::Float(0.)]);
    }
    w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = None;
    run(&mut w, &mut assets, Some(&solid), 0.5);
    assert_eq!(enemy(&w), None);
}

/// m11's rebel snipers go for the player and leave the teammates alone.
#[test]
fn a_target_type_limits_whom_a_character_takes_on() {
    for (kind, expect) in [(0., "friend"), (1., "player"), (2., "friend"), (4., "nobody")] {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some("state START\n{\n}\n"));
        let friend = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        let player = w.player;
        w.ents[player].origin = vec3(300., 60., 10.);
        w.ents[friend].origin = vec3(200., 0., 10.);
        w.ents[friend].actor.as_mut().unwrap().health = 100.;
        w.ents[friend].name = "friend".into();
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "settargettype", &[Value::Float(kind)]);
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 0.5);
        let enemy = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
        let who = if enemy == Some(player) { "player" } else if enemy == Some(friend) { "friend" } else { "nobody" };
        assert_eq!(who, expect, "type {kind}");
    }
}

#[test]
fn a_global_state_comes_first_unless_ignored() {
    for (ignore, expect) in [("", "ouch"), ("ignoreglobalstate", "rest")] {
        let map = format!("globalstate GLOBAL_MAIN\n{{\n states\n {{\n OUCH : SHOW_PAIN\n }}\n}}\nstate START\n{{\n {ignore}\n states\n {{\n REST : SMALL_PAIN\n }}\n}}\nstate REST\n{{\n}}\nstate OUCH\n{{\n ignoreglobalstate\n}}\n");
        let (mut w, mut assets) = world();
        let master = "state START\n{\n entrycommands\n {\n usebehaviorpackage ( \"p\" )\n }\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(master));
        let mut none = |_: &str| None;
        w.library.insert("p.st", StateMap::parse(&expand(&map, &mut none, 0)));
        w.library.packages = Some([("p".to_owned(), "p.st".to_owned())].into());
        for n in 0..20 {
            w.time += 0.1;
            if n == 5 {
                w.hurt(id, 1., Some(0));
            }
            tick(&mut w, &mut assets, None, Vec3::ZERO, 0.1);
        }
        let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
        let layer = brain.package.as_ref().expect("a package");
        assert!(layer.map.states[layer.state].name.eq_ignore_ascii_case(expect), "{}", layer.map.states[layer.state].name);
    }
}

/// A machine that does one thing in ONE and then rests in DONE, or in FAILED.
fn errand(behavior: &str) -> String {
    format!("state START\n{{\n Behavior {behavior}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n FAILED : BEHAVIOR_FAILED\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\nstate FAILED\n{{\n states\n {{\n }}\n}}\n")
}

fn custom_node(kind: &str, origin: &str) -> std::collections::BTreeMap<String, String> {
    [("classname", "info_helpernode"), ("setcustomtype", kind), ("origin", origin), ("spawnflags", "64"), ("setnodeanim", "pull"), ("angle", "90")]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .into()
}

#[test]
fn a_shot_out_of_sight_is_heard_and_brings_an_enemy() {
    let machine = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY NOISE_HEARD\n }\n}\nstate FIGHT\n{\n states\n {\n }\n}\n";
    for (away, expect) in [(900., "FIGHT"), (1600., "START")] {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        // Behind its back.
        w.ents[id].origin = vec3(away, 0., 0.);
        w.ents[0].origin = Vec3::ZERO;
        w.nav = crate::arena::actors::nav::Nav::from_entities(&[]);
        let open = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!(master_state(&w, id), "START");
        let player = w.player;
        w.make_noise(w.ents[player].origin, Some(player));
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!(master_state(&w, id), expect, "{away} away");
    }
}

#[test]
fn investigating_goes_to_the_noise_and_searches_there() {
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 8), ("search", 4)], "civilian", Some(&errand("Investigate ( \"walk\" , 5 , 0 , \"search\" , 1 )")));
    w.ents[id].origin = Vec3::ZERO;
    w.make_noise(vec3(60., 0., 0.), None);
    w.hear_noises();
    let open = Solid::fixture(&[]);
    run(&mut w, &mut assets, Some(&open), 0.5);
    let actor = |w: &World| (w.ents[id].actor.as_ref().unwrap().flag("noiseheard"), w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name.clone());
    assert_eq!(actor(&w), (true, "search".to_owned()));
    run(&mut w, &mut assets, Some(&open), 1.5);
    assert_eq!(master_state(&w, id), "DONE");
    assert!(!actor(&w).0, "it has looked into it");
}

#[test]
fn an_alarm_and_an_alcove_are_nodes_of_their_own_kinds() {
    for (behavior, kind, expect) in [("UseAlarm ( \"run\" )", "alarm", "DONE"), ("UseAlarm ( \"run\" )", "lift", "FAILED"), ("Hibernate ( \"walk\" )", "hibernate", "DONE")] {
        let (mut w, mut assets) = world();
        let clips = [("idle", 4), ("run", 8), ("walk", 8), ("pull", 4), ("alcove_deactivate", 4), ("alcove_idle", 4), ("alcove_activate", 4)];
        let id = cast(&mut w, &mut assets, &clips, "civilian", Some(&errand(behavior)));
        w.ents[id].origin = Vec3::ZERO;
        w.nav = crate::arena::actors::nav::Nav::from_entities(&[custom_node(kind, "4 0 0")]);
        w.ents[id].actor.as_mut().unwrap().tendencies.insert("hibernate".into(), 1.);
        let open = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&open), 4.);
        if kind == "hibernate" {
            assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "alcove_idle");
            w.ents[id].actor.as_mut().unwrap().tendencies.insert("hibernate".into(), 0.);
            run(&mut w, &mut assets, Some(&open), 2.);
        }
        assert_eq!(master_state(&w, id), expect, "{behavior} at {kind}");
    }
}

#[test]
fn the_player_is_warned_while_a_sniper_takes_aim_at_them() {
    use crate::arena::script::lang::Value;
    use crate::arena::script::targeted::targeted;
    use crate::arena::script::vm::Host;
    let open = Solid::fixture(&[]);
    let snipe = "state START\n{\n TorsoBehavior SnipeEnemy ( 1.0 , 0.5 )\n states\n {\n DONE : TORSO_BEHAVIOR_DONE\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    let aiming = || {
        let (mut w, mut assets) = world();
        w.player_health = 100.;
        w.ents[w.player].origin = vec3(500., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(snipe));
        let player = w.player;
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
        assert!(!targeted(&w), "no aim yet");
        run(&mut w, &mut assets, Some(&open), 0.5);
        (w, assets, id)
    };
    let (mut w, mut assets, id) = aiming();
    assert!(targeted(&w), "while it aims");
    run(&mut w, &mut assets, Some(&open), 1.);
    assert!(!targeted(&w), "the shot is away");

    // The scripts take it down (`setenemytargeted 0`), and put it up.
    let (mut w, mut assets, id2) = aiming();
    assert_eq!(id, id2);
    for (value, warned) in [(0., false), (1., true)] {
        let mut binding = crate::arena::script::world::Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(id), "setenemytargeted", &[Value::Float(value)]);
        assert_eq!(targeted(&w), warned);
    }
    w.ents[id].actor.as_mut().unwrap().health = 0.;
    assert!(!targeted(&w), "a dead sniper aims at nobody");
}
