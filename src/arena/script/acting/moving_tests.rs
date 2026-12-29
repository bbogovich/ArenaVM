//! How characters get about as each frame runs: walking, lifts, falls and the ways they keep.
use super::testing::*;
use super::*;

#[test]
fn a_character_standing_on_a_lift_rides_it() {
    let (mut world, mut assets) = world();
    let id = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
    let other = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
    world.ents[other].origin = vec3(500., 0., 0.);
    let collider = crate::collision::Collider::fixture(vec3(-50., -50., -20.), vec3(50., 50., 0.));
    let lift = world.add_named(Ent { name: "lift".into(), class: "script_object".into(), solid: true, collider: Some(collider), ..Default::default() });
    world.ents[lift].pending = Some((vec3(0., 0., -200.), Vec3::ZERO));
    world.ents[lift].move_time = 2.;
    for _ in 0..40 {
        world.tick(0.1, vec3(1000., 0., 0.), false);
    }
    assert!((world.ents[lift].origin.z + 200.).abs() < 0.01);
    assert!((world.ents[id].origin.z + 200.).abs() < 0.5, "{:?}", world.ents[id].origin);
    assert_eq!(world.ents[other].origin, vec3(500., 0., 0.), "one standing elsewhere stays");
}

#[test]
fn a_character_placed_a_little_over_a_lift_rides_it_in_small_steps() {
    // m1l1a's lift scene: Chang is warped 2 units over the floor with his AI off, and the
    // lift comes down in many short moves at the frame rate of a live window.
    let (mut world, mut assets) = world();
    let id = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
    world.ents[id].actor.as_mut().unwrap().ai = false;
    world.ents[id].origin = vec3(0., 0., 406.);
    let collider = crate::collision::Collider::fixture(vec3(-50., -50., 384.), vec3(50., 50., 404.));
    let lift = world.add_named(Ent { name: "lift".into(), class: "script_object".into(), solid: true, collider: Some(collider), ..Default::default() });
    let mut frame = 0;
    for step in 0..40 {
        world.ents[lift].pending = Some((vec3(0., 0., -0.37 - step as f32 * 0.113), Vec3::ZERO));
        world.ents[lift].move_time = 0.05;
        for _ in 0..7 {
            frame += 1;
            world.tick(0.0071 + (frame % 3) as f32 * 0.0013, vec3(1000., 0., 0.), false);
        }
    }
    assert!(world.ents[lift].origin.z < -100., "{:?}", world.ents[lift].origin);
    assert!((world.ents[id].origin.z - (406. + world.ents[lift].origin.z)).abs() < 0.5, "lift {:?} rider {:?}", world.ents[lift].origin, world.ents[id].origin);
}

#[test]
fn a_walker_goes_at_the_speed_its_clip_travels() {
    let (mut world, mut assets) = world();
    let id = cast(&mut world, &mut assets, &[("walk", 10)], "", None);
    let mut actor = world.ents[id].actor.take().unwrap();
    walk_to(&mut actor, &mut assets, vec3(1000., 0., 0.), "walk");
    world.ents[id].actor = Some(actor);
    run(&mut world, &mut assets, None, 1.);
    // The fixture's frames each travel 5 units, 20 frames a second.
    assert!((world.ents[id].origin.x - 100.).abs() < 6., "{:?}", world.ents[id].origin);
}

#[test]
fn a_character_left_in_the_air_falls_to_the_floor() {
    let floor = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
    w.ents[id].origin = vec3(0., 0., 300.);
    run(&mut w, &mut assets, Some(&floor), 1.);
    assert!(w.ents[id].origin.z.abs() < 1., "{:?}", w.ents[id].origin);
}

#[test]
fn a_character_keeps_the_footing_it_started_with() {
    // m11l1a's snipers stand on towers that aren't solid by the time anybody looks.
    let floor = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
    (w.ents[id].origin, w.ents[id].start_origin) = (vec3(0., 0., 300.), vec3(0., 0., 300.));
    let tower = crate::collision::Collider::fixture(vec3(-50., -50., 280.), vec3(50., 50., 300.));
    w.add_named(Ent { class: "script_object".into(), collider: Some(tower), solid: false, hidden: true, ..Default::default() });
    run(&mut w, &mut assets, Some(&floor), 1.);
    assert_eq!(w.ents[id].origin.z, 300.);
    w.ents[id].origin.x = 20.;
    run(&mut w, &mut assets, Some(&floor), 1.);
    assert!(w.ents[id].origin.z.abs() < 1., "it moved: {:?}", w.ents[id].origin);
}

