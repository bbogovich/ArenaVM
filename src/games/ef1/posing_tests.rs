//! Scripts wait for the animations they ask for.
use super::super::ibi::made::{affect, end, number, say, text, Block};
use super::tests::{Play, RUNNER, START};
use super::*;
use crate::arena::script::{figures, savestate};
use crate::parts::Clip;

/// Ann, on whom a script does these commands as a task and prints something once that is over.
fn ann(name: &str, asked: &[Block]) -> Play {
    let who = [("classname", "NPC_Kind"), ("npc_type", "madeup"), ("origin", "300 0 24"), ("npc_targetname", "ann"), ("health", "50")];
    let before = [affect("ann", 56.), say(41, &["pose"])];
    let after = [end(), say(42, &["pose"]), say(23, &["pose"]), say(29, &["over"]), end()];
    let script = before.into_iter().chain(asked.iter().cloned()).chain(after).collect();
    let mut play = Play::with(name, &[START, RUNNER, &who], &[("a", script)], &[("ext_data/npcs.cfg", "MadeUp\n{\n height 60\n playerteam TEAM_A\n}\n")]);
    let id = play.find("ann");
    dress(&mut play, id);
    play
}
/// Give her a wave of 2 s, a sway that goes round every second, and a nod of half a second.
fn dress(play: &mut Play, id: usize) {
    let clip = |count, looping| Clip { first: 0, count, looping, speed: 10. };
    let clips = [("WAVE", clip(20, false)), ("SWAY", clip(10, true)), ("NOD", clip(5, false))];
    let body = play.world.ents[id].figure.as_mut().unwrap().body.as_mut().unwrap();
    body.clips = Rc::new(clips.map(|(name, clip)| (name.to_owned(), clip)).into());
}
/// When the script goes on, in seconds, if it does within 6; `at_one` happens after the first.
fn over(play: &mut Play, at_one: impl Fn(&mut Play, usize)) -> Option<f32> {
    let id = play.find("ann");
    for tick in 0..120 {
        if tick == 20 {
            at_one(play, id);
        }
        play.go(0.05);
        if play.world.centerprint.is_some() {
            return Some(tick as f32 * 0.05);
        }
    }
    None
}
fn hold(track: &str, ms: f32) -> Block {
    (26, vec![text(&format!("SET_ANIM_HOLDTIME_{track}")), number(ms)])
}
fn set(track: &str, clip: &str) -> Block {
    say(26, &[&format!("SET_ANIM_{track}"), clip])
}
fn is(found: Option<f32>, wanted: f32) -> bool {
    found.is_some_and(|f| (f - wanted).abs() < 0.16)
}

/// TC-20 (R-EF-004.C35): a clip is waited for to its end, one that goes round once through, one the
/// model lacks not at all; and a task is over when the longest of what it began is.
#[test]
fn a_clip_is_waited_for_once_through() {
    let cases: [(&str, &[Block], f32); 8] = [
        ("both", &[set("BOTH", "wave")], 2.),
        ("upper", &[set("UPPER", "WAVE")], 2.),
        ("lower", &[set("LOWER", "NOD")], 0.5),
        ("round", &[set("UPPER", "SWAY")], 1.),
        ("lacks", &[set("BOTH", "ABSENT")], 0.),
        ("longest", &[set("LOWER", "NOD"), set("UPPER", "WAVE")], 2.),
        // The second takes the place of the first, on one track or on both.
        ("instead", &[set("UPPER", "WAVE"), set("UPPER", "NOD")], 0.5),
        ("of-both", &[set("BOTH", "WAVE"), set("UPPER", "NOD")], 0.5),
    ];
    for (name, asked, wanted) in cases {
        let found = over(&mut ann(name, asked), |_, _| {});
        assert!(is(found, wanted), "{name}: {found:?} for {wanted}");
    }
}

/// TC-20 (R-EF-004.C35): a hold is waited for instead of its clip, a negative one until something
/// else is played, and one of nothing isn't.
#[test]
fn a_hold_is_waited_for_instead_of_its_clip() {
    let cases: [(&str, &[Block], Option<f32>); 7] = [
        ("longer", &[set("UPPER", "NOD"), hold("UPPER", 1500.)], Some(1.5)),
        ("shorter", &[set("BOTH", "WAVE"), hold("BOTH", 700.)], Some(0.7)),
        ("none", &[set("BOTH", "WAVE"), hold("BOTH", 0.)], Some(0.)),
        ("ever", &[set("BOTH", "WAVE"), hold("BOTH", -1.)], None),
        ("one-of-two", &[set("LOWER", "WAVE"), set("UPPER", "NOD"), hold("UPPER", 3000.)], Some(3.)),
        ("bare", &[hold("BOTH", 800.)], Some(0.8)),
        ("bare-ever", &[hold("BOTH", -1.)], Some(0.)),
    ];
    for (name, asked, wanted) in cases {
        let found = over(&mut ann(name, asked), |_, _| {});
        assert!(wanted.map_or(found.is_none(), |w| is(found, w)), "{name}: {found:?} for {wanted:?}");
    }
}

