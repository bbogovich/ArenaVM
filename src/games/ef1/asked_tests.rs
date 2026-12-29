//! TC (R-EF-004, R-EF-006): what scripts and maps ask of characters: to answer the use key, to look
//! at something, to crouch and be moved, to beam in, and to come only unseen.
use super::super::ibi::made::{end, say, text, wait, Block};
use super::tests::{Play, START};
use macroquad::prelude::{vec3, Vec3};

fn set(key: &str, value: &str) -> Block {
    (26, vec![text(key), text(value)])
}
/// The list of characters: one of the player's side.
const LISTS: &[(&str, &str)] = &[("ext_data/npcs.cfg", "security\n{\n playerteam starfleet\n}\n")];

fn said(play: &mut Play) -> Option<String> {
    play.world.centerprint.take().map(|p| p.0)
}
/// The player, standing at `at` and looking along x, presses Use.
fn use_from(play: &mut Play, at: Vec3) -> Option<String> {
    play.feet = at;
    play.world.arsenal.forward = Vec3::X;
    play.go(0.05);
    play.world.stage.pressed = true;
    // He says a line first, and is heeded again a second after it.
    play.go(1.1);
    said(play)
}

/// TC (R-EF-004): the use key runs the usescript of a living character that a script has made the
/// player's to use, from within 64 units and facing them.
#[test]
fn the_use_key_is_answered_by_one_made_usable() {
    let medic: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "medic"), ("origin", "100 0 24"), ("usescript", "heal")];
    let runner: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "a")];
    let scripts = [("a", vec![wait(1000.), (19, vec![text("medic"), super::super::ibi::made::number(56.)]), set("SET_PLAYER_USABLE", "true"), end()]), ("heal", vec![say(29, &["lie down"])])];
    let mut play = Play::with("use-character", &[START, runner, medic], &scripts, LISTS);
    let near = vec3(50., 0., 0.);
    assert_eq!(use_from(&mut play, near), None, "not yet the player's to use");
    play.go(1.5);
    assert_eq!(use_from(&mut play, vec3(-20., 0., 0.)), None, "too far");
    assert_eq!(use_from(&mut play, near).as_deref(), Some("lie down"));
    assert_eq!(use_from(&mut play, near).as_deref(), Some("lie down"), "as often as asked");
    let id = play.find("medic");
    play.world.ents[id].put_key("usescript", "NULL");
    assert_eq!(use_from(&mut play, near), None, "with no script");
    play.world.ents[id].put_key("usescript", "heal");
    crate::arena::script::figures::hurt(&mut play.world, id, 1000.);
    assert_eq!(use_from(&mut play, near), None, "the dead answer nobody");
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

/// TC (R-EF-006): told to look at something a character turns its head to it as far as its neck
/// goes, and back when told of nothing; told to view it, the whole of it turns.
#[test]
fn a_character_looks_at_what_it_is_told_to() {
    let guard: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "0 0 24"), ("angle", "0")];
    let tag = |name: &'static str, at: &'static str| -> Vec<(&'static str, &'static str)> { vec![("classname", "ref_tag"), ("targetname", name), ("origin", at)] };
    let (left, behind) = (tag("left", "100 100 24"), tag("behind", "-100 -1 24"));
    let runner: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "a")];
    let told = |key: &str, value: &str| vec![(19, vec![text("guard"), super::super::ibi::made::number(56.)]), set(key, value), end(), wait(1000.)];
    let script: Vec<Block> = [told("SET_LOOK_TARGET", "left"), told("SET_LOOK_TARGET", "behind"), told("SET_LOOK_TARGET", "NULL"), told("SET_VIEWTARGET", "left")].concat();
    let mut play = Play::with("looks", &[START, runner, guard, &left, &behind], &[("a", script)], LISTS);
    let id = play.find("guard");
    let head = |play: &Play| play.world.ents[id].figure.as_ref().unwrap().state.head;
    let yaw = |play: &Play| play.world.ents[id].rotation.to_euler(macroquad::prelude::EulerRot::ZYX).0.to_degrees();
    play.go(0.9);
    assert!((head(&play).x - 45.).abs() < 1., "{}", head(&play));
    play.go(1.);
    assert_eq!(head(&play).x, -80., "no further than the neck goes");
    play.go(1.);
    assert_eq!(head(&play).x, 0.);
    assert_eq!(yaw(&play), 0., "looking turns the head alone");
    play.go(1.);
    assert!((yaw(&play) - 45.).abs() < 1., "{}", yaw(&play));
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

