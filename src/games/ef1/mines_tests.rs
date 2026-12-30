//! The Etherian mines that float in the stasis levels (R-EF-009.C14).
use super::super::tests::{Play, START};
use super::{sets_off_by, CLASS};
use crate::arena::script::figures::{Figure, State};
use crate::arena::script::{acting, savestate};
use crate::arena::script::world::{Ent, Event};
use macroquad::prelude::{vec3, Vec3};

type Keys = &'static [(&'static str, &'static str)];

/// Each stands clear of the start, where the player is before the first step.

const MINE: Keys = &[("classname", CLASS), ("origin", "0 300 60"), ("target", "after")];
const AWAY: Vec3 = vec3(1000., 0., 0.);
const HOME: Vec3 = vec3(0., 300., 60.);

/// Play on, with the blows dealt as the game deals them.
fn go(play: &mut Play, seconds: f32) {
    for _ in 0..(seconds * 20.).round() as usize {
        play.go(0.05);
        acting::tick(&mut play.world, &mut play.assets, None, play.feet, 0.05);
    }
}
fn mines(play: &Play) -> Vec<usize> {
    (0..play.world.ents.len()).filter(|&i| play.world.ents[i].class == CLASS && !play.world.ents[i].removed).collect()
}
fn bangs(play: &Play) -> usize {
    play.world.events.iter().filter(|e| matches!(e, Event::Sound(path, _) if path.contains("explosions/mine"))).count()
}

/// TC-8 (C14): it stands where the map puts it and drifts about that place, noticing nobody far off.
#[test]
fn a_mine_drifts_by_its_place() {
    let mut play = Play::new("drift", &[START, MINE], &[]);
    let id = mines(&play)[0];
    assert!(!play.world.ents[id].solid && play.world.ents[id].durability == Some(1.));
    let mut furthest = 0f32;
    let mut last = play.world.ents[id].origin;
    let mut travelled = 0.;
    for _ in 0..200 {
        go(&mut play, 0.05);
        let at = play.world.ents[id].origin;
        (furthest, travelled, last) = (furthest.max(at.distance(HOME)), travelled + at.distance(last), at);
    }
    assert!(travelled > 50., "it is never still: {travelled}");
    assert!(furthest < 45., "and stays by its place: {furthest}");
}

/// TC-8 (C14): it goes after a player who comes near and goes off on him.
#[test]
fn a_mine_goes_after_a_player_and_goes_off_on_him() {
    let mut play = Play::new("after", &[START, MINE], &[]);
    let id = mines(&play)[0];
    play.feet = vec3(120., 300., 0.);
    let health = play.world.player_health;
    let mut nearest = 120f32;
    for _ in 0..200 {
        go(&mut play, 0.05);
        nearest = nearest.min(120. - play.world.ents[id].origin.x);
        if play.world.ents[id].removed {
            break;
        }
    }
    assert!(play.world.ents[id].removed, "it got to him: {nearest}");
    go(&mut play, 0.1);
    assert!(play.world.player_health < health && bangs(&play) == 1, "{}", play.world.player_health);
}

/// TC-8 (C14): one is not led further from its place than it notices.
#[test]
fn a_mine_leaves_one_too_far_from_its_place() {
    let mut play = Play::new("far", &[START, MINE], &[]);
    let id = mines(&play)[0];
    play.feet = vec3(200., 300., 0.);
    go(&mut play, 6.);
    assert!(play.world.ents[id].origin.distance(HOME) < 45.);
}

/// TC-8 (C14): shot, it tumbles a moment and goes off, using its target and harming who is by it.
#[test]
fn a_mine_that_is_shot_goes_off_a_moment_later() {
    let after: Keys = &[("classname", "func_usable"), ("targetname", "after")];
    let mut play = Play::new("shot", &[START, MINE, after], &[]);
    let (id, door) = (mines(&play)[0], play.find("after"));
    play.feet = AWAY;
    go(&mut play, 1.);
    let shown = !play.world.ents[door].hidden;
    play.world.hurt_at(id, 10., Some(play.world.player), "bullet", None);
    go(&mut play, 0.2);
    assert!(!play.world.ents[id].removed && bangs(&play) == 0, "it tumbles first");
    assert_eq!(!play.world.ents[door].hidden, shown, "its target waits for the bang");
    play.feet = play.world.ents[id].origin * vec3(1., 1., 0.) + vec3(40., 0., 30.);
    let health = play.world.player_health;
    go(&mut play, 0.45);
    assert!(play.world.ents[id].removed && bangs(&play) == 1);
    assert!(play.world.player_health < health);
    assert_ne!(!play.world.ents[door].hidden, shown);
}

/// TC-8 (C14): one going off sets off those by it, and a saved game keeps one that is about to.
#[test]
fn a_mine_sets_off_the_one_by_it_and_is_saved_about_to() {
    let other: Keys = &[("classname", CLASS), ("origin", "50 300 60")];
    let entities: [Keys; 3] = [START, MINE, other];
    let mut play = Play::new("chain", &entities, &[]);
    play.feet = AWAY;
    play.world.hurt_at(mines(&play)[0], 1., None, "bullet", None);
    go(&mut play, 0.1);
    let kept = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
    let mut back = Play::new("chain2", &entities, &[]);
    savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
    back.feet = AWAY;
    for play in [&mut play, &mut back] {
        go(play, 1.5);
        assert!(mines(play).is_empty());
    }
}

/// TC-8 (C14): anyone on a side but the Etherians sets one off, and their own shots do not.
#[test]
fn the_etherians_do_not_set_their_mines_off() {
    assert!(sets_off_by("starfleet") && sets_off_by("klingon"));
    assert!(!sets_off_by("stasis") && !sets_off_by(""));
    let mut play = Play::new("own", &[START, MINE], &[]);
    let id = mines(&play)[0];
    play.feet = AWAY;
    let state = State { team: "stasis".into(), health: 100., ..Default::default() };
    let mut theirs = Ent::default();
    (theirs.origin, theirs.figure) = (vec3(500., 0., 0.), Some(Figure::new(state)));
    let theirs = play.world.add_named(theirs);
    play.world.hurt_at(id, 10., Some(theirs), "bullet", None);
    go(&mut play, 1.);
    assert!(!play.world.ents[id].removed && play.world.ents[id].durability == Some(1.));
}