#[test]
fn a_character_blown_off_a_ledge_flies_on() {
    // m5l2c's second basher, blown out of its hole in the wall, lands past the edge of a trench.
    let solid = Solid::fixture(&[(vec3(-100., -500., -100.), vec3(500., 500., 0.)), (vec3(-5000., -500., -900.), vec3(500., 500., -800.))]);
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
    let keys = [("angles", "0 180 0"), ("speed", "750"), ("spawnflags", "20")].map(|(k, v)| (k.to_string(), v.to_string()));
    let push = w.add_named(Ent { class: "trigger_pushany".into(), volume: Some((vec3(-160., -100., 0.), vec3(100., 100., 100.))), keys: keys.into_iter().collect(), triggerable: true, ..Default::default() });
    run(&mut w, &mut assets, Some(&solid), 2.);
    // Clear of the push 175 out, it falls 800 in 1.41 s and goes 1,060 on meanwhile.
    let at = w.ents[id].origin;
    assert!((at.z + 800.).abs() < 3. && (-1400. ..-1100.).contains(&at.x), "{at:?}");
    assert!(w.ents[id].actor.as_ref().unwrap().thrown.is_none());
    // On the floor it only slides while it is pushed.
    w.ents[push].volume = Some((vec3(200., -100., 0.), vec3(300., 100., 100.)));
    w.ents[id].origin = vec3(250., 0., 0.);
    run(&mut w, &mut assets, Some(&solid), 2.);
    let at = w.ents[id].origin;
    assert!((150. ..200.).contains(&at.x) && at.z.abs() < 3., "{at:?}");
}

#[test]
fn a_low_character_falls_where_a_person_would_not_fit() {
    // m7l1a's duct: a lurker starts 80 above its floor with 57 of headroom.
    let duct = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.)), (vec3(-500., -500., 137.), vec3(500., 500., 200.))]);
    for (height, lands) in [(Some(48.), true), (None, false)] {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        w.ents[id].origin = vec3(0., 0., 80.);
        w.ents[id].actor.as_mut().unwrap().height = height;
        run(&mut w, &mut assets, Some(&duct), 1.);
        // Characters stand up to 2 into the floor: their box starts that far above their feet.
        assert_eq!(w.ents[id].origin.z.abs() <= 2., lands, "{height:?}: {:?}", w.ents[id].origin);
    }
}

#[test]
fn a_trigger_notices_the_whole_body_not_just_its_middle() {
    let (mut w, _) = world();
    let id = w.add_named(Ent { class: "trigger_multiple".into(), thread: "hit".into(), triggerable: true, volume: Some((vec3(-10., -10., 100.), vec3(10., 10., 120.))), ..Default::default() });
    w.tick(0.1, vec3(0., 0., 0.), false);
    assert!(w.take_threads().is_empty(), "head well below it");
    w.ents[id].next_fire = 0.;
    w.tick(0.1, vec3(0., 0., 110. - crate::games::active().body), false);
    assert_eq!(w.take_threads().len(), 1, "head inside it");
}

#[test]
fn a_ladder_is_found_only_when_the_body_is_against_it() {
    let mut w = World::default();
    w.add_named(Ent { class: "trigger_ladder".into(), volume: Some((vec3(0., 0., 0.), vec3(10., 40., 300.))), ..Default::default() });
    assert!(w.on_ladder(vec3(-15., 20., 0.), 72.), "within reach");
    assert!(!w.on_ladder(vec3(-40., 20., 0.), 72.), "too far off");
    assert!(!w.on_ladder(vec3(-15., 20., 400.), 72.), "above its top");
}

#[test]
fn a_low_gap_fits_a_crouched_body_and_not_a_standing_one() {
    let bar = Solid::fixture(&[(vec3(-100., -100., 60.), vec3(100., 100., 80.))]);
    assert!(bar.room_for(Vec3::ZERO, 48.));
    assert!(!bar.room_for(Vec3::ZERO, 72.));
}

fn body_clip(world: &World, id: usize) -> String {
    world.ents[id].actor.as_ref().unwrap().body.as_ref().map_or(String::new(), |t| t.name.clone())
}

