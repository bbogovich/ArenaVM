//! TC (R-EF-004): who is told something in the moment they are called does it once they are there.
use super::super::super::ibi::made::{affect, end, say, text, wait};
use super::super::tests::{Play, RUNNER, START};

const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")];
const ANN: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "ann"), ("targetname", "call"), ("origin", "300 0 24"), ("spawnscript", "own")];

/// Ann's own script gives her 55, and `later` after a second; the other, 9 at once and "done" after two.
fn told(name: &str, how: f32, calls: bool) -> Play {
    let own = vec![say(26, &["SET_HEALTH", "55"]), wait(1000.), say(26, &["SET_PARM1", "own"])];
    let mut tells = vec![affect("ann", how), say(26, &["SET_HEALTH", "9"]), wait(2000.), (26, vec![text("SET_PARM2"), text("done")]), end()];
    if calls {
        tells.insert(0, say(30, &["call"]));
    }
    Play::with(name, &[START, RUNNER, ANN], &[("a", tells), ("own", own)], LISTS)
}
fn ann(play: &Play) -> usize {
    let is = |e: &crate::arena::script::world::Ent| e.figure.is_some() && !e.removed && e.name == "ann";
    play.world.ents.iter().position(is).expect("Ann is there")
}

#[test]
fn who_is_called_does_what_they_are_told_next() {
    for (name, how, own) in [("anew", 56., None), ("besides", 55., Some("own"))] {
        let mut play = told(name, how, true);
        play.go(0.2);
        let id = ann(&play);
        assert_eq!(play.world.ents[id].figure.as_ref().unwrap().state.health, 9., "{name}: her own comes first");
        play.go(4.);
        assert_eq!(play.world.ents[id].key("parm2"), Some("done"), "{name}");
        assert_eq!(play.world.ents[id].key("parm1"), own, "{name}: what she did is dropped, or goes on");
    }
}

#[test]
fn who_is_told_before_being_called_does_not_hear_it() {
    let mut play = told("early", 56., false);
    play.go(3.);
    play.world.fire_named("call", None);
    play.go(4.);
    let id = ann(&play);
    let state = &play.world.ents[id].figure.as_ref().unwrap().state;
    assert_eq!((play.world.ents[id].key("parm2"), state.health), (None, 55.));
    assert_eq!(play.world.ents[id].key("parm1"), Some("own"), "her own script goes on");
}

/// The place has a name too, and does what it is told by that; a place that brings its last is gone.
#[test]
fn a_place_with_the_name_does_it_itself() {
    let place: Vec<(&str, &str)> = ANN.iter().map(|&(k, v)| (k, if k == "targetname" { "ann" } else { v })).collect();
    let tells = vec![affect("ann", 56.), wait(1000.), say(26, &["SET_PARM2", "place"]), end()];
    let mut play = Play::with("same", &[START, RUNNER, &place], &[("a", tells), ("own", vec![end()])], LISTS);
    let id = play.world.ents.iter().position(|e| e.name == "ann").unwrap();
    play.go(2.);
    assert_eq!(play.world.ents[id].key("parm2"), Some("place"));
}
