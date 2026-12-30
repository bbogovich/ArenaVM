//! TC (R-EF-004): scripts go through the frames of a thing's model.
use super::super::super::ibi::made::{affect, end, number, say, text, Block};
use super::super::tests::{Play, RUNNER, START};
use super::*;

const POD: &[(&str, &str)] = &[("classname", "misc_model_breakable"), ("targetname", "pod"), ("model", "models/a/pod.md3"), ("origin", "50 0 0")];

fn sets(key: &str, to: f32) -> Block {
    (26, vec![text(key), number(to)])
}
/// The pod is told these, and "there" is said once the last of them is over.
fn told(blocks: Vec<Block>) -> Play {
    let mut script = vec![affect("pod", 56.), say(41, &["it"])];
    script.extend(blocks);
    script.extend([end(), say(42, &["it"]), say(23, &["it"]), say(29, &["there"]), end()]);
    Play::new("frames", &[START, RUNNER, POD], &[("a", script)])
}
/// Every frame shown in some seconds.
fn seen(play: &mut Play, seconds: f32) -> Vec<usize> {
    let mut out = Vec::new();
    for _ in 0..(seconds * 20.).round() as usize {
        play.go(0.05);
        out.extend(play.world.events.drain(..).filter_map(|e| if let Event::Frame(_, _, to) = e { Some(to) } else { None }));
    }
    out
}

#[test]
fn a_thing_goes_to_its_end_and_back_and_the_script_waits() {
    let mut play = told(vec![sets("SET_STARTFRAME", 0.), sets("SET_ENDFRAME", 5.)]);
    let first = seen(&mut play, 0.2);
    assert!(!first.is_empty() && first.iter().copied().eq(1..=first.len()), "a frame a step: {first:?}");
    assert!(play.world.centerprint.is_none());
    assert_eq!(seen(&mut play, 1.).last(), Some(&5));
    assert!(play.world.centerprint.is_some());
    assert!(seen(&mut play, 1.).is_empty(), "and stays there");
}

#[test]
fn from_outside_its_two_it_begins_at_the_start_and_goes_down_too() {
    let mut one = Frames { start: 3, end: 0, frame: 9, ..Frames::default() };
    let went: Vec<_> = std::iter::repeat_with(|| (one.step(), one.frame)).take(6).collect();
    assert_eq!(went, [(false, 3), (false, 2), (false, 1), (false, 0), (true, 0), (true, 0)]);
}

#[test]
fn one_that_loops_goes_round_until_told_not_to() {
    let mut play = told(vec![sets("SET_LOOP_ANIM", 1.), sets("SET_ENDFRAME", 2.)]);
    let went = seen(&mut play, 1.5);
    assert_eq!(went[..7], [1, 2, 0, 1, 2, 0, 1]);
    assert!(play.world.centerprint.is_some(), "the script goes on after the first round");
}

#[test]
fn a_character_takes_no_notice() {
    let guard = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "pod"), ("origin", "300 0 24")][..];
    let script = vec![affect("pod", 56.), sets("SET_ENDFRAME", 5.), say(29, &["there"]), end()];
    let mut play = Play::with("frames-of-one", &[START, RUNNER, guard], &[("a", script)], &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")]);
    play.go(0.5);
    assert!(play.world.centerprint.is_some() && play.world.deferred.is_empty());
}