#[test]
fn a_follower_stops_at_the_player_rather_than_walking_into_them() {
    let open = Solid::fixture(&[]);
    // Closing in to no distance at all: only the player's body can stop it.
    let machine = "state START\n{\n Behavior CloseInOnPlayer ( \"walk\" , 0 )\n states\n {\n THERE : BEHAVIOR_SUCCESS\n }\n}\nstate THERE\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", Some(machine));
    w.ents[0].origin = vec3(200., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 4.);
    let gap = w.ents[id].origin.truncate().distance(w.ents[0].origin.truncate());
    assert!(gap >= 27., "outside the player's body: {gap}");
    assert_eq!(master_state(&w, id), "THERE", "being next to the player is arriving");
    assert_eq!(body_clip(&w, id), "idle", "and it stands there");
}

#[test]
fn a_walk_ends_on_its_goal_however_long_a_frame_is() {
    let open = Solid::fixture(&[]);
    let clips = [("idle", 4), ("walk", 10)];
    for dt in [1. / 144., 1. / 60., 0.05, 0.1] {
        for name in ["walkto", "runto"] {
            let (mut w, mut assets) = world();
            w.ents[0].origin = vec3(-1000., 0., 0.);
            let id = cast(&mut w, &mut assets, &[clips[0], clips[1], ("run", 10)], "teammate", None);
            // 104 is no whole number of steps at any of these.
            command(&mut Binding { world: &mut w, assets: &mut assets }, id, name, &[Value::Vector(vec3(104., 3., 0.))]);
            for _ in 0..(3. / dt) as usize {
                w.time += dt;
                tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, dt);
            }
            let at = w.ents[id].origin;
            assert!(at.distance(vec3(104., 3., 0.)) < 0.1, "{name} in frames of {dt}: {at}");
            assert!(!busy(&w.ents[id]), "and it is there");
            assert_eq!(body_clip(&w, id), "idle");
        }
    }
}

#[test]
fn the_last_little_way_does_not_turn_a_character() {
    let open = Solid::fixture(&[]);
    let (mut w, mut assets) = world();
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", None);
    // Told to walk to where it all but stands.
    command(&mut Binding { world: &mut w, assets: &mut assets }, id, "walkto", &[Value::Vector(vec3(-3., 0., 0.))]);
    run(&mut w, &mut assets, Some(&open), 1.);
    let actor = w.ents[id].actor.as_ref().unwrap();
    assert_eq!((actor.facing, actor.walk.is_none(), w.ents[id].origin.x), (0., true, -3.));
}

/// Saved before walks ended on their goals: m6-deck8's Tuvok, whom a script sent to the panel
/// beside his door, stands 11 units short of it, where the player can't get past him.
#[test]
fn an_old_save_has_one_sent_to_a_node_go_the_rest_of_the_way() {
    use crate::arena::script::savestate::{apply, capture};
    let open = Solid::fixture(&[]);
    let node = [("classname", "info_pathnode"), ("origin", "200 0 0")].iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let (mut world, mut assets) = world();
    let id = cast(&mut world, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", None);
    world.nav = crate::arena::actors::nav::Nav::from_entities(&[node]);
    world.ents[0].origin = Vec3::X * 1000.;
    let mut after = |old: bool, ai: bool, from: f32, at: f32| {
        let e = &mut world.ents[id];
        (e.start_origin, e.origin) = (Vec3::X * from, Vec3::X * at);
        let actor = e.actor.as_mut().unwrap();
        (actor.ai, actor.short, actor.walk) = (ai, None, None);
        actor.play(&mut assets, "idle", true);
        let mut save = capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![]);
        save.walks_end_on_goals = !old;
        apply(&save, &mut world, None, &mut assets);
        run(&mut world, &mut assets, Some(&open), 2.);
        world.ents[id].origin.x
    };
    assert!((after(true, false, 0., 211.2) - 200.).abs() < 0.1, "a scripted one goes there");
    assert_eq!(after(false, false, 0., 211.2), 211.2, "in a new save it stands where it means to");
    assert_eq!(after(true, true, 0., 211.2), 211.2, "one that thinks for itself stays");
    assert_eq!(after(true, false, 211.2, 211.2), 211.2, "and one still where the map put it");
    assert_eq!(after(true, false, 0., 230.), 230., "and one further off than a step");
}

/// A character sent to a node at 200, with the player standing 31 past it (m6-deck8's Tuvok, at the
/// panel by his door): it stops short of the node, and its machine goes on.
fn stopped_short_of_its_node(open: &Solid) -> (World, Assets, usize) {
    let node = [("classname", "info_helpernode"), ("origin", "200 0 0"), ("spawnflags", "16")];
    let node = node.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    let machine = "state START\n{\n Behavior GotoCurrentHelperNode ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&[node]);
    w.ents[0].origin = vec3(231., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("wave", 10)], "teammate", Some(machine));
    w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().node = Some(0);
    run(&mut w, &mut assets, Some(open), 4.);
    let x = w.ents[id].origin.x;
    assert!((180. ..192.).contains(&x), "the player keeps it off the node: {x}");
    assert_eq!(master_state(&w, id), "DONE", "which counts as arriving");
    (w, assets, id)
}

