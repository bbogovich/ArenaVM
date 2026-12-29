//! TC (R-EF-006): scripts show characters and things coming and going in beams, and give a Borg
//! the beam of its eye.
use super::super::arriving;
use super::super::ibi::made::{affect, end, say, text, wait, Block};
use super::tests::{Play, RUNNER, START};
use super::*;
use crate::arena::script::figures;
use crate::arena::script::fx::{self, beaming, Shape};
use crate::arena::script::savestate;
use crate::arena::script::world::Event;

const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\ndrone\n{\n playerteam borg\n}\nraider\n{\n playerteam scavengers\n}\n")];

fn set(key: &str, value: &str) -> Block {
    (26, vec![text(key), text(value)])
}
/// Ann stands there, and a script does this to her 0.2 s from the start.
fn told(name: &str, kind: &str, what: &[Block]) -> (Play, usize) {
    let who = [("classname", "NPC_Kind"), ("npc_type", kind), ("npc_targetname", "ann"), ("origin", "300 0 24"), ("spawnflags", "0")];
    let script = [wait(200.), affect("ann", 56.)].into_iter().chain(what.iter().cloned()).chain([end()]).collect();
    let mut play = Play::with(name, &[START, RUNNER, &who], &[("a", script)], LISTS);
    play.go(0.1);
    let id = play.find("ann");
    play.world.events.clear();
    (play, id)
}
fn heard(play: &mut Play) -> Vec<String> {
    play.world.events.drain(..).filter_map(|e| match e { Event::Sound(path, _) => Some(path), _ => None }).collect()
}
fn glows(play: &Play) -> Option<String> {
    play.world.beams().first().map(|b| b.3.clone())
}
fn seen(play: &Play, id: usize) -> f32 {
    play.world.ents[id].alpha.unwrap_or(1.)
}

