//! TC (R-EF-004): the scripts of the dead and the gone end, but for those that are about it.
use super::super::super::ibi::made::{end, number, say, text, Block};
use super::super::tests::{Play, START};
use crate::arena::script::fighters::Told;

const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")];

/// Someone whose script says "on" again a second after it began, and what they run on dying.
fn one(name: &str, dies: &[(&str, &str)]) -> (Play, usize) {
    let mut who = vec![("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "ann"), ("origin", "300 0 24"), ("spawnscript", "goes")];
    who.extend(dies);
    let goes: Vec<Block> = vec![(23, vec![number(1000.)]), say(29, &["on"]), end()];
    let last: Vec<Block> = vec![(26, vec![text("SET_PARM1"), text("last")]), end()];
    let mut play = Play::with(name, &[START, &who], &[("goes", goes), ("last", last)], LISTS);
    play.go(0.2);
    let id = play.find("ann");
    (play, id)
}
fn went_on(play: &Play) -> bool {
    play.world.centerprint.as_ref().is_some_and(|p| p.0 == "on")
}
fn ran_last(play: &Play, id: usize) -> bool {
    play.world.ents[id].key("parm1") == Some("last")
}

#[test]
fn a_living_ones_script_goes_on() {
    let (mut play, _) = one("lives", &[]);
    play.go(1.5);
    assert!(went_on(&play));
}

#[test]
fn the_dead_do_nothing_more() {
    let (mut play, id) = one("dies", &[]);
    play.world.stage.harmed.push((id, true));
    play.go(1.5);
    assert!(!went_on(&play));
}

#[test]
fn a_script_for_dying_runs_and_the_others_with_it() {
    let (mut play, id) = one("deathscript", &[("deathscript", "last")]);
    play.world.stage.harmed.push((id, true));
    play.go(1.5);
    assert!(ran_last(&play, id) && went_on(&play));
}

/// The script for one whom their own side killed keeps the rest going only if they did.
#[test]
fn a_script_for_dying_by_ones_own_counts_only_then() {
    let (mut play, id) = one("ff", &[("ffdeathscript", "last")]);
    play.world.stage.told.push((id, Told::KilledByOwn));
    play.world.stage.harmed.push((id, true));
    play.go(1.5);
    assert!(ran_last(&play, id) && went_on(&play));

    let (mut play, id) = one("not-ff", &[("ffdeathscript", "last")]);
    play.world.stage.harmed.push((id, true));
    play.go(1.5);
    assert!(!ran_last(&play, id) && !went_on(&play));
}

#[test]
fn who_is_removed_does_nothing_more() {
    let (mut play, id) = one("gone", &[("deathscript", "last")]);
    play.world.ents[id].removed = true;
    play.go(1.5);
    assert!(!went_on(&play));
}