#[test]
fn a_character_the_player_kept_off_its_node_goes_there_once_they_have_moved() {
    let open = Solid::fixture(&[]);
    // Out of its way: far off, or beside it with the node further from them than it is.
    for player in [vec3(-1000., 0., 0.), vec3(165., 8., 0.)] {
        // With its machine running, and with a script in charge of it.
        for ai in [true, false] {
            let (mut w, mut assets, id) = stopped_short_of_its_node(&open);
            w.ents[id].actor.as_mut().unwrap().ai = ai;
            run(&mut w, &mut assets, Some(&open), 2.);
            assert!(w.ents[id].origin.x < 192., "not while they stand there");
            assert_eq!(body_clip(&w, id), "idle", "nor on the spot");
            // A script has turned it meanwhile.
            w.ents[id].actor.as_mut().unwrap().turn = Some(90.);
            run(&mut w, &mut assets, Some(&open), 2.);
            w.ents[0].origin = player;
            run(&mut w, &mut assets, Some(&open), 2.);
            let at = w.ents[id].origin;
            assert!(at.distance(vec3(200., 0., 0.)) <= 5., "player at {player}, ai {ai}: {at}");
            assert_eq!(body_clip(&w, id), "idle");
            let actor = w.ents[id].actor.as_ref().unwrap();
            assert!(actor.walk.is_none() && (actor.facing - 90.).abs() < 1., "as it was turned: {}", actor.facing);
        }
    }
}

#[test]
fn a_character_kept_off_its_node_does_not_leave_a_scripts_clip_or_a_place_it_was_put() {
    let open = Solid::fixture(&[]);
    let away = vec3(-1000., 0., 0.);
    // It finishes what a script has it do before it goes.
    let (mut w, mut assets, id) = stopped_short_of_its_node(&open);
    let x = w.ents[id].origin.x;
    w.ents[id].actor.as_mut().unwrap().play(&mut assets, "wave", true);
    w.ents[0].origin = away;
    run(&mut w, &mut assets, Some(&open), 2.);
    assert_eq!((body_clip(&w, id).as_str(), w.ents[id].origin.x), ("wave", x));
    // Put somewhere else, it stays there.
    let (mut w, mut assets, id) = stopped_short_of_its_node(&open);
    w.ents[id].origin = vec3(0., 300., 0.);
    w.ents[0].origin = away;
    run(&mut w, &mut assets, Some(&open), 2.);
    assert_eq!(w.ents[id].origin, vec3(0., 300., 0.));
    // Dead, it stays too.
    let (mut w, mut assets, id) = stopped_short_of_its_node(&open);
    w.ents[id].actor.as_mut().unwrap().health = 0.;
    w.ents[0].origin = away;
    run(&mut w, &mut assets, Some(&open), 2.);
    assert!(w.ents[id].origin.x < 192.);
}

#[test]
fn a_follower_does_not_go_on_to_where_the_player_stood() {
    let open = Solid::fixture(&[]);
    let machine = "state START\n{\n Behavior CloseInOnPlayer ( \"walk\" , 0 )\n states\n {\n THERE : BEHAVIOR_SUCCESS\n }\n}\nstate THERE\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", Some(machine));
    w.ents[0].origin = vec3(200., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 4.);
    let at = w.ents[id].origin;
    w.ents[0].origin = vec3(-1000., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 2.);
    assert_eq!(w.ents[id].origin, at);
}

