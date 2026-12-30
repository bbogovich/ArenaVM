//! What a level's doors, triggers, counters, speakers and usable brushes do, past the scripts
//! themselves (R-EF-004.C2 and C3).
use super::super::ibi::made::{affect, end, number, text, wait, word};
use super::super::usable::Uses;
use super::tests::{Play, RUNNER, START};
use crate::arena::approach::{OPENED, SHUT, STARTED};
use crate::arena::script::world::Event;
use macroquad::prelude::{vec3, Vec3};

/// In the slab that is the one brush model.
const INSIDE: Vec3 = vec3(32., 0., 0.);

#[test]
fn a_counter_fires_its_second_target_until_it_is_full() {
    let counter = &[("classname", "target_counter"), ("targetname", "count"), ("count", "3"), ("target", "done"), ("target2", "each")][..];
    let each = &[("classname", "func_usable"), ("targetname", "each")][..];
    let done = &[("classname", "func_usable"), ("targetname", "done")][..];
    let mut play = Play::new("counter", &[START, counter, each, done], &[]);
    let (each, done) = (play.find("each"), play.find("done"));
    for (hidden_each, hidden_done) in [(true, false), (false, false), (false, true), (false, true)] {
        play.world.fire_named("count", None);
        play.go(0.2);
        assert_eq!((play.world.ents[each].hidden, play.world.ents[done].hidden), (hidden_each, hidden_done));
    }
}

#[test]
fn a_trigger_with_a_way_is_for_one_who_faces_it() {
    let trigger = &[("classname", "trigger_multiple"), ("model", "*1"), ("angle", "90"), ("spawnflags", "2"), ("target", "field")][..];
    let field = &[("classname", "func_usable"), ("targetname", "field")][..];
    let mut play = Play::new("facing", &[START, trigger, field], &[]);
    let field = play.find("field");
    play.feet = INSIDE;
    play.world.arsenal.forward = vec3(0., -1., 0.);
    play.go(0.2);
    assert!(!play.world.ents[field].hidden, "facing away");
    play.world.arsenal.forward = vec3(0., 1., 0.);
    play.go(0.1);
    assert!(play.world.ents[field].hidden);
}

#[test]
fn a_hurt_brush_takes_its_damage_and_is_switched_by_its_use() {
    let hurt = &[("classname", "trigger_hurt"), ("model", "*1"), ("targetname", "beam"), ("dmg", "7"), ("spawnflags", "19")][..];
    let mut play = Play::new("hurt", &[START, hurt], &[]);
    play.feet = INSIDE;
    play.go(0.5);
    assert_eq!(play.world.player_health, 100., "flag 1 starts it off");
    play.world.fire_named("beam", None);
    play.go(0.5);
    assert_eq!(play.world.player_health, 93., "once a second with flag 16");
    play.go(1.);
    assert_eq!(play.world.player_health, 86.);
    play.world.fire_named("beam", None);
    play.go(2.);
    assert_eq!(play.world.player_health, 86.);
}

#[test]
fn a_hurt_brush_that_starts_off_is_switched_on_by_an_activator() {
    let hurt = &[("classname", "trigger_hurt"), ("model", "*1"), ("targetname", "beam"), ("dmg", "7"), ("spawnflags", "13")][..];
    let on = &[("classname", "target_activate"), ("targetname", "on"), ("target", "beam")][..];
    let mut play = Play::new("activate", &[START, hurt, on], &[]);
    play.feet = INSIDE;
    play.go(0.3);
    assert_eq!(play.world.player_health, 100.);
    play.world.fire_named("on", None);
    play.go(0.3);
    assert!(play.world.player_health < 100.);
}

#[test]
fn a_trigger_with_flag_128_waits_for_an_activator_whatever_it_does() {
    let hurt = &[("classname", "trigger_hurt"), ("model", "*1"), ("targetname", "beam"), ("dmg", "7"), ("spawnflags", "128")][..];
    let on = &[("classname", "target_activate"), ("targetname", "on"), ("target", "beam")][..];
    let mut play = Play::new("inactive", &[START, hurt, on], &[]);
    play.feet = INSIDE;
    play.go(0.3);
    assert_eq!(play.world.player_health, 100.);
    play.world.fire_named("on", None);
    play.go(0.3);
    assert!(play.world.player_health < 100.);
}