/// TC-20 (R-EF-004.C35): whoever dies or is given something else to play holds no script up,
/// however long it was to wait. The scripts of one who is taken away end with them.
#[test]
fn nobody_who_does_something_else_holds_a_script_up() {
    type Then = fn(&mut Play, usize);
    let cases: [(&str, Then); 5] = [
        ("dies", |play, id| figures::hurt(&mut play.world, id, f32::MAX)),
        ("no-figure", |play, id| play.world.ents[id].figure = None),
        ("crouches", |play, id| {
            let state = &mut play.world.ents[id].figure.as_mut().unwrap().state;
            state.manner.crouch[0] = "NOD".into();
            state.crouch(true, play.world.time);
        }),
        ("other", |play, id| {
            let state = &mut play.world.ents[id].figure.as_mut().unwrap().state;
            state.legs = Some(figures::Playing { clip: "NOD".into(), start: play.world.time, hold: figures::Hold::Whole });
            state.torso = state.legs.clone();
        }),
        ("stands", |play, id| {
            let state = &mut play.world.ents[id].figure.as_mut().unwrap().state;
            (state.legs, state.torso) = (None, None);
        }),
    ];
    for (name, then) in cases {
        let found = over(&mut ann(name, &[set("BOTH", "WAVE"), hold("BOTH", -1.)]), then);
        assert!(is(found, 1.), "{name}: {found:?}");
    }
    let mut gone = ann("goes", &[set("BOTH", "WAVE"), hold("BOTH", -1.)]);
    assert_eq!(over(&mut gone, |play, id| play.world.ents[id].removed = true), None);
    // The dead are given nothing more to play.
    let mut play = ann("dead", &[set("BOTH", "WAVE"), hold("BOTH", -1.)]);
    let id = play.find("ann");
    figures::hurt(&mut play.world, id, f32::MAX);
    assert!(is(over(&mut play, |_, _| {}), 0.));
}

/// TC-20 (R-EF-004.C35): one whose model is being made anew is waited for all the same, but not for
/// ever if it never comes.
#[test]
fn a_model_that_is_missing_holds_nobody_up_for_long() {
    let mut play = ann("anew", &[set("BOTH", "WAVE")]);
    let found = over(&mut play, |play, id| {
        play.world.ents[id].figure.as_mut().unwrap().body = None;
        let mut machine = Machine::default();
        let mut state = play.world.stage.state.take().unwrap();
        let level = state.downcast_mut::<Level>().unwrap();
        Scene { world: &mut play.world, assets: &mut play.assets, level, solid: None, trace: false }.look_after(&mut machine);
        play.world.stage.state = Some(state);
        dress(play, id);
    });
    assert!(is(found, 2.), "{found:?}");
    let mut poses = super::super::posing::Poses::default();
    let mut play = ann("never", &[]);
    let id = play.find("ann");
    let figure = play.world.ents[id].figure.as_mut().unwrap();
    figure.body = None;
    figure.state.torso = Some(figures::Playing { clip: "WAVE".into(), start: play.world.time, hold: figures::Hold::Whole });
    let asked = poses.asked(&play.world, id, "SET_ANIM_UPPER", 0.).unwrap();
    play.world.time += 0.9;
    assert!(poses.waits(&play.world, id, asked));
    play.world.time += 0.2;
    assert!(!poses.waits(&play.world, id, asked));
}

/// TC-20 (R-EF-004.C5, C35): saved while a script waits for a clip or a hold, it waits for the rest
/// of it when loaded; a save from before scripts waited goes on at once.
#[test]
fn a_save_keeps_what_is_waited_for() {
    let cases: [(&str, &[Block], Option<f32>, bool); 4] = [
        ("clip", &[set("BOTH", "WAVE")], Some(1.), false),
        ("hold", &[set("BOTH", "NOD"), hold("BOTH", 2500.)], Some(1.5), false),
        ("ever", &[set("BOTH", "NOD"), hold("BOTH", -1.)], None, false),
        ("old", &[set("BOTH", "WAVE")], Some(0.), true),
    ];
    for (name, asked, wanted, old) in cases {
        let mut play = ann(name, asked);
        play.go(1.);
        let mut save = serde_json::to_value(savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
        if old {
            // One of the level, the other of every task.
            assert!(forget(&mut save, &["poses"]) == 1 && forget(&mut save, &["pending"]) > 0);
        }
        let text = serde_json::to_string(&save).unwrap();
        let mut back = ann(&format!("{name}-back"), asked);
        savestate::apply(&serde_json::from_str(&text).unwrap(), &mut back.world, None, &mut back.assets);
        // The model it would be given has none of these clips.
        let id = back.find("ann");
        back.world.ents[id].figure.as_mut().unwrap().body = play.world.ents[id].figure.as_mut().unwrap().body.take();
        let found = over(&mut back, |_, _| {});
        assert!(wanted.map_or(found.is_none(), |w| is(found, w)), "{name}: {found:?} for {wanted:?}");
    }
}
/// Take these keys out wherever they are; says how many there were.
fn forget(value: &mut serde_json::Value, keys: &[&str]) -> usize {
    match value {
        serde_json::Value::Object(map) => {
            let gone = keys.iter().filter(|key| map.remove(**key).is_some()).count();
            gone + map.values_mut().map(|v| forget(v, keys)).sum::<usize>()
        }
        serde_json::Value::Array(all) => all.iter_mut().map(|v| forget(v, keys)).sum(),
        _ => 0,
    }
}

/// TC-20 (R-EF-004.C18, C35): a scene that is skipped still waits for its clips, and ends.
#[test]
fn a_skipped_scene_gets_past_its_clips() {
    let camera = |id: f32| -> Block { (35, vec![number(id)]) };
    let mut play = ann("skipped", &[camera(62.), set("BOTH", "WAVE"), set("UPPER", "SWAY"), hold("LOWER", 1500.)]);
    let found = over(&mut play, |play, _| assert!(play.world.skip_scene() && play.world.hurrying));
    assert!(is(found, 1.5), "{found:?}");
}
