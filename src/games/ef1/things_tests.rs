//! What a level's doors, triggers, counters, speakers and usable brushes do, past the scripts
//! themselves (R-EF-004.C2 and C3).
use super::super::ibi::made::{affect, end, number, text, wait, word};
use super::super::usable::Uses;
use super::tests::{Play, RUNNER, START};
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
