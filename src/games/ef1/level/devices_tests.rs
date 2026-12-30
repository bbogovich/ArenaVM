//! TC (R-EF-004): the teleporter's glow, the crew's beam and the stasis ship's guns.
use super::super::tests::{Play, START};
use super::*;

fn uses(play: &mut Play, name: &str) {
    let id = play.find(name);
    play.world.set_off_by(id, play.world.player);
}
fn glows(play: &mut Play) -> bool {
    play.world.fx.tubes.clear();
    play.go(0.3);
    !play.world.fx.tubes.is_empty()
}

#[test]
fn a_teleporter_glows_and_sounds_until_used() {
    let field = |flags| [("classname", "fx_teleporter"), ("targetname", "field"), ("origin", "200 0 0"), ("spawnflags", flags)];
    let mut play = Play::new("field", &[START, &field("0")], &[]);
    let id = play.find("field");
    play.go(1.2);
    assert!(glows(&mut play) && play.world.loops.contains_key(&id));
    uses(&mut play, "field");
    play.go(0.1);
    assert!(!glows(&mut play) && !play.world.loops.contains_key(&id));
    uses(&mut play, "field");
    play.go(0.1);
    assert!(glows(&mut play) && play.world.loops.contains_key(&id));

    let mut play = Play::new("field-off", &[START, &field("1")], &[]);
    play.go(1.2);
    assert!(!glows(&mut play) && play.world.loops.is_empty(), "off until used");
    uses(&mut play, "field");
    play.go(0.1);
    assert!(glows(&mut play));
}

/// It sparks only with somebody near, and never when it is plain.
#[test]
fn a_teleporter_sparks_when_one_is_near() {
    for (feet, flags, sparks) in [(1000., "0", false), (150., "0", true), (150., "2", false)] {
        let mut play = Play::new("sparks", &[START, &[("classname", "fx_teleporter"), ("origin", "200 0 0"), ("spawnflags", flags)]], &[]);
        play.feet = vec3(feet, 0., 0.);
        play.go(2.);
        assert_eq!(!play.world.fx.particles.is_empty(), sparks, "{feet} {flags}");
    }
}

#[test]
fn a_beam_shows_where_its_target_is() {
    for (target, at) in [("there", 500.), ("", 200.)] {
        let beam = [("classname", "fx_crew_beam_in"), ("targetname", "beam"), ("target", target), ("origin", "200 0 0")];
        let mut play = Play::new("beam", &[START, &beam, &[("classname", "info_notnull"), ("targetname", "there"), ("origin", "500 0 0")]], &[]);
        play.go(0.2);
        assert!(play.world.fx.particles.is_empty());
        uses(&mut play, "beam");
        play.go(0.1);
        assert!(!play.world.fx.particles.is_empty() && play.world.fx.particles.iter().all(|p| (p.at.x - at).abs() < 40.));
    }
}

/// How many shots a gun lets go in a time.
fn shots(play: &mut Play, seconds: f32) -> usize {
    play.go(seconds);
    play.world.events.drain(..).filter(|e| matches!(e, Event::Sound(path, _) if path == FIRES)).count()
}
fn gun(owner: &str) -> Play {
    let gun = [("classname", "misc_stasis_shooter"), ("targetname", "gun"), ("origin", "0 0 40")];
    let thing = [("classname", owner), ("targetname", "thing"), ("target", "gun"), ("model", "models/a/b.md3"), ("health", "20"), ("spawnflags", "9"), ("origin", "0 40 0")];
    let mut play = Play::new("gun", &[START, &gun, &thing], &[]);
    play.world.player_health = 100.;
    play.feet = vec3(300., 0., 0.);
    play
}

#[test]
fn a_gun_fires_once_used_until_its_owner_breaks() {
    let mut play = gun("misc_model_breakable");
    assert_eq!(shots(&mut play, 6.), 0, "not yet used");
    uses(&mut play, "gun");
    let count = shots(&mut play, 24.);
    assert!((5..=12).contains(&count), "{count} shots, two to four and a half seconds apart");
    let shot = play.world.rounds["misc_stasis_shooter/1"].as_ref().unwrap();
    assert_eq!((shot.speed, shot.direct), (550., 5.));
    let thing = play.find("thing");
    play.world.ents[thing].durability = Some(0.);
    assert_eq!(shots(&mut play, 12.), 0);
}

#[test]
fn a_gun_wants_an_owner_and_somebody_near() {
    let mut play = gun("func_static");
    uses(&mut play, "gun");
    assert_eq!(shots(&mut play, 12.), 0, "nothing breakable targets it");
    let mut play = gun("misc_model_breakable");
    play.feet.x = 900.;
    uses(&mut play, "gun");
    assert_eq!(shots(&mut play, 12.), 0, "too far");
}

/// A saved game keeps which are on.
#[test]
fn what_was_switched_stays_so() {
    let one = Device { on: true, next: 3., owner: Some(4), ready: 5. };
    let back: Device = serde_json::from_value(serde_json::to_value(&one).unwrap()).unwrap();
    assert_eq!(one, back);
}
