//! TC (R-EF-006): the player says something to one of his side before he is answered.
use super::super::super::ibi::made::{affect, end, say, text, wait, Block};
use super::super::tests::{Play, START};
use super::super::*;
use super::line;
use crate::arena::script::figures;
use crate::arena::script::world::Event;
use macroquad::prelude::Vec3;

const LISTS: &[(&str, &str)] = &[
    ("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n rank ensign\n}\ndrone\n{\n playerteam borg\n}\n"),
    ("sound/voice/munro/misc/hey1.mp3", ""),
    ("sound/voice/munro/misc/hey2.mp3", ""),
    ("sound/voice/munro/misc/excuseme1.mp3", ""),
    ("sound/voice/munro/misc/excuseme2.mp3", ""),
    ("sound/voice/munro/misc/crewman.mp3", ""),
];

/// Someone the player may use, whose script prints "yes?", and the player with his hand on them.
fn met(name: &str, kind: &str, usescript: &str) -> (Play, usize) {
    let who = [("classname", "NPC_Kind"), ("npc_type", kind), ("npc_targetname", "ann"), ("origin", "50 0 24"), ("usescript", usescript)];
    let mut play = Play::with(name, &[START, &who], &[("heal", vec![say(29, &["yes?"])])], LISTS);
    let id = play.find("ann");
    play.world.ents[id].put_key(crate::games::ef1::asked::USABLE, "1");
    play.feet = Vec3::ZERO;
    play.world.arsenal.forward = Vec3::X;
    play.go(0.1);
    play.world.events.clear();
    (play, id)
}
/// Press Use, and wait; the lines he said, and whether he was answered.
fn press(play: &mut Play, seconds: f32) -> (Vec<String>, bool) {
    play.world.stage.pressed = true;
    play.go(seconds);
    let lines = play.world.events.drain(..).filter_map(|e| match e { Event::Dialog(path, _) if path.contains("/munro/") => Some(path), _ => None }).collect();
    (lines, play.world.centerprint.take().is_some())
}

/// What he calls those he knows, those with a rank, and anybody.
#[test]
fn a_line_suits_whom_it_is_said_to() {
    assert_eq!(line("Chell", "", [0.5, 0., 0.]), "chell");
    assert_eq!(line("foster", "captain", [0.25, 0.9, 0.]), "sir");
    assert_eq!(line("chell", "", [0.2, 0.9, 0.]), "hey1", "one in four is for anybody");
    for (rank, called) in [("crewman", "crewman"), ("Ensign", "crewman"), ("ltjg", "lt"), ("lt", "lt"), ("ltcomm", "commander"), ("commander", "commander"), ("captain", "captain"), ("", "excuseme1")] {
        assert_eq!(line("security", rank, [0.5, 0.5, 0.5]), called, "{rank}");
    }
    assert_eq!(line("security", "ensign", [0.5, 0.4, 0.99]), "excuseme2");
    assert_eq!(line("security", "ensign", [0., 0., 1.]), "excuseme2");
}

/// The line is said at once, the answer comes half a second later, and a second press in between
/// is not heeded.
#[test]
fn one_of_his_side_answers_after_his_line() {
    let (mut play, _) = met("hail", "security", "heal");
    let (lines, answered) = press(&mut play, 0.3);
    assert!(lines.len() == 1 && lines[0].starts_with("sound/voice/munro/misc/") && !answered, "{lines:?}");
    assert_eq!(press(&mut play, 0.1), (vec![], false));
    play.go(0.3);
    assert!(play.world.centerprint.take().is_some(), "answered once");
    play.go(1.);
    assert!(play.world.centerprint.take().is_none());
    assert_eq!(press(&mut play, 0.3).0.len(), 1, "and again when asked again");
}

/// One with nothing to do says nothing back, and the player still speaks to them.
#[test]
fn one_without_a_script_is_only_spoken_to() {
    let (mut play, _) = met("hail-none", "security", "");
    let (lines, answered) = press(&mut play, 0.8);
    assert!(lines.len() == 1 && !answered);
    assert_eq!(press(&mut play, 0.1).0.len(), 0, "within a second");
    play.go(0.3);
    assert_eq!(press(&mut play, 0.1).0.len(), 1);
}

/// Another side's answers at once with no line; so does whoever is talking.
#[test]
fn others_answer_at_once() {
    let (mut play, _) = met("hail-borg", "drone", "heal");
    assert_eq!(press(&mut play, 0.15), (vec![], true));
    let (mut play, id) = met("hail-talks", "security", "heal");
    let now = play.world.time;
    play.world.stage.state.as_mut().unwrap().downcast_mut::<Level>().unwrap().kept.voices.insert(id, now + 5.);
    assert_eq!(press(&mut play, 0.15), (vec![], true));
}

/// While the player himself still talks, the answer waits.
#[test]
fn the_answer_waits_until_he_has_done() {
    let (mut play, _) = met("hail-long", "security", "heal");
    press(&mut play, 0.1);
    let (now, player) = (play.world.time, play.world.player);
    play.world.stage.state.as_mut().unwrap().downcast_mut::<Level>().unwrap().kept.voices.insert(player, now + 0.9);
    play.go(0.8);
    assert!(play.world.centerprint.is_none());
    play.go(0.8);
    assert!(play.world.centerprint.is_some());
}

/// Whoever dies before answering answers no more; and what a script uses answers without a line.
#[test]
fn the_dead_do_not_answer_and_a_script_needs_no_line() {
    let (mut play, id) = met("hail-dead", "security", "heal");
    press(&mut play, 0.1);
    figures::hurt(&mut play.world, id, 1000.);
    play.go(1.5);
    assert!(play.world.centerprint.is_none());
    let who = [("classname", "NPC_Kind"), ("npc_type", "security"), ("npc_targetname", "ann"), ("origin", "50 0 24"), ("usescript", "heal")];
    let used: Vec<Block> = vec![wait(200.), (30, vec![text("ann")]), affect("ann", 56.), end()];
    let runner: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "a")];
    let mut play = Play::with("hail-script", &[START, runner, &who], &[("heal", vec![say(29, &["yes?"])]), ("a", used)], LISTS);
    play.go(0.4);
    assert!(play.world.centerprint.is_some());
    assert!(!play.world.events.iter().any(|e| matches!(e, Event::Dialog(path, _) if path.contains("/munro/"))));
}

/// One a script has told not to be spoken to isn't, unless they have something to do.
#[test]
fn one_may_be_left_in_peace() {
    use crate::games::ef1::characters;
    let silent = |play: &mut Play, id, on: bool| characters::act(&mut play.world, id, "SET_NO_RESPONSE", &crate::games::ef1::icarus::Value::Text(if on { "true" } else { "false" }.into()));
    let (mut play, id) = met("hail-peace", "security", "");
    silent(&mut play, id, true);
    assert_eq!(press(&mut play, 1.2), (vec![], false));
    silent(&mut play, id, false);
    assert_eq!(press(&mut play, 0.3).0.len(), 1);
    let (mut play, id) = met("hail-anyway", "security", "heal");
    silent(&mut play, id, true);
    let (lines, answered) = press(&mut play, 0.8);
    assert!(lines.len() == 1 && answered);
}