/// Told to beam down, a character glows for four seconds, is itself seen for the first two, and
/// is then gone for good.
#[test]
fn one_beamed_down_glows_fades_and_is_gone() {
    let (mut play, id) = told("down", "security", &[set("SET_EVENT", "EV_BEAM_DOWN")]);
    play.go(0.4);
    assert_eq!(heard(&mut play), ["sound/world/transporter.wav"]);
    assert!(glows(&play).as_deref() == Some("powerups/beameffect") && !play.world.fx.particles.is_empty());
    play.go(1.5);
    assert!(seen(&play, id) == 1. && glows(&play).is_some());
    play.go(0.7);
    assert!(seen(&play, id) == 0. && glows(&play).is_some() && !play.world.ents[id].removed, "only the glow is left");
    play.go(2.);
    assert!(play.world.ents[id].removed);
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

/// The player is not taken away, and has nothing to glow.
#[test]
fn the_player_stays_when_beamed_down() {
    let mut play = Play::with("down-player", &[START], &[], LISTS);
    let player = play.world.player;
    assert_eq!(arriving::event(&mut play.world, player, "ev_beam_down"), Some(None));
    assert!(play.world.ents[player].alpha.is_none() && !play.world.fx.particles.is_empty());
}

/// Whoever arrives is not seen for the first two seconds of the glow, and is there afterwards.
#[test]
fn one_beamed_up_comes_out_of_the_glow() {
    let (mut play, id) = told("up", "security", &[set("SET_EVENT", "EV_BEAM_UP")]);
    play.go(0.5);
    assert!(seen(&play, id) == 0. && glows(&play).as_deref() == Some("powerups/beameffect"));
    play.go(2.);
    assert!(seen(&play, id) == 1. && glows(&play).is_some());
    play.go(2.);
    assert!(seen(&play, id) == 1. && glows(&play).is_none() && !play.world.ents[id].removed);
}

/// Each side's own way of coming.
#[test]
fn each_side_arrives_in_its_own_way() {
    let cases = [("starfleet", Some("powerups/beameffect"), "sound/world/transporter.wav"), ("scavengers", Some("powerups/scavbeameffect"), "sound/enemies/scav/transout.wav"), ("borg", None, "sound/enemies/borg/borgbeam.wav"), ("stasis", None, "sound/movers/stasistransporter.mp3")];
    for (team, shader, sound) in cases {
        let (mut play, id) = told(&format!("way-{team}"), "security", &[]);
        arriving::arrive(&mut play.world, id, team);
        assert_eq!((glows(&play).as_deref(), heard(&mut play)), (shader, vec![sound.to_owned()]), "{team}");
        assert_eq!(play.world.fx.particles.is_empty(), team == "scavengers", "{team}");
    }
    let (mut play, id) = told("way-forge", "security", &[]);
    arriving::arrive(&mut play.world, id, "forge");
    play.go(0.05);
    assert!(seen(&play, id) < 0.3);
    play.go(0.6);
    assert_eq!(seen(&play, id), 1.);
}

/// The other events show something and take nobody away; one that isn't known is told of.
#[test]
fn other_events_take_nobody_away() {
    for name in ["EV_SCAV_TELEPORT", "EV_STASIS_BEAM_IN", "EV_STASIS_BEAM_OUT", "EV_DISINTEGRATE", "EV_BORG_TELEPORT_FX", "EV_8472_BEAM_OUT"] {
        let (mut play, id) = told(name, "security", &[set("SET_EVENT", name)]);
        play.go(0.3);
        let shows = glows(&play).is_some() || !play.world.fx.particles.is_empty() || play.world.ents[id].alpha.is_some();
        assert!(shows, "{name}");
        play.go(5.);
        assert!(!play.world.ents[id].removed && play.world.deferred.is_empty(), "{name}: {:?}", play.world.deferred);
    }
    let (mut play, id) = told("nothing", "security", &[]);
    assert_eq!(arriving::event(&mut play.world, id, "EV_NOTHING"), None);
    assert!(glows(&play).is_none() && play.world.fx.particles.is_empty());
}

/// Each event has a short name too, which some scripts use.
#[test]
fn an_event_goes_by_its_short_name_too() {
    let (mut play, id) = told("short", "security", &[set("SET_EVENT", "beamdown")]);
    play.go(0.4);
    assert!(glows(&play).as_deref() == Some("powerups/beameffect") && play.world.deferred.is_empty(), "{:?}", play.world.deferred);
    play.go(4.);
    assert!(play.world.ents[id].removed);
    for name in ["beamup", "ScavTeleport", "stasisbeamin", "stasisbeamout", "disintegrate", "borgteleport", "8472beamout"] {
        let (mut play, id) = told(&format!("short-{name}"), "security", &[]);
        assert_eq!(arriving::event(&mut play.world, id, name), Some(None), "{name}");
    }
}

/// Saved while it leaves, it goes on leaving when loaded.
#[test]
fn a_save_keeps_who_is_leaving() {
    let (mut play, id) = told("leaves", "security", &[set("SET_EVENT", "EV_BEAM_DOWN"), set("SET_BEAM", "true")]);
    play.go(3.);
    let text = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
    let (mut back, _) = told("leaves-back", "security", &[]);
    savestate::apply(&serde_json::from_str(&text).unwrap(), &mut back.world, None, &mut back.assets);
    assert!(seen(&back, id) == 0. && glows(&back).is_some() && !back.world.ents[id].removed);
    assert!(back.world.ents[id].figure.as_ref().unwrap().state.beam);
    back.go(1.5);
    assert!(back.world.ents[id].removed);
}

/// A script gives a character the beam of its eye and takes it again; it goes as far as nothing is
/// in its way.
#[test]
fn a_script_gives_an_eye_its_beam() {
    let (mut play, id) = told("eye", "drone", &[set("SET_BEAM", "true"), wait(1000.), set("SET_BEAM", "false")]);
    let drawn = |play: &Play, sight: f32| {
        let mut out: Vec<fx::Draw> = Vec::new();
        beaming::eyes(&play.world, |_, _| sight, &mut out);
        out.into_iter().find_map(|d| match d.shape { Shape::Beam { from, to, width } => Some((d.shader, from.distance(to), width, d.color)), _ => None })
    };
    assert!(drawn(&play, 1.).is_none());
    play.go(0.4);
    assert!(play.world.ents[id].figure.as_ref().unwrap().state.beam);
    if let Some((shader, long, width, color)) = drawn(&play, 0.5) {
        assert!(shader == "gfx/effects/whitelaser" && (long - 512.).abs() < 1. && (0.25..=0.45).contains(&width), "{long} {width}");
        assert!(color[..3] == [255, 0, 0] && color[3] >= 127, "{color:?}");
    }
    play.go(1.);
    assert!(!play.world.ents[id].figure.as_ref().unwrap().state.beam);
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

/// How high a character is when crouched, as a script says.
#[test]
fn a_script_says_how_high_one_is_when_crouched() {
    let (mut play, id) = told("low", "security", &[set("SET_CROUCHHEIGHT", "20"), set("SET_CROUCHED", "true")]);
    play.go(0.5);
    let (low, high) = figures::target(&play.world.ents[id]).unwrap();
    assert_eq!(high.z - low.z, 20.);
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}