#[test]
fn a_walker_held_up_stands_instead_of_walking_on_the_spot() {
    let wall = Solid::fixture(&[(vec3(40., -200., -10.), vec3(60., 200., 200.))]);
    let (mut w, mut assets) = world();
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", None);
    let actor = w.ents[id].actor.as_mut().unwrap();
    actor.play(&mut assets, "walk", true);
    actor.walk = Some(Walk { path: VecDeque::from([vec3(200., 0., 0.)]), clip: "walk".into(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
    run(&mut w, &mut assets, Some(&wall), 1.);
    let x = w.ents[id].origin.x;
    assert!(x < 40., "stopped by the wall: {x}");
    assert_eq!(body_clip(&w, id), "idle", "no walking clip without walking");
    // The way clears: it walks again, in its walking clip.
    run(&mut w, &mut assets, None, 0.2);
    assert_eq!(body_clip(&w, id), "walk");
    assert!(w.ents[id].origin.x > x);
}

#[test]
fn a_character_sets_off_a_trigger_only_as_it_moves() {
    let (mut w, mut assets) = world();
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "", None);
    w.ents[id].origin = vec3(500., 0., 0.);
    let mut trigger = Ent { class: "trigger_once".into(), thread: "scene".into(), volume: Some((vec3(400., -100., -10.), vec3(600., 100., 100.))), ..Default::default() };
    trigger.keys.insert("spawnflags".into(), "8".into());
    let trigger = w.add_named(trigger);
    w.ents[trigger].triggerable = false;
    let away = vec3(-1000., 0., 0.);
    w.tick(0.1, away, false);
    w.ents[trigger].triggerable = true;
    w.tick(0.1, away, false);
    assert!(w.start_threads.is_empty(), "it stood there all along");
    w.ents[id].origin.x += 1.;
    w.tick(0.1, away, false);
    assert_eq!(w.start_threads.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["scene"]);
}

#[test]
fn random_walks_keep_to_their_side_and_repeat_only_when_told() {
    let machine = |call: &str| format!("state START\n{{\n Behavior {call}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n FAILED : BEHAVIOR_FAILED\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\nstate FAILED\n{{\n states\n {{\n }}\n}}\n");
    let clips: &[(&str, usize)] = &[("idle", 4), ("walk", 10)];
    let start = |call: &str| {
        let (mut w, mut assets) = world();
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, clips, "", Some(&machine(call)));
        (w, assets, id)
    };
    let open = Solid::fixture(&[]);
    for _ in 0..8 {
        // Mode 2 goes behind it (it faces along x), the 60 units in the open but 16, and is done.
        let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 60 , 30 , 2 )");
        run(&mut w, &mut assets, Some(&open), 3.);
        let at = w.ents[id].origin.truncate();
        assert_eq!(master_state(&w, id), "DONE", "{at}");
        assert!(at.x < 0. && at.y.abs() <= at.x.abs() + 8. && at.length() > 38., "{at}");
    }
    // With the repeat flag it walks on, and never finishes.
    let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 60 , 30 , 0 , 1 )");
    run(&mut w, &mut assets, Some(&open), 12.);
    assert_eq!(master_state(&w, id), "START");
    // A room with no way as long as the least: it fails, or waits there if it repeats.
    let room = Solid::fixture(&[(vec3(40., -90., -10.), vec3(60., 90., 200.)), (vec3(-60., -90., -10.), vec3(-40., 90., 200.)), (vec3(-60., 40., -10.), vec3(60., 60., 200.)), (vec3(-60., -60., -10.), vec3(60., -40., 200.))]);
    let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 96 )");
    run(&mut w, &mut assets, Some(&room), 1.);
    assert_eq!(master_state(&w, id), "FAILED");
    let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 96 , 0 , 1 )");
    run(&mut w, &mut assets, Some(&room), 2.);
    assert_eq!(master_state(&w, id), "START");
    assert_eq!(body_clip(&w, id), "idle");
    // A walk only partly clear is taken as far as it goes.
    let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 20 )");
    run(&mut w, &mut assets, Some(&room), 4.);
    assert_eq!(master_state(&w, id), "DONE");
}

#[test]
fn a_fighter_told_to_walks_facing_its_enemy_in_the_clip_for_its_way() {
    let machine = "state START\n{\n Behavior MoveRandomDirection ( \"walk\" , 60 , 30 , 2 , 1 , 1 )\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    w.ents[0].origin = vec3(0., 400., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "enemy", Some(machine));
    let player = w.player;
    w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().ordered_against(player);
    // It sets off along x, away from where it faces, and turns to the player beside it.
    run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.5);
    let actor = w.ents[id].actor.as_ref().unwrap();
    let to = w.ents[player].origin - w.ents[id].origin;
    let off = (actor.facing - to.y.atan2(to.x).to_degrees() + 180.).rem_euclid(360.) - 180.;
    assert!(off.abs() < 5., "faces its enemy: {off}");
    assert!(w.ents[id].origin.length() > 10., "and moves: {}", w.ents[id].origin);
}