/// TC (R-EF-006): a script crouches a character, which is then lower, and drives it forwards or
/// back at its pace until told to stop.
#[test]
fn a_character_crouches_and_is_driven_by_a_script() {
    let drone: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "guard"), ("origin", "0 0 24"), ("angle", "90")];
    let runner: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "a")];
    let told = |settings: &[(&str, &str)], ms: f32| {
        let mut blocks = vec![(19, vec![text("guard"), super::super::ibi::made::number(56.)])];
        blocks.extend(settings.iter().map(|(k, v)| set(k, v)));
        blocks.extend([end(), wait(ms)]);
        blocks
    };
    let script: Vec<Block> = [told(&[("SET_CROUCHED", "true"), ("SET_FORWARDMOVE", "127")], 1000.), told(&[("SET_FORWARDMOVE", "-64")], 1000.), told(&[("SET_FORWARDMOVE", "0"), ("SET_CROUCHED", "false")], 1000.)].concat();
    let mut play = Play::with("crouches", &[START, runner, drone], &[("a", script)], LISTS);
    let id = play.find("guard");
    let top = |play: &Play| crate::arena::script::figures::target(&play.world.ents[id]).unwrap().1.z;
    let along = |play: &Play| play.world.ents[id].origin.y;
    let pace = play.world.ents[id].figure.as_ref().unwrap().state.walk_speed;
    let tall = top(&play);
    play.go(0.5);
    assert!(top(&play) < tall - 10., "{} {tall}", top(&play));
    play.go(0.5);
    let ahead = along(&play);
    assert!((ahead - pace).abs() < pace * 0.15, "{ahead} {pace}");
    play.go(1.);
    let back = ahead - along(&play);
    assert!((back - pace * 64. / 127.).abs() < pace * 0.15, "{back} {pace}");
    play.go(0.5);
    let there = along(&play);
    play.go(0.3);
    assert_eq!((along(&play), top(&play)), (there, tall));
    assert!(play.world.deferred.is_empty(), "{:?}", play.world.deferred);
}

/// The sounds made since last asked.
fn heard(play: &mut Play) -> Vec<String> {
    use crate::arena::script::world::Event;
    play.world.events.drain(..).filter_map(|e| match e { Event::Sound(path, _) => Some(path), _ => None }).collect()
}
fn here(play: &Play, name: &str) -> bool {
    play.world.ents.iter().any(|e| !e.removed && e.figure.is_some() && e.name == name)
}

/// TC (R-EF-006): a character arrives in its side's beam, unless its flags leave it out.
#[test]
fn one_arrives_in_a_beam_unless_told_not_to() {
    let spawner = |name: &'static str, flags: &'static str| -> Vec<(&'static str, &'static str)> {
        vec![("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", name), ("targetname", name), ("spawnflags", flags), ("origin", "400 0 24")]
    };
    let (loud, quiet) = (spawner("loud", "0"), spawner("quiet", "32"));
    let mut play = Play::with("beams", &[START, &loud, &quiet], &[], LISTS);
    play.go(0.2);
    heard(&mut play);
    play.world.fire_named("quiet", None);
    play.go(0.2);
    assert!(here(&play, "quiet") && !heard(&mut play).iter().any(|s| s.contains("transporter")));
    assert!(play.world.fx.particles.is_empty());
    play.world.ents.iter_mut().filter(|e| e.name == "quiet").for_each(|e| e.removed = true);
    play.world.fire_named("loud", None);
    play.go(0.2);
    assert!(here(&play, "loud") && heard(&mut play).iter().any(|s| s == "sound/world/transporter.wav"));
    assert!(!play.world.fx.particles.is_empty());
}

/// TC (R-EF-006): one with spawn flag 2048 comes only once the player neither stands by its place
/// nor faces it.
#[test]
fn one_that_waits_to_be_unseen_comes_when_nobody_looks() {
    let late: &[(&str, &str)] = &[("classname", "NPC_Starfleet"), ("npc_type", "security"), ("npc_targetname", "late"), ("targetname", "late"), ("spawnflags", "2080"), ("origin", "400 0 24")];
    let mut play = Play::with("unseen", &[START, late], &[], LISTS);
    play.world.arsenal.forward = Vec3::X;
    play.feet = Vec3::ZERO;
    play.go(0.2);
    play.world.fire_named("late", None);
    play.go(2.5);
    assert!(!here(&play, "late"), "faced");
    play.feet = vec3(320., 0., 0.);
    play.world.arsenal.forward = -Vec3::X;
    play.go(2.);
    assert!(!here(&play, "late"), "too near");
    play.feet = Vec3::ZERO;
    play.go(1.5);
    assert!(here(&play, "late"));
    assert!(play.world.watched.is_empty());
}
