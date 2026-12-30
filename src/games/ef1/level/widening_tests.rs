//! TC (R-EF-004): scripts make a character wider where there is room.
use super::super::super::ibi::made::{affect, end, number, say, text};
use super::super::tests::{Play, RUNNER, START};
use macroquad::prelude::Vec3;

const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")];
const GUARD: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "300 0 24")];
const OTHER: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "other"), ("origin", "340 0 24")];

/// The guard is made so wide, and the script says "done" once that is so.
fn asked(key: &str, width: f32) -> (Play, usize, usize) {
    let sets = (26, vec![text(key), number(width)]);
    let script = vec![affect("guard", 56.), say(41, &["it"]), sets, end(), say(42, &["it"]), say(23, &["it"]), say(29, &["done"]), end()];
    let mut play = Play::with("widens", &[START, RUNNER, GUARD, OTHER], &[("a", script)], LISTS);
    play.go(1.);
    let (one, other) = (play.find("guard"), play.find("other"));
    (play, one, other)
}
fn width(play: &Play, id: usize) -> f32 {
    play.world.ents[id].figure.as_ref().unwrap().state.half_width
}

#[test]
fn one_grows_once_there_is_room() {
    for key in ["SET_WIDTH", "SET_PLAYER_WIDTH"] {
        let (mut play, one, other) = asked(key, 30.);
        assert!(width(&play, one) < 30. && play.world.centerprint.is_none(), "{key}: somebody is in the way");
        play.world.ents[other].origin += Vec3::Y * 200.;
        play.go(0.2);
        assert_eq!(width(&play, one), 30.);
        assert!(play.world.centerprint.is_some(), "{key}: the script goes on");
    }
}

#[test]
fn one_shrinks_at_once_and_never_below_nought() {
    let (play, one, _) = asked("SET_WIDTH", 8.);
    assert_eq!(width(&play, one), 8.);
    let (play, one, other) = asked("SET_WIDTH", -5.);
    assert_eq!(width(&play, one), width(&play, other));
    assert!(play.world.centerprint.is_some());
}