#[test]
fn a_dodge_goes_the_way_its_clip_does_and_fails_where_there_is_no_room() {
    let dodge = |side: i32, walls: &[(Vec3, Vec3)]| {
        let floor = (vec3(-500., -500., -20.), vec3(500., 500., 0.));
        let solid = Solid::fixture(&[&[floor], walls].concat());
        let (mut w, mut assets) = world();
        w.ents[w.player].origin = vec3(-1000., 0., 0.);
        let map = format!("state START\n{{\n Behavior Strafe ( {side} )\n states\n {{\n GOOD : BEHAVIOR_SUCCESS\n BAD : BEHAVIOR_FAILED\n }}\n}}\nstate GOOD\n{{\n states\n {{\n }}\n}}\nstate BAD\n{{\n states\n {{\n }}\n}}\n");
        // The clips carry a number, as the lurker's do, and travel 5 units a frame.
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("strafe_left2", 16), ("strafe_right2", 16)], "enemy", Some(&map));
        run(&mut w, &mut assets, Some(&solid), 2.);
        (master_state(&w, id).to_owned(), w.ents[id].origin)
    };
    let (state, at) = dodge(0, &[]);
    assert!(state == "GOOD" && (60. ..90.).contains(&at.y) && at.x.abs() < 1., "{state} {at}");
    let (state, at) = dodge(1, &[]);
    assert!(state == "GOOD" && (-90. ..-60.).contains(&at.y), "{state} {at}");
    let left = (vec3(-200., 40., -10.), vec3(200., 60., 200.));
    let right = (vec3(-200., -60., -10.), vec3(200., -40., 200.));
    let (state, at) = dodge(0, &[left]);
    assert!(state == "BAD" && at.y.abs() < 1., "{state} {at}");
    for _ in 0..8 {
        let (state, at) = dodge(2, &[left]);
        assert!(state == "GOOD" && at.y < -60., "either side takes the clear one: {state} {at}");
    }
    assert_eq!(dodge(2, &[left, right]).0, "BAD");
}

#[test]
fn a_character_holding_position_fidgets_and_lets_its_arms_go_after() {
    let map = "state START\n{\n Behavior HoldPosition\n states\n {\n AWAY : HAVE_ENEMY\n }\n}\nstate AWAY\n{\n Behavior Watch ( 360 )\n states\n {\n }\n}\n";
    let seen = |armed: bool| {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 10), ("twitch", 10), ("rifle_calm", 10), ("rifle_twitch", 10)], "", Some(map));
        if armed {
            let hold = crate::arena::script::brain::Hold { calm_idle: "rifle_calm".into(), calm_twitch: "rifle_twitch".into(), ..Default::default() };
            let gun = Weapon { name: "rifle".into(), hold, ..crate::arena::script::brain::default_weapon() };
            w.weapons.insert("models/rifle.tik".into(), Some(Rc::new(gun)));
            let actor = w.ents[id].actor.as_mut().unwrap();
            (actor.weapons, actor.weapon) = (vec!["models/rifle.tik".into()], "rifle".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..220 {
            run(&mut w, &mut assets, None, 0.05);
            let actor = w.ents[id].actor.as_ref().unwrap();
            let name = |t: &Option<actors::Track>| t.as_ref().map_or("-".to_owned(), |t| t.name.clone());
            seen.insert(format!("{} {}", name(&actor.body), name(&actor.torso)));
        }
        let player = w.player;
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
        run(&mut w, &mut assets, None, 0.3);
        assert_eq!(master_state(&w, id), "AWAY");
        seen.insert(format!("then {}", w.ents[id].actor.as_ref().unwrap().torso.is_some()));
        seen.into_iter().collect::<Vec<_>>().join(", ")
    };
    assert_eq!(seen(false), "idle -, then false, twitch -");
    assert_eq!(seen(true), "idle rifle_calm, rifle_twitch -, then false");
}

