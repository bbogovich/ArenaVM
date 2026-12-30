use super::super::super::ibi::made::{affect, end, say, Block};
use super::super::kept_tests::{read_back, who, LISTS};
use super::super::tests::{Play, START};
use macroquad::prelude::{vec3, Vec3};

type Keys = Vec<(&'static str, &'static str)>;
const HIT: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "hit"), ("usescript", "a"), ("count", "-1")];
/// In the trigger.
const IN: Vec3 = vec3(30., 0., 0.);

fn trigger(more: &[(&'static str, &'static str)]) -> Keys {
    [("classname", "trigger_once"), ("model", "*1"), ("target", "hit")].iter().chain(more).copied().collect()
}
fn hits() -> Vec<(&'static str, Vec<Block>)> {
    vec![("a", vec![say(29, &["off"])])]
}
/// A level with the trigger and one character called Ann, both away from it.
fn play(name: &str, keys: &[(&'static str, &'static str)], ann: &[(&'static str, &'static str)]) -> Play {
    let ann = who(&[&[("npc_targetname", "ann"), ("origin", "-300 0 24")], ann].concat());
    let mut play = Play::with(name, &[START, HIT, &trigger(keys), &ann], &hits(), LISTS);
    play.go(0.3);
    assert!(!off(&play), "{keys:?} with nobody in it");
    play
}
fn off(play: &Play) -> bool {
    play.world.centerprint.as_ref().is_some_and(|p| p.0 == "off")
}
fn ann(play: &Play) -> usize {
    play.world.ents.iter().position(|e| e.figure.is_some() && !e.removed).unwrap()
}
/// Whether the player sets it off, and whether Ann does.
fn sets_off(keys: &[(&'static str, &'static str)], about: &[(&'static str, &'static str)]) -> (bool, bool) {
    let mut by_player = play("by-player", keys, about);
    by_player.feet = IN;
    by_player.go(0.5);
    let mut by_ann = play("by-ann", keys, about);
    let id = ann(&by_ann);
    by_ann.world.ents[id].origin = IN + Vec3::Z * 24.;
    by_ann.go(0.5);
    if off(&by_ann) {
        let touched = by_ann.world.ents.iter().find(|e| e.class == "trigger_once").unwrap();
        assert_eq!(touched.activator(), Some(id), "whoever touches it is who did it");
    }
    (off(&by_player), off(&by_ann))
}

/// TC-22 (R-EF-004.C38): a trigger with a name goes off for the one called so and nobody else.
#[test]
fn a_trigger_with_a_name_is_for_that_one() {
    for name in ["ann", "ANN"] {
        assert_eq!(sets_off(&[("npc_targetname", name)], &[]), (false, true), "{name}");
        assert_eq!(sets_off(&[("npc_targetname", name), ("spawnflags", "16")], &[]), (false, true), "{name}");
    }
    assert_eq!(sets_off(&[("npc_targetname", "bob")], &[]), (false, false));
    assert_eq!(sets_off(&[("npc_targetname", "munro")], &[]), (true, false));
}

/// TC-22 (R-EF-004.C38): its flags say whether it is for the player, for characters or for both.
#[test]
fn a_triggers_flags_say_whether_it_is_for_characters() {
    assert_eq!(sets_off(&[], &[]), (true, true));
    assert_eq!(sets_off(&[("spawnflags", "16")], &[]), (false, true));
    assert_eq!(sets_off(&[("spawnflags", "1")], &[]), (true, false));
    assert_eq!(sets_off(&[("spawnflags", "17")], &[]), (true, false));
    // The player's own doesn't look at the name.
    assert_eq!(sets_off(&[("spawnflags", "1"), ("npc_targetname", "ann")], &[]), (true, false));
    assert_eq!(sets_off(&[("spawnflags", "128"), ("npc_targetname", "ann")], &[]), (false, false), "off");
}

/// TC-22 (R-EF-004.C38): one for a side is for that side alone.
#[test]
fn a_trigger_for_a_side_is_for_no_other() {
    assert_eq!(sets_off(&[("team", "a")], &[]), (false, true));
    assert_eq!(sets_off(&[("team", "borg")], &[]), (false, false));
    assert_eq!(sets_off(&[("team", "starfleet")], &[]), (true, false));
}

/// TC-22 (R-EF-004.C38): one that wants to be faced looks at which way the character faces.
#[test]
fn a_character_has_to_face_right_too() {
    let keys = [("spawnflags", "18"), ("angle", "90")];
    assert!(sets_off(&keys, &[("angle", "90")]).1);
    assert!(!sets_off(&keys, &[("angle", "180")]).1);
}

/// TC-22 (R-EF-004.C38): the dead set nothing off.
#[test]
fn the_dead_set_no_trigger_off() {
    let mut play = play("dead", &[], &[]);
    let id = ann(&play);
    play.world.hurt(id, 100_000., None);
    play.world.ents[id].origin = IN + Vec3::Z * 24.;
    play.go(0.5);
    assert!(!off(&play));
}

/// TC-22 (R-EF-004.C38): one whom a script sends through sets it off on the way, after a load as
/// before, and so does one who only comes later.
#[test]
fn who_walks_through_or_comes_later_sets_it_off() {
    let runner: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "b")];
    let there: &[(&str, &str)] = &[("classname", "waypoint"), ("targetname", "there"), ("origin", "300 0 24")];
    let mut scripts = hits();
    scripts.push(("b", vec![affect("ann", 56.), say(26, &["navgoal", "there"]), end()]));
    let ann_there = who(&[("npc_targetname", "ann"), ("origin", "-300 0 24")]);
    let named = trigger(&[("npc_targetname", "Ann"), ("spawnflags", "16")]);
    let entities = [START, HIT, runner, there, &named[..], &ann_there];
    let mut walk = Play::with("walks", &entities, &scripts, LISTS);
    walk.go(0.5);
    let mut back = read_back(&walk, &entities, &scripts, &[]);
    for play in [&mut walk, &mut back] {
        assert!(!off(play), "on the way");
        play.go(6.);
        assert!(off(play));
    }

    let late = who(&[("npc_targetname", "ann"), ("targetname", "call"), ("origin", "30 0 24")]);
    let mut late = Play::with("comes", &[START, HIT, &named, &late], &hits(), LISTS);
    late.go(0.5);
    assert!(!off(&late), "still to come");
    late.world.fire_named("call", None);
    late.go(0.5);
    assert!(off(&late));
}

/// TC-22 (R-EF-004.C38): checks that go everywhere as the player leave out what isn't for him.
#[test]
fn only_the_players_triggers_are_places_to_go() {
    let spots = |keys: &[(&'static str, &'static str)]| play("spots", keys, &[]).world.trigger_spots().len();
    assert_eq!((spots(&[]), spots(&[("npc_targetname", "ann")]), spots(&[("spawnflags", "16")])), (1, 0, 0));
}
