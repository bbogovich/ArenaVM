//! A level script shows a film (TC-14, R-EF-004.C21 to C23).
use super::tests::{Play, RUNNER, START};
use crate::games::ef1::ibi::made::{number, say, wait, Block};

fn script(after: &str) -> Vec<Block> {
    vec![
        (35, vec![number(62.)]),
        wait(300.),
        say(26, &["SET_VIDEO_FADE_IN", "true"]),
        say(26, &["SET_VIDEO_PLAY", "st_99"]),
        say(26, &["SET_VIDEO_FADE_OUT", after]),
        wait(500.),
        say(29, &["after"]),
    ]
}

/// The film is asked for once, with the fades as they stand when the frame's commands are done;
/// the script goes on after it, and the scene it is in is no longer hurried.
#[test]
fn a_script_shows_a_film_and_goes_on() {
    let mut play = Play::new("film", &[START, RUNNER], &[("a", script("true"))]);
    play.go(0.2);
    assert!(play.world.stage.film.is_none() && play.world.skip_scene());
    play.go(0.4);
    assert_eq!(play.world.stage.film.take().as_deref(), Some("video/st_99.bik"));
    assert_eq!(play.world.stage.film_fades, [true, true]);
    assert!(!play.world.hurrying && play.world.deferred.is_empty(), "{:?}", play.world.deferred);
    play.go(0.7);
    assert!(play.world.stage.film.is_none());
    assert_eq!(play.world.centerprint.as_ref().map(|p| p.0.as_str()), Some("after"));
    let mut play = Play::new("film-plain", &[START, RUNNER], &[("a", script("FALSE"))]);
    play.go(0.6);
    assert_eq!(play.world.stage.film_fades, [true, false]);
}