#[test]
fn a_circler_goes_round_its_enemy_and_fails_when_held() {
    let circle = |side: i32, clip: &str, walls: &[(Vec3, Vec3)], seconds: f32| {
        let floor = (vec3(-500., -500., -20.), vec3(500., 500., 0.));
        let solid = Solid::fixture(&[&[floor], walls].concat());
        let (mut w, mut assets) = world();
        let player = w.player;
        w.player_health = 100.;
        w.ents[player].origin = vec3(300., 0., 0.);
        let map = format!("state START\n{{\n Behavior CircleStrafeEntity ( \"enemy\" , \"{clip}\" , 64.0 , {side} )\n states\n {{\n BAD : BEHAVIOR_FAILED\n }}\n}}\nstate BAD\n{{\n states\n {{\n }}\n}}\n");
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("run", 10), ("step_left", 10)], "enemy", Some(&map));
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
        run(&mut w, &mut assets, Some(&solid), seconds);
        (master_state(&w, id).to_owned(), w.ents[id].origin, w.ents[id].actor.as_ref().unwrap().facing)
    };
    let (state, at, facing) = circle(1, "run", &[], 1.);
    assert!(state == "START" && at.x > 30. && at.y > 40., "left and closer: {state} {at}");
    assert!(facing > 20., "a run faces the way it goes: {facing}");
    let (_, at, _) = circle(0, "run", &[], 1.);
    assert!(at.x > 30. && at.y < -40., "{at}");
    let (_, at, facing) = circle(1, "step_left", &[], 1.);
    assert!(at.y > 40. && facing.abs() < 40., "a side step faces its enemy: {at} {facing}");
    let pen = [
        (vec3(-60., 20., -10.), vec3(60., 40., 200.)),
        (vec3(-60., -40., -10.), vec3(60., -20., 200.)),
        (vec3(20., -60., -10.), vec3(40., 60., 200.)),
        (vec3(-40., -60., -10.), vec3(-20., 60., 200.)),
    ];
    assert_eq!(circle(1, "run", &pen, 2.).0, "BAD");
}

#[test]
fn a_patroller_stops_at_a_node_that_asks_it_to_and_walks_on() {
    let open = Solid::fixture(&[]);
    let node = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect::<std::collections::BTreeMap<_, _>>();
    let chain = |middle: &[(&str, &str)]| {
        let at = [("classname", "info_helpernode"), ("origin", "150 0 0"), ("spawnflags", "16"), ("targetname", "b"), ("target", "c")];
        [
            node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("spawnflags", "16"), ("targetname", "a"), ("target", "b")]),
            node(&[&at[..], middle].concat()),
            node(&[("classname", "info_helpernode"), ("origin", "240 0 0"), ("spawnflags", "16"), ("targetname", "c")]),
        ]
    };
    let patrol = "state START\n{\n Behavior Patrol ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    // Starting on a node, it still walks the chain: arriving there is no reason to end.
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&chain(&[]));
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", Some(patrol));
    w.ents[id].origin = vec3(58., 0., 0.);
    run(&mut w, &mut assets, Some(&open), 8.);
    assert_eq!(master_state(&w, id), "DONE");
    assert!(w.ents[id].origin.distance(vec3(240., 0., 0.)) < 9., "{}", w.ents[id].origin);
    // How long it stood at the middle node, and in which clip.
    let stand = |middle: &[(&str, &str)]| {
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&chain(middle));
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("look", 20)], "", Some(patrol));
        let (mut stood, mut clips) = (0., std::collections::BTreeSet::new());
        for _ in 0..400 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            if w.ents[id].origin.distance(vec3(150., 0., 0.)) < 9. && body_clip(&w, id) != "walk" {
                stood += 0.05;
                clips.insert(body_clip(&w, id).to_owned());
            }
        }
        assert_eq!(master_state(&w, id), "DONE", "{} stood {stood}", w.ents[id].origin);
        assert!(w.ents[id].origin.distance(vec3(240., 0., 0.)) < 9., "went on to the end");
        (stood, clips.into_iter().collect::<Vec<_>>())
    };
    let (stood, clips) = stand(&[("wait", "3")]);
    assert!((2.8..3.5).contains(&stood) && clips == ["idle"], "{stood} {clips:?}");
    let (stood, clips) = stand(&[("wait", "3"), ("setnodeanim", "look")]);
    assert!((2.8..3.5).contains(&stood) && clips.contains(&"look".to_owned()), "{stood} {clips:?}");
    let (stood, clips) = stand(&[("waitforanim", "1"), ("setnodeanim", "look")]);
    assert!(stood > 0.3 && stood < 2.5 && clips.contains(&"look".to_owned()), "{stood} {clips:?}");
    let (stood, _) = stand(&[("setnodeanim", "look")]);
    assert!(stood < 0.1, "a clip alone doesn't stop it: {stood}");
}

