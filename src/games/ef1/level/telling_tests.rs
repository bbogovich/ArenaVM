//! TC-4 (R-EF-004): the dead are told nothing, and who tells them goes on.
use super::super::super::ibi::made::{affect, end, say, Block};
use super::super::kept_tests::{who, LISTS};
use super::super::tests::{Play, START};
use macroquad::prelude::vec3;

const ORDER: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "order"), ("usescript", "order")];

/// A script tells Ann to say "told"; she has these keys and is dead if `dies`.
fn order(name: &str, keys: &[(&'static str, &'static str)], dies: bool) -> Play {
    let ann = who(&[&[("npc_targetname", "ann"), ("origin", "300 0 24")], keys].concat());
    let scripts: Vec<(&str, Vec<Block>)> = vec![("order", vec![affect("ann", 56.), say(29, &["told"]), end()]), ("last", vec![])];
    let mut play = Play::with(name, &[START, ORDER, &ann], &scripts, LISTS);
    play.go(0.3);
    let id = play.world.ents.iter().position(|e| e.figure.is_some() && !e.removed).unwrap();
    play.world.ents[id].figure.as_mut().unwrap().state.dead = dies;
    play.world.fire_named("order", None);
    play.go(0.3);
    play
}
fn told(play: &Play) -> bool {
    play.world.centerprint.as_ref().is_some_and(|p| p.0 == "told")
}

#[test]
fn the_living_are_told() {
    assert!(told(&order("told-living", &[], false)));
}

#[test]
fn the_dead_are_told_nothing() {
    assert!(!told(&order("told-dead", &[], true)));
}

#[test]
fn the_dead_with_a_script_for_it_still_are() {
    assert!(told(&order("told-deathscript", &[("deathscript", "last")], true)));
}

/// The one who took the dead one's place is told instead.
#[test]
fn another_of_the_name_is_told() {
    let two: Vec<_> = ["300 0 24", "-300 0 24"].iter().map(|at| who(&[("npc_targetname", "ann"), ("origin", *at)])).collect();
    let scripts: Vec<(&str, Vec<Block>)> = vec![("order", vec![affect("ann", 56.), say(29, &["told"]), end()])];
    let mut play = Play::with("told-other", &[START, ORDER, &two[0], &two[1]], &scripts, LISTS);
    play.go(0.3);
    let first = play.world.ents.iter().position(|e| e.figure.is_some() && !e.removed && e.origin.distance(vec3(300., 0., 24.)) < 60.).unwrap();
    play.world.ents[first].figure.as_mut().unwrap().state.dead = true;
    play.world.fire_named("order", None);
    play.go(0.3);
    assert!(told(&play));
}
