//! TC (R-EF-004): how a script has a character hold itself: head, turn, lean and face.
use super::super::ibi::made::{affect, end, number, text, Block};
use super::tests::{Play, RUNNER, START};
use crate::arena::script::figures::State;

/// Somebody standing about, after a script has said these to them.
fn after(name: &str, seconds: f32, asked: &[(&str, &str)]) -> (Play, usize) {
    let mut script: Vec<Block> = vec![affect("guard", 56.)];
    script.extend(asked.iter().map(|(key, value)| match value.parse::<f32>() {
        Ok(n) => (26, vec![text(key), number(n)]),
        Err(_) => (26, vec![text(key), text(value)]),
    }));
    script.push(end());
    let guard = [("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "300 0 24")];
    let list = [("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")];
    let mut play = Play::with(name, &[START, RUNNER, &guard], &[("a", script)], &list);
    play.go(seconds);
    let id = play.find("guard");
    (play, id)
}
fn state(play: &Play, id: usize) -> &State {
    &play.world.ents[id].figure.as_ref().unwrap().state
}

/// The head goes down by as much as was asked, as far as the neck lets it, and up again.
#[test]
fn a_head_is_held_down() {
    let (play, id) = after("down", 2., &[("SET_DPITCH", "20")]);
    assert!((state(&play, id).head.y + 20.).abs() < 0.1, "{}", state(&play, id).head);
    let (play, id) = after("up", 3., &[("SET_DPITCH", "-90")]);
    assert!((state(&play, id).head.y - 45.).abs() < 0.1, "no further than the neck goes");
    let (play, id) = after("level", 2., &[("SET_DPITCH", "20"), ("SET_DPITCH", "0")]);
    assert_eq!(state(&play, id).head.y, 0.);
}

#[test]
fn a_character_leans_until_told_otherwise() {
    let (mut play, id) = after("lean", 1., &[("SET_LEAN", "right")]);
    let (clips, since) = state(&play, id).leaning.clone().expect("leans");
    assert_eq!(clips, ["LEGS_LEAN_RIGHT1", "LEGS_CRLEAN_RIGHT1"]);
    let figure = play.world.ents[id].figure.as_mut().unwrap();
    figure.state.lean(Some(clips.clone()), 9.);
    assert_eq!(figure.state.leaning, Some((clips, since)), "it goes on leaning rather than begin again");
    let (play, id) = after("upright", 1., &[("SET_LEAN", "left"), ("SET_LEAN", "none")]);
    assert_eq!(state(&play, id).leaning, None);
}

#[test]
fn a_face_is_held_and_let_go() {
    let (play, id) = after("frown", 1., &[("SET_FACEFROWN", "2000")]);
    assert_eq!(state(&play, id).face.shows(play.world.time, false), 2);
    let (play, id) = after("no-frown", 1., &[("SET_FACEFROWN", "2000"), ("SET_FACEFROWN", "-1")]);
    assert_eq!(state(&play, id).face.shows(play.world.time, false), 0);
}

/// None of these is anything to a thing, nor counted as left undone.
#[test]
fn a_thing_has_no_bearing() {
    let mut script: Vec<Block> = vec![affect("crate", 56.)];
    script.extend(["SET_DPITCH", "SET_DYAW", "SET_LEAN", "SET_NO_RESPONSE", "SET_FACEFROWN"].map(|key| (26, vec![text(key), number(1.)])));
    script.push(end());
    let mut play = Play::new("thing", &[START, &[("classname", "func_static"), ("script_targetname", "crate")], RUNNER], &[("a", script)]);
    play.go(1.);
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}