#[test]
fn a_speaker_with_a_group_says_one_of_it() {
    let speaker = &[("classname", "target_speaker"), ("targetname", "talk"), ("soundgroup", "sound/voice/talk%d.wav"), ("sounds", "3"), ("wait", "5")][..];
    let mut play = Play::new("group", &[START, speaker], &[]);
    let said = |play: &Play| play.world.events.iter().filter_map(|e| if let Event::Sound(path, _) = e { Some(path.clone()) } else { None }).collect::<Vec<_>>();
    play.world.fire_named("talk", None);
    play.go(0.2);
    play.world.fire_named("talk", None);
    play.go(0.2);
    let heard = said(&play);
    assert_eq!(heard.len(), 1, "not again within its wait");
    assert!(["1", "2", "3"].iter().any(|n| heard[0] == format!("sound/voice/talk{n}.wav")), "{heard:?}");
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

#[test]
fn a_script_moves_a_door_of_the_map() {
    let door = &[("classname", "func_door"), ("targetname", "gate"), ("script_targetname", "gate"), ("model", "*1")][..];
    let up = &[("classname", "ref_tag"), ("targetname", "up"), ("origin", "0 0 90")][..];
    let script = vec![affect("gate", 56.), (21, vec![word(49), text("up"), number(54.), word(14), number(0.), number(0.), number(0.), number(500.)]), end(), wait(100.)];
    let mut play = Play::new("door", &[START, RUNNER, door, up], &[("a", script)]);
    play.go(0.3);
    let moved = play.world.events.iter().find_map(|e| if let Event::MoveDoor(model, by, over) = e { Some((*model, *by, *over)) } else { None });
    assert_eq!(moved, Some((1, vec3(0., 0., 90.), 0.5)));
    assert!(!play.world.deferred.keys().any(|k| k.contains("door")), "{:?}", play.world.deferred);
}

/// The player in front of the slab, looking at it.
fn before_it(play: &mut Play) {
    play.feet = vec3(32., -30., 0.);
    play.world.arsenal.forward = vec3(0., 1., 0.);
    play.go(0.1);
}
fn press(play: &mut Play) {
    play.world.tick(0.05, play.feet, true);
    play.go(0.1);
}

#[test]
fn a_usable_brush_is_used_by_hand_and_waits() {
    let panel = &[("classname", "func_usable"), ("targetname", "panel"), ("model", "*1"), ("spawnflags", "136"), ("wait", "2"), ("target", "field")][..];
    let field = &[("classname", "func_usable"), ("targetname", "field")][..];
    let mut play = Play::new("hand", &[START, panel, field], &[]);
    let field = play.find("field");
    before_it(&mut play);
    press(&mut play);
    assert!(play.world.ents[field].hidden);
    press(&mut play);
    assert!(play.world.ents[field].hidden, "not again within its wait");
    play.go(2.);
    press(&mut play);
    assert!(!play.world.ents[field].hidden);
}

#[test]
fn a_usable_brush_without_the_flag_is_not_for_a_hand() {
    let panel = &[("classname", "func_usable"), ("model", "*1"), ("spawnflags", "8"), ("target", "field")][..];
    let field = &[("classname", "func_usable"), ("targetname", "field")][..];
    let mut play = Play::new("nohand", &[START, panel, field], &[]);
    let field = play.find("field");
    before_it(&mut play);
    press(&mut play);
    assert!(!play.world.ents[field].hidden);
}

#[test]
fn a_usable_brush_with_health_goes_by_hits() {
    let tile = &[("classname", "func_usable"), ("targetname", "tile"), ("model", "*1"), ("health", "10")][..];
    let mut play = Play::new("health", &[START, tile], &[]);
    let tile = play.find("tile");
    play.world.stage.struck.push((tile, 4.));
    play.go(0.1);
    assert!(play.world.ents[tile].hidden, "every hit uses it");
    play.world.stage.struck.push((tile, 6.));
    play.go(0.1);
    assert!(!play.world.ents[tile].hidden);
}

#[test]
fn a_used_up_wait_is_for_good() {
    let panel = &[("classname", "func_usable"), ("targetname", "panel"), ("spawnflags", "8")][..];
    let mut play = Play::new("once", &[START, panel], &[]);
    let id = play.find("panel");
    let mut uses = Uses::default();
    assert_eq!(uses.use_one(&mut play.world, id), Some(true));
    play.world.time += 1000.;
    assert_eq!(uses.use_one(&mut play.world, id), None);
}

#[test]
fn a_script_gives_a_used_up_brush_its_health_back() {
    let tile = &[("classname", "func_usable"), ("targetname", "tile"), ("script_targetname", "tile"), ("model", "*1"), ("health", "10")][..];
    let script = vec![wait(500.), affect("tile", 56.), (26, vec![text("SET_HEALTH"), number(10.)]), end(), wait(100.)];
    let mut play = Play::new("healed", &[START, RUNNER, tile], &[("a", script)]);
    let tile = play.find("tile");
    play.world.stage.struck.push((tile, 10.));
    play.go(0.1);
    assert!(play.world.ents[tile].hidden);
    play.go(1.);
    play.world.stage.struck.push((tile, 1.));
    play.go(0.1);
    assert!(!play.world.ents[tile].hidden, "it takes hits again");
    assert!(!play.world.deferred.keys().any(|k| k.contains("SET_HEALTH")), "{:?}", play.world.deferred);
}

/// TC-3 (R-EF-007.C13): what a script gives the player stops at the most the player may have.
#[test]
fn a_script_gives_the_player_no_more_than_they_may_have() {
    let given = |key: &str, amount: f32| vec![wait(200.), affect("munro", 56.), (26, vec![text(key), number(amount)]), end(), wait(100.)];
    let mut play = Play::new("doctor", &[START, RUNNER], &[("a", given("SET_HEALTH", 999.))]);
    play.world.player_health = 40.;
    play.go(0.5);
    assert_eq!(play.world.player_health, 100.);
    let mut play = Play::new("less", &[START, RUNNER], &[("a", given("SET_HEALTH", 50.))]);
    play.go(0.5);
    assert_eq!(play.world.player_health, 50.);
    let mut play = Play::new("vest", &[START, RUNNER], &[("a", given("SET_ARMOR", 200.))]);
    play.go(0.5);
    assert_eq!(play.world.arsenal.armor, 100.);
}

/// TC-8 (R-EF-004.C14): a script turns a door about its own point, and back again.
#[test]
fn a_script_turns_a_door() {
    let door = &[("classname", "func_door"), ("model", "*1"), ("targetname", "lid"), ("origin", "5 0 0")][..];
    let turn = |pitch: f32| vec![affect("lid", 56.), (22, vec![word(14), number(pitch), number(0.), number(0.), number(100.)]), end()];
    let mut play = Play::new("turn", &[START, door, RUNNER], &[("a", turn(70.))]);
    let lid = play.find("lid");
    play.go(0.5);
    let turned = |play: &Play| play.world.ents[lid].rotation.to_axis_angle().1.to_degrees();
    assert!((turned(&play) - 70.).abs() < 0.1, "{}", turned(&play));
    assert_eq!(play.world.ents[lid].origin, vec3(5., 0., 0.));
    assert!(!play.world.deferred.keys().any(|k| k.contains("turned")));
    // Back to none, which a move often carries and changes nothing on a door at rest.
    play.world.send(lid, None, Some(Vec3::ZERO), 0.);
    assert_eq!(turned(&play), 0.);
}

/// TC-9 (R-EF-004.C15): firing a door doesn't fire its `target`; starting to open does, and
/// getting open and shut fire `opentarget` and `closetarget`. Only a team's first `target` counts.
#[test]
fn a_door_fires_its_targets_as_it_opens_and_shuts() {
    let first = &[("classname", "func_door"), ("model", "*0"), ("team", "bay"), ("targetname", "gate"), ("target", "began"), ("opentarget", "opened"), ("closetarget", "shut")][..];
    let second = &[("classname", "func_door"), ("model", "*1"), ("team", "bay"), ("target", "never")][..];
    let usable = |name: &'static str| [("classname", "func_usable"), ("targetname", name)];
    let (began, opened, shut, never) = (usable("began"), usable("opened"), usable("shut"), usable("never"));
    let mut play = Play::new("doorways", &[START, first, second, &began, &opened, &shut, &never], &[]);
    let [began, opened, shut, never] = ["began", "opened", "shut", "never"].map(|n| play.find(n));
    let hidden = |play: &Play| [began, opened, shut, never].map(|id| play.world.ents[id].hidden);
    play.world.fire_named("gate", None);
    play.go(0.2);
    assert_eq!(hidden(&play), [false; 4]);
    play.world.stage.doors.extend([(0, STARTED), (1, STARTED)]);
    play.go(0.1);
    assert_eq!(hidden(&play), [true, false, false, false]);
    play.world.stage.doors.push((0, OPENED));
    play.go(0.1);
    assert_eq!(hidden(&play), [true, true, false, false]);
    play.world.stage.doors.push((0, SHUT));
    play.go(0.1);
    assert_eq!(hidden(&play), [true, true, true, false]);
}

/// TC-10 (R-EF-004.C16): `target2` is fired once nobody has touched the trigger for `speed`
/// seconds, 1 if unset; until then the trigger does nothing more.
#[test]
fn a_trigger_fires_its_second_target_once_left_alone() {
    let trigger = &[("classname", "trigger_multiple"), ("model", "*1"), ("target", "on"), ("target2", "off"), ("wait", "-1")][..];
    let on = &[("classname", "func_usable"), ("targetname", "on")][..];
    let off = &[("classname", "func_usable"), ("targetname", "off")][..];
    let mut play = Play::new("second", &[START, trigger, on, off], &[]);
    let (on, off) = (play.find("on"), play.find("off"));
    play.feet = INSIDE;
    play.go(3.);
    assert!(play.world.ents[on].hidden && !play.world.ents[off].hidden, "stood in, it waits");
    play.feet = vec3(1000., 0., 0.);
    play.go(0.8);
    assert!(!play.world.ents[off].hidden, "not a second yet");
    play.go(0.4);
    assert!(play.world.ents[off].hidden);
    // And it goes off again, whatever its `wait` says.
    play.feet = INSIDE;
    play.go(0.1);
    assert!(!play.world.ents[on].hidden);
}

/// TC-10 (R-EF-003.C9), TC-4 (R-EF-009.C9): a brush that breaks goes when its health is spent or
/// something sets it off, sets its targets off once, is heard as its material, and stays gone in a
/// saved game.
#[test]
fn a_breakable_brush_breaks_by_hits_and_by_its_name() {
    let pane = &[("classname", "func_breakable"), ("targetname", "pane"), ("model", "*1"), ("health", "10"), ("material", "1"), ("target", "field")][..];
    let grate = &[("classname", "func_breakable"), ("targetname", "grate"), ("model", "*1"), ("spawnflags", "1"), ("health", "10")][..];
    let kept = &[("classname", "func_breakable"), ("targetname", "kept"), ("model", "*1"), ("spawnflags", "64"), ("health", "10")][..];
    let field = &[("classname", "func_usable"), ("targetname", "field")][..];
    let all = [START, pane, grate, kept, field];
    let mut play = Play::new("shatters", &all, &[]);
    let [pane, grate, kept, field] = ["pane", "grate", "kept", "field"].map(|n| play.find(n));
    play.go(0.1);
    // The made maps have no brushes to take a box from.
    play.world.ents[pane].volume = Some((vec3(0., 0., 0.), vec3(64., 8., 64.)));
    let gone = |play: &Play, id: usize| (play.world.ents[id].removed, play.world.ents[id].solid);
    for (hit, broke) in [(6., (false, true)), (6., (true, false))] {
        play.world.stage.struck.push((pane, hit));
        play.go(0.1);
        assert_eq!(gone(&play, pane), broke);
        assert_eq!(play.world.ents[field].hidden, broke.0, "its target goes off as it breaks");
    }
    assert!(play.world.events.iter().any(|e| matches!(e, Event::Sound(p, _) if p.contains("glassbreak"))));
    assert!(play.world.ents[grate].durability.is_none(), "flag 1: no hit counts");
    play.world.fire_named("grate", None);
    play.world.fire_named("kept", None);
    play.go(0.1);
    assert_eq!((gone(&play, grate), gone(&play, kept)), ((true, false), (false, true)));
    play.world.stage.struck.push((kept, 10.));
    play.go(0.1);
    assert_eq!(gone(&play, kept), (true, false), "flag 64: hits break it all the same");
}

/// TC-1 (R-EF-009.C1, C2): from the level New Game starts, each level's exits name levels the data
/// has, and lead to the last. Side ways, to the brig and the holodeck programs, begin with `_`.
#[test]
#[ignore = "Requires ARENAVM_EF_DATA pointing to the user's Elite Force BaseEF folder"]
fn every_exit_leads_on_to_the_last_level() {
    let mut assets = crate::assets::Assets::open(std::path::Path::new(&std::env::var("ARENAVM_EF_DATA").unwrap())).unwrap();
    let mut order = Vec::new();
    let mut next = vec![super::super::skill::NEW_GAME.first_map.to_owned()];
    while let Some(name) = next.pop() {
        if order.contains(&name) {
            continue;
        }
        let bytes = assets.read(&format!("maps/{name}.bsp")).unwrap_or_else(|_| panic!("{name}, after {order:?}"));
        let level = crate::bsp::Bsp::parse(&bytes).unwrap();
        order.push(name);
        let exits = level.entities.iter().filter(|e| e.get("classname").is_some_and(|c| c == "target_level_change"));
        next.extend(exits.filter_map(|e| e.get("mapname")).map(|n| n.to_ascii_lowercase()).filter(|n| !n.starts_with('_') && n != "brig"));
    }
    println!("{order:?}");
    assert_eq!((order.len(), order[3].as_str(), order.last().map(String::as_str)), (45, "voy1", Some("voy20")));
}
