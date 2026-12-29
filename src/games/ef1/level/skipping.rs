//! The player skips a scene (TC-12, R-EF-004.C18).
use super::tests::{Play, RUNNER, START};
use crate::games::ef1::ibi::made::{self, affect, end, number, say, text, wait, word};
use macroquad::prelude::{vec3, Vec3};

const CREW: &[(&str, &str)] = &[("classname", "NPC_Tuvok"), ("npc_targetname", "tuvok"), ("origin", "0 0 0")];
const LIFT: &[(&str, &str)] = &[("classname", "func_static"), ("targetname", "lift"), ("origin", "0 0 0")];
const EXIT: &[(&str, &str)] = &[("classname", "target_level_change"), ("targetname", "exit"), ("mapname", "next")];

fn camera(id: f32) -> made::Block {
    (35, vec![number(id)])
}
/// The camera on, a line of two seconds, a lift sent off, two seconds more, the player put
/// somewhere, the level's end asked for, the camera off, and a word after it.
fn scene() -> Vec<made::Block> {
    vec![
        camera(62.),
        affect("lift", 56.),
        (21, vec![word(14), number(0.), number(0.), number(80.), number(3000.)]),
        end(),
        say(20, &["CHAN_VOICE", "sound/voice/line.wav"]),
        wait(2000.),
        affect("munro", 56.),
        (26, vec![text("SET_ORIGIN"), word(14), number(10.), number(20.), number(30.)]),
        end(),
        say(30, &["exit"]),
        camera(63.),
        wait(1000.),
        say(29, &["after"]),
    ]
}
fn play(name: &str) -> Play {
    Play::new(name, &[START, RUNNER, CREW, LIFT, EXIT], &[("a", scene())])
}

/// Only while the camera shows a scene is there one to skip, and no skip thread is needed. The
/// fast run ends with the scene; asked for again before that, the scene goes on as it was.
#[test]
fn a_scene_is_hurried_till_the_camera_is_given_back() {
    let mut play = play("skip-asked");
    assert!(!play.world.can_skip() && !play.world.skip_scene() && !play.world.hurrying);
    play.go(0.3);
    assert!(play.world.can_skip() && play.world.skip_scene() && play.world.hurrying);
    play.go(0.5);
    assert!(play.world.hurrying && play.world.skip_scene() && !play.world.hurrying);
    assert!(play.world.skip_scene());
    play.go(4.);
    assert!(!play.world.hurrying && !play.world.can_skip() && !play.world.skip_scene());
}

/// What the scene moves, asks for and leaves waiting is as the unskipped scene has it.
#[test]
fn a_hurried_scene_ends_as_it_would() {
    let ends = |skipped: bool| -> (Vec3, Option<Vec3>, Option<String>, bool, Option<String>) {
        let mut play = play(if skipped { "skip-ends" } else { "skip-unskipped" });
        play.go(0.3);
        assert!(!skipped || play.world.skip_scene());
        play.go(6.);
        let lift = play.find("lift");
        let said = play.world.centerprint.as_ref().map(|p| p.0.clone());
        (play.world.ents[lift].origin, play.world.player_warp, play.world.next_level.clone(), play.world.frozen, said)
    };
    let end = ends(true);
    assert_eq!(end, ends(false));
    assert_eq!(end, (vec3(0., 0., 80.), Some(vec3(10., 20., 6.)), Some("next".into()), false, Some("after".into())));
}

/// A scene the player dies in isn't run on for ever.
#[test]
fn a_lost_scene_is_no_longer_hurried() {
    let mut play = play("skip-lost");
    play.go(0.3);
    play.world.skip_scene();
    play.world.player_health = 0.;
    play.go(0.1);
    assert!(!play.world.hurrying);
}
