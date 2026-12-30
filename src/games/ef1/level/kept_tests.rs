//! What a save made in the middle of a script keeps, so that the script goes on as it would have.
use super::super::icarus::Host;
use super::super::ibi::made::{affect, end, say, wait, Block};
use super::tests::{Play, RUNNER, START};
use super::{Level, Scene};
use crate::arena::script::savestate;
use macroquad::prelude::Vec3;

pub(super) const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "MadeUp\n{\n height 60\n playerteam TEAM_A\n}\n")];
const WHO: [(&str, &str); 3] = [("classname", "NPC_Kind"), ("npc_type", "madeup"), ("spawnflags", "32")];

pub(super) fn who(more: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    WHO.iter().chain(more).copied().collect()
}
/// The same level begun anew with a save of this one read into it, less what older saves lack.
pub(super) fn read_back(play: &Play, entities: &[&[(&str, &str)]], scripts: &[(&str, Vec<Block>)], lacks: &[&str]) -> Play {
    let mut save = serde_json::to_value(savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
    for key in lacks {
        assert!(save["level_scripts"].as_object_mut().unwrap().remove(*key).is_some(), "{key}");
    }
    let mut back = Play::with("read-back", entities, scripts, LISTS);
    savestate::apply(&serde_json::from_value(save).unwrap(), &mut back.world, None, &mut back.assets);
    back.feet = play.feet;
    back.world.arsenal.forward = play.world.arsenal.forward;
    back
}
/// Whom scripts mean by a name.
fn meant(play: &mut Play, name: &str) -> Option<usize> {
    let mut state = play.world.stage.state.take().unwrap();
    let level = state.downcast_mut::<Level>().unwrap();
    let found = Scene { world: &mut play.world, assets: &mut play.assets, level, solid: None, trace: false }.find(name, 0);
    play.world.stage.state = Some(state);
    found
}

/// TC (R-EF-004.C5): a trigger that says whom it is for isn't called so itself: a script that sends
/// that character somewhere sends the character, in play as after a load.
#[test]
fn a_trigger_for_somebody_is_not_them() {
    let ann = who(&[("npc_targetname", "ann"), ("origin", "-200 0 24")]);
    let entities = [
        START,
        RUNNER,
        &[("classname", "trigger_once"), ("npc_targetname", "ann"), ("origin", "0 400 0")][..],
        &ann,
        &[("classname", "waypoint"), ("targetname", "there"), ("origin", "-200 200 24")],
    ];
    let scripts = [("a", vec![affect("ann", 56.), say(41, &["go"]), say(26, &["navgoal", "there"]), end(), say(42, &["go"]), say(23, &["go"]), say(29, &["there"]), end()])];
    let mut play = Play::with("for-ann", &entities, &scripts, LISTS);
    play.go(0.5);
    let id = play.world.ents.iter().position(|e| e.figure.is_some()).unwrap();
    assert_eq!(meant(&mut play, "ann"), Some(id));
    assert!(play.world.ents[id].figure.as_ref().unwrap().state.walk.is_some() && play.world.centerprint.is_none(), "on the way");
    for lacks in [&[][..], &["names"]] {
        let mut back = read_back(&play, &entities, &scripts, lacks);
        assert_eq!(meant(&mut back, "ann"), Some(id));
        back.go(4.);
        assert_eq!(back.world.centerprint.as_ref().map(|p| p.0.as_str()), Some("there"));
    }
}

/// TC (R-EF-004.C5): of several called the same, a load means the one that was meant before.
#[test]
fn a_name_means_the_same_one_after_a_load() {
    let (first, second) = (who(&[("npc_targetname", "ann"), ("origin", "-200 0 24")]), who(&[("npc_targetname", "ann"), ("origin", "-200 300 24")]));
    let caller = who(&[("npc_targetname", "ann"), ("targetname", "call"), ("origin", "-200 -300 24")]);
    let thing: &[(&str, &str)] = &[("classname", "func_static"), ("script_targetname", "ann"), ("origin", "0 0 9")];
    let entities = [START, thing, &first, &second, &caller];
    let mut play = Play::with("anns", &entities, &[], LISTS);
    play.go(0.2);
    play.world.fire_named("call", None);
    play.go(0.2);
    let ann = meant(&mut play, "ann");
    let mut back = read_back(&play, &entities, &[], &[]);
    assert_eq!(meant(&mut back, "ann"), ann);
    // A save from before the names were kept is still read.
    assert!(meant(&mut read_back(&play, &entities, &[], &["names"]), "ann").is_some());
}

/// TC-2 (R-EF-009.C1): one who is there is meant before one of the name still to come, whichever the
/// map has first, in unbroken play as after a load.
#[test]
fn one_there_is_meant_before_one_to_come_after_a_load_too() {
    let to_come = who(&[("npc_targetname", "ann"), ("targetname", "call"), ("origin", "-200 -300 24")]);
    let there = who(&[("npc_targetname", "ann"), ("origin", "-200 0 24")]);
    let entities = [START, &to_come[..], &there];
    let mut play = Play::with("ann-to-come", &entities, &[], LISTS);
    play.go(0.2);
    let ann = meant(&mut play, "ann");
    assert!(ann.is_some_and(|id| play.world.ents[id].origin.y == 0.), "the one there");
    for lacks in [&[][..], &["names"]] {
        assert_eq!(meant(&mut read_back(&play, &entities, &[], lacks), "ann"), ann);
    }
}

/// TC (R-EF-004.C5): who waits to come unseen comes once after a load, set off again meanwhile or not.
#[test]
fn one_waiting_to_be_unseen_comes_once_after_a_load() {
    let late = who(&[("npc_targetname", "late"), ("targetname", "call"), ("spawnflags", "2080"), ("count", "2"), ("origin", "400 0 24")]);
    let late: Vec<_> = late.into_iter().filter(|(k, v)| *k != "spawnflags" || *v != "32").collect();
    let entities = [START, &late[..]];
    let mut play = Play::with("late", &entities, &[], LISTS);
    play.world.arsenal.forward = Vec3::X;
    play.feet = Vec3::ZERO;
    play.go(0.2);
    play.world.fire_named("call", None);
    play.go(1.5);
    let mut back = read_back(&play, &entities, &[], &[]);
    let here = |play: &Play| play.world.ents.iter().filter(|e| e.figure.is_some() && !e.removed).count();
    for play in [&mut play, &mut back] {
        play.world.fire_named("call", None);
        play.go(1.5);
        assert_eq!(here(play), 0, "faced");
        play.world.arsenal.forward = -Vec3::X;
        play.go(2.5);
        assert_eq!(here(play), 1);
        // Out of the way of another.
        play.world.ents.iter_mut().filter(|e| e.figure.is_some()).for_each(|e| e.origin.y = 300.);
        play.go(2.5);
        assert_eq!(here(play), 1, "only once");
    }
}