#[test]
fn a_walker_fits_wherever_its_route_does() {
    // A gap 26 wide: the route search passes it, so the walk must too.
    let gap = Solid::fixture(&[(vec3(50., 13., -10.), vec3(80., 300., 200.)), (vec3(50., -300., -10.), vec3(80., -13., 200.))]);
    let goal = vec3(200., 0., 0.);
    assert!(crate::arena::actors::nav::Nav::clear(&gap, Vec3::ZERO, goal));
    let (mut w, mut assets) = world();
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", None);
    let actor = w.ents[id].actor.as_mut().unwrap();
    actor.play(&mut assets, "walk", true);
    actor.walk = Some(Walk { path: VecDeque::from([goal]), clip: "walk".into(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
    run(&mut w, &mut assets, Some(&gap), 5.);
    assert!(w.ents[id].origin.distance(goal) < 8., "{}", w.ents[id].origin);
}

#[test]
fn a_worker_plays_its_nodes_clip_there_and_a_patroller_does_not_stop_at_each_node() {
    let open = Solid::fixture(&[]);
    let node = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect::<std::collections::BTreeMap<_, _>>();
    let nodes = [
        node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("wait", "3"), ("spawnflags", "2")]),
        node(&[("classname", "info_helpernode"), ("origin", "0 300 0"), ("spawnflags", "16"), ("targetname", "a"), ("target", "b")]),
        node(&[("classname", "info_helpernode"), ("origin", "200 300 0"), ("spawnflags", "16"), ("targetname", "b"), ("target", "c")]),
        node(&[("classname", "info_helpernode"), ("origin", "400 300 0"), ("spawnflags", "16"), ("targetname", "c")]),
    ];
    let work = "state START\n{\n Behavior Work ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&nodes);
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
    run(&mut w, &mut assets, Some(&open), 2.);
    assert_eq!(body_clip(&w, id), "working_idle", "at the node: {}", w.ents[id].origin);
    assert_eq!(master_state(&w, id), "START", "working for the node's wait");
    run(&mut w, &mut assets, Some(&open), 2.5);
    assert_eq!(master_state(&w, id), "DONE");

    // A node with no wait is worked for ever (gamex86.dll `0x1005b0c4`).
    let forever = [node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("spawnflags", "2")])];
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&forever);
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
    run(&mut w, &mut assets, Some(&open), 30.);
    assert_eq!(body_clip(&w, id), "working_idle");
    assert_eq!(master_state(&w, id), "START", "still working");

    // One that waits for its clip is done when the clip ends once, and runs its threads.
    let once = [node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("waitforanim", "1"), ("setnodeentrythread", "arrived"), ("setnodeexitthread", "leaving"), ("spawnflags", "2")])];
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&once);
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
    let mut threads = Vec::new();
    for _ in 0..100 {
        w.time += 0.05;
        tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
        threads.extend(w.start_threads.drain(..).map(|(t, _)| t));
        if master_state(&w, id) == "DONE" {
            break;
        }
    }
    assert_eq!(master_state(&w, id), "DONE", "done when the clip ended");
    assert_eq!(threads, ["arrived", "leaving"]);

    let patrol = "state START\n{\n Behavior Patrol ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
    let (mut w, mut assets) = world();
    w.nav = crate::arena::actors::nav::Nav::from_entities(&nodes);
    w.ents[0].origin = vec3(-1000., 0., 0.);
    let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", Some(patrol));
    w.ents[id].origin = vec3(0., 290., 0.);
    let mut stops = 0;
    for _ in 0..200 {
        w.time += 0.05;
        tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
        let at_end = w.ents[id].origin.distance(vec3(400., 300., 0.)) < 8.;
        if master_state(&w, id) == "START" && w.time > 0.3 && !at_end && body_clip(&w, id) != "walk" {
            stops += 1;
        }
    }
    assert_eq!(stops, 0, "walked a to c without stopping");
    assert_eq!(master_state(&w, id), "DONE", "the chain's end ends the patrol: {}", w.ents[id].origin);
    assert!(w.ents[id].origin.distance(vec3(400., 300., 0.)) < 8.);
}

/// m5's small bugs jump at the player, come down beside them, and are done once down.
#[test]
fn a_character_leaps_at_its_enemy_and_lands_short_of_the_player() {
    let (mut w, mut assets) = world();
    let map = "state IDLE\n{\n behavior LeapToEnemy ( 65 )\n states\n {\n DONE : BEHAVIOR_DONE\n }\n}\nstate DONE\n{\n}\n";
    let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(map));
    w.ents[w.player].origin = w.ents[id].origin + vec3(120., 0., 0.);
    let player = w.player;
    w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
    let solid = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
    let start = w.ents[id].origin;
    let mut top = start.z;
    for _ in 0..60 {
        run(&mut w, &mut assets, Some(&solid), 0.051);
        top = top.max(w.ents[id].origin.z);
    }
    let end = w.ents[id].origin;
    assert!(top > start.z + 30., "never left the ground: {top}");
    assert!(end.x > start.x + 60., "went nowhere: {end:?}");
    assert!(end.distance(w.ents[player].origin) > 20., "came down in the player: {end:?}");
    assert_eq!(master_state(&w, id), "DONE");
}
