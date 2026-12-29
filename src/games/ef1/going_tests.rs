//! What goes by itself in a level: stasis doors, platforms, trains, bobbing, turning and swinging
//! brushes, and timers (R-EF-004.C27 to C33).
use super::super::ibi::made::{affect, end, number, say, text, wait, word};
use super::tests::{Play, RUNNER, START};
use crate::arena::script::savestate;
use crate::arena::script::world::Event;
use macroquad::prelude::{vec3, Quat, Vec3};

type Keys = &'static [(&'static str, &'static str)];

/// By the middle of the slab that is the one brush model (0 to 64, -3 to 3, 0 to 96).
const BY_IT: Vec3 = vec3(32., -40., 0.);
const AWAY: Vec3 = vec3(1000., 0., 0.);
const FIELD: Keys = &[("classname", "func_usable"), ("targetname", "field")];

fn of(play: &Play, class: &str) -> usize {
    play.world.ents.iter().position(|e| e.class == class).unwrap()
}
fn solid(play: &Play, id: usize) -> bool {
    let e = &play.world.ents[id];
    e.solid && !e.removed && e.alpha.is_none_or(|a| a >= 0.05)
}
fn sounds(play: &Play, of: &str) -> usize {
    play.world.events.iter().filter(|e| matches!(e, Event::Sound(path, _) if path.contains(of))).count()
}
/// As a saved game has it after a while.
fn again(name: &str, play: &Play, entities: &[Keys]) -> Play {
    let kept = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
    let mut back = Play::new(name, entities, &[]);
    savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
    back.feet = play.feet;
    back
}
/// Play on with the player carried by what he stands on, as the viewer does.
fn ride(play: &mut Play, seconds: f32) {
    for _ in 0..(seconds * 20.).round() as usize {
        let places = play.world.solid_places();
        play.go(0.05);
        play.feet += play.world.carried(&places, play.feet);
    }
}

#[test]
fn a_stasis_door_fades_for_whoever_comes_and_comes_back() {
    let door: Keys = &[("classname", "func_stasis_door"), ("model", "*1")];
    let mut play = Play::new("stasis", &[START, door], &[]);
    let id = of(&play, "func_stasis_door");
    let origin = play.world.ents[id].origin;
    play.go(1.);
    assert!(solid(&play, id) && play.world.ents[id].alpha.is_none(), "nobody is near");
    play.feet = BY_IT;
    play.go(0.6);
    let alpha = play.world.ents[id].alpha.unwrap();
    assert!(solid(&play, id) && (0.2..0.8).contains(&alpha), "it fades and still holds: {alpha}");
    assert_eq!(sounds(&play, "stasisdoor"), 1);
    // In the middle of it, a saved game goes on.
    let mut back = again("stasis2", &play, &[START, door]);
    for play in [&mut play, &mut back] {
        play.go(0.6);
        assert!(!solid(play, id));
        play.go(5.);
        assert!(!solid(play, id), "someone stands by it");
        play.feet = AWAY;
        play.go(2.4);
        assert!(solid(play, id), "it holds from when it starts to come");
        play.go(1.);
        assert!(play.world.ents[id].alpha.is_none());
        assert_eq!(play.world.ents[id].origin, origin, "it never slides");
    }
    assert_eq!(sounds(&play, "stasisdoor"), 2);
}

#[test]
fn a_locked_stasis_door_gives_way_to_the_one_behind_it() {
    let locked: Keys = &[("classname", "func_stasis_door"), ("model", "*1"), ("targetname", "lock"), ("target2", "real")];
    let real: Keys = &[("classname", "func_stasis_door"), ("model", "*1"), ("targetname", "real")];
    let mut play = Play::new("locked", &[START, locked, real], &[]);
    let (locked, real) = (play.find("lock"), play.find("real"));
    play.feet = BY_IT;
    play.go(2.);
    assert!(solid(&play, locked) && !solid(&play, real), "one with a name opens for nobody until it is used");
    play.world.fire_named("lock", None);
    play.go(1.3);
    assert!(!solid(&play, locked) && !solid(&play, real));
    play.feet = AWAY;
    play.go(3.5);
    assert!(play.world.ents[locked].removed && solid(&play, real), "the other shuts in its place");
    play.feet = BY_IT;
    play.go(1.3);
    assert!(!solid(&play, real), "and opens for whoever comes");
}

const PLAT: Keys = &[("classname", "func_plat"), ("model", "*0"), ("height", "100"), ("speed", "100"), ("soundset", "lift")];

#[test]
fn a_platform_waits_below_and_takes_up_whoever_steps_on() {
    let mut play = Play::new("plat", &[START, PLAT], &[]);
    let id = of(&play, "func_plat");
    assert_eq!(play.world.ents[id].origin.z, -100.);
    play.feet = vec3(1000., 0., -100.);
    ride(&mut play, 1.);
    assert_eq!(play.world.ents[id].origin.z, -100., "nobody is on it");
    play.feet = vec3(0., 0., -100.);
    ride(&mut play, 0.7);
    let on_the_way = play.world.ents[id].origin.z;
    assert!((-90. ..-20.).contains(&on_the_way), "{on_the_way}");
    assert!((play.feet.z - on_the_way).abs() < 2., "it carries them: {} {on_the_way}", play.feet);
    let mut back = again("plat2", &play, &[START, PLAT]);
    ride(&mut back, 1.);
    assert_eq!(back.world.ents[id].origin.z, 0., "a saved one goes on");
    ride(&mut play, 4.);
    assert_eq!(play.world.ents[id].origin.z, 0., "it stays while someone is on it");
    play.feet = AWAY;
    ride(&mut play, 2.3);
    assert_eq!(play.world.ents[id].origin.z, -100., "a second after they leave it goes down");
}

#[test]
fn a_platform_with_a_name_is_sent_by_its_use_alone() {
    let named: Keys = &[("classname", "func_plat"), ("model", "*0"), ("height", "100"), ("targetname", "up"), ("opentarget", "field")];
    let mut play = Play::new("platuse", &[START, named, FIELD], &[]);
    let (id, field) = (play.find("up"), play.find("field"));
    play.feet = vec3(0., 0., -100.);
    ride(&mut play, 1.);
    assert_eq!(play.world.ents[id].origin.z, -100.);
    play.world.fire_named("up", None);
    ride(&mut play, 0.8);
    assert_eq!(play.world.ents[id].origin.z, 0.);
    play.go(0.1);
    assert!(play.world.ents[field].hidden, "its target for getting there goes off");
}

#[test]
fn a_platform_coming_down_on_someone_hurts_them_and_goes_back() {
    let plat: Keys = &[("classname", "func_plat"), ("model", "*0"), ("height", "100"), ("speed", "100"), ("targetname", "up"), ("dmg", "10")];
    let mut play = Play::new("platblock", &[START, plat], &[]);
    let id = play.find("up");
    play.world.fire_named("up", None);
    play.go(1.4);
    // Under it, with some room over his head.
    play.feet = vec3(0., 0., -100.);
    play.go(1.5);
    assert_eq!(play.world.player_health, 90.);
    assert!(play.world.ents[id].origin.z > -60., "{}", play.world.ents[id].origin);
}

const TRAIN: Keys = &[("classname", "func_train"), ("model", "*0"), ("target", "one"), ("speed", "100")];
const ONE: Keys = &[("classname", "path_corner"), ("targetname", "one"), ("target", "two"), ("origin", "0 0 -100")];
const TWO: Keys = &[("classname", "path_corner"), ("targetname", "two"), ("target", "one"), ("origin", "200 0 -100"), ("wait", "1"), ("speed", "400")];

#[test]
fn a_train_goes_round_its_corners_with_whoever_is_on_it() {
    let mut play = Play::new("train", &[START, TRAIN, ONE, TWO], &[]);
    let id = of(&play, "func_train");
    assert_eq!(play.world.ents[id].origin, vec3(0., 0., -100.), "it starts at its first corner");
    play.feet = vec3(0., 0., -100.);
    ride(&mut play, 1.1);
    let x = play.world.ents[id].origin.x;
    assert!((85. ..=105.).contains(&x), "{x}");
    assert!((play.feet.x - x).abs() < 1., "{}", play.feet);
    let mut back = again("train2", &play, &[START, TRAIN, ONE, TWO]);
    for play in [&mut play, &mut back] {
        ride(play, 1.5);
        assert_eq!(play.world.ents[id].origin.x, 200., "it waits at that corner");
        ride(play, 0.8);
        let x = play.world.ents[id].origin.x;
        assert!(x < 150., "and leaves at that corner's speed: {x}");
    }
}

#[test]
fn a_train_stands_at_a_corner_that_leads_nowhere_and_sets_off_what_corners_target() {
    let last: Keys = &[("classname", "path_corner"), ("targetname", "two"), ("origin", "50 0 0")];
    let named: Keys = &[("classname", "func_usable"), ("targetname", "two")];
    let one: Keys = &[("classname", "path_corner"), ("targetname", "one"), ("target", "two"), ("origin", "0 0 0")];
    let mut play = Play::new("trainend", &[START, TRAIN, one, last, named], &[]);
    let (id, field) = (of(&play, "func_train"), of(&play, "func_usable"));
    play.go(0.3);
    assert!(play.world.ents[field].hidden);
    play.go(2.);
    assert_eq!(play.world.ents[id].origin.x, 50.);
}

#[test]
fn a_train_waits_for_whoever_is_in_its_way() {
    let train: Keys = &[("classname", "func_train"), ("model", "*1"), ("target", "one"), ("speed", "100")];
    let mut play = Play::new("trainblock", &[START, train, ONE, TWO], &[]);
    let id = of(&play, "func_train");
    play.feet = vec3(150., 0., -100.);
    play.go(2.);
    let x = play.world.ents[id].origin.x;
    assert!((60. ..76.).contains(&x), "{x}");
    play.feet = AWAY;
    play.go(1.5);
    assert_eq!(play.world.ents[id].origin.x, 200.);
}

#[test]
fn what_a_script_moves_no_longer_goes_by_itself() {
    let train: Keys = &[("classname", "func_train"), ("model", "*0"), ("target", "one"), ("speed", "100"), ("script_targetname", "car")];
    let up: Keys = &[("classname", "ref_tag"), ("targetname", "up"), ("origin", "0 0 90")];
    let script = vec![wait(500.), affect("car", 56.), (21, vec![word(49), text("up"), number(54.), number(200.)]), end()];
    let mut play = Play::new("taken", &[START, RUNNER, train, ONE, TWO, up], &[("a", script)]);
    let id = of(&play, "func_train");
    play.go(3.);
    assert_eq!(play.world.ents[id].origin, vec3(0., 0., 90.));
}

#[test]
fn a_timer_goes_off_again_and_again_until_it_is_used() {
    let timer: Keys = &[("classname", "func_timer"), ("targetname", "clock"), ("wait", "1"), ("random", "0.2"), ("spawnflags", "1"), ("target", "count")];
    let counter: Keys = &[("classname", "target_counter"), ("targetname", "count"), ("count", "100"), ("target2", "none")];
    let mut play = Play::new("timer", &[START, timer, counter], &[]);
    let counter = play.find("count");
    let left = |play: &Play| play.world.ents[counter].key("count").unwrap().parse::<f32>().unwrap();
    play.go(0.3);
    assert_eq!(left(&play), 99.);
    play.go(5.);
    assert!((93. ..=95.).contains(&left(&play)), "{}", left(&play));
    let mut back = again("timer2", &play, &[START, timer, &[("classname", "target_counter"), ("targetname", "count"), ("count", "100"), ("target2", "none")]]);
    let was = left(&play);
    back.go(2.6);
    assert!(left(&back) < was);
    play.world.fire_named("clock", None);
    // What it set off just before is still counted.
    play.go(0.2);
    let was = left(&play);
    play.go(4.);
    assert_eq!(left(&play), was, "used, it stops");
    play.world.fire_named("clock", None);
    play.go(0.2);
    assert_eq!(left(&play), was - 1., "and used again it goes off at once");
}

#[test]
fn a_bobbing_brush_goes_up_and_down_and_stands_when_used() {
    let bobs: Keys = &[("classname", "func_bobbing"), ("model", "*0"), ("speed", "4"), ("height", "10"), ("targetname", "bob")];
    let mut play = Play::new("bobs", &[START, bobs], &[]);
    let id = play.find("bob");
    play.feet = Vec3::ZERO;
    ride(&mut play, 1.);
    let z = play.world.ents[id].origin.z;
    assert!((z - 10.).abs() < 0.3, "{z}");
    assert!((play.feet.z - z).abs() < 1.5, "{}", play.feet);
    ride(&mut play, 2.);
    assert!((play.world.ents[id].origin.z + 10.).abs() < 0.3);
    play.world.fire_named("bob", None);
    play.go(0.1);
    let stands = play.world.ents[id].origin;
    play.go(1.);
    assert_eq!(play.world.ents[id].origin, stands);
    let mut back = again("bobs2", &play, &[START, bobs]);
    back.world.fire_named("bob", None);
    back.go(0.5);
    assert_ne!(back.world.ents[id].origin, stands);
}

#[test]
fn a_turning_brush_takes_its_riders_round() {
    let turns: Keys = &[("classname", "func_rotating"), ("model", "*0"), ("speed", "90")];
    let mut play = Play::new("turns", &[START, turns], &[]);
    let id = of(&play, "func_rotating");
    play.feet = vec3(100., 0., 0.);
    ride(&mut play, 1.);
    assert!(play.world.ents[id].rotation.angle_between(Quat::from_rotation_z(90f32.to_radians())) < 0.1);
    assert!(play.feet.distance(vec3(0., 100., 0.)) < 10., "{}", play.feet);
}

#[test]
fn a_pendulum_swings_both_ways() {
    let swings: Keys = &[("classname", "func_pendulum"), ("model", "*0"), ("speed", "20")];
    let mut play = Play::new("swings", &[START, swings], &[]);
    let id = of(&play, "func_pendulum");
    let mut most = (0f32, 0f32);
    for _ in 0..100 {
        play.go(0.05);
        let roll = 2. * play.world.ents[id].rotation.x.asin().to_degrees();
        most = (most.0.min(roll), most.1.max(roll));
    }
    assert!((-20.1..-19.).contains(&most.0) && (19. ..20.1).contains(&most.1), "{most:?}");
}

#[test]
fn a_script_uses_a_stasis_door() {
    let door: Keys = &[("classname", "func_stasis_door"), ("model", "*1"), ("targetname", "exit"), ("script_targetname", "exit")];
    let mut play = Play::new("scriptuse", &[START, RUNNER, door], &[("a", vec![say(30, &["exit"])])]);
    let id = play.find("exit");
    play.go(1.4);
    assert!(!solid(&play, id));
}

const FLIES: Keys = &[("classname", "ambient_etherian_fliers"), ("target", "one"), ("target2", "field"), ("origin", "0 0 0")];

/// TC-4 (R-EF-009.C3): the fireflies fly round their path, a saved game goes on with them, and shot
/// down they set off what waits for that rather than the corner they fly to.
#[test]
fn fireflies_fly_round_their_path_and_set_off_what_waits_for_their_end() {
    let entities: &[Keys] = &[START, FLIES, ONE, TWO, FIELD];
    let mut play = Play::new("flies", entities, &[]);
    let (id, field) = (of(&play, "ambient_etherian_fliers"), of(&play, "func_usable"));
    let near = |play: &mut Play, to: Vec3| {
        (0..100).any(|_| {
            play.go(0.05);
            play.world.ents[id].origin.distance(to) < 24.
        })
    };
    assert!(near(&mut play, vec3(0., 0., -100.)) && near(&mut play, vec3(200., 0., -100.)));
    assert_eq!(play.world.loops.get(&id).map(|s| s.contains("firefly")), Some(true));
    let mut back = again("flies2", &play, entities);
    for play in [&mut play, &mut back] {
        assert!(near(play, vec3(0., 0., -100.)), "round again: {}", play.world.ents[id].origin);
        play.world.hurt_at(id, 30., None, "bullet", None);
        play.go(0.1);
        assert!(!play.world.ents[id].removed, "it takes more than that");
        let was = play.world.ents[field].hidden;
        play.world.hurt_at(id, 30., None, "bullet", None);
        play.go(0.2);
        assert!(play.world.ents[id].removed && play.world.ents[field].hidden != was);
        assert!(!play.world.loops.contains_key(&id));
    }
}

/// Those with no path stay about their place.
#[test]
fn fireflies_without_a_path_stay_where_they_are() {
    let lone: Keys = &[("classname", "ambient_etherian_fliers"), ("origin", "0 0 0")];
    let mut play = Play::new("lone", &[START, lone], &[]);
    let id = of(&play, "ambient_etherian_fliers");
    for _ in 0..200 {
        play.go(0.05);
        assert!(play.world.ents[id].origin.length() < 80.);
    }
}

/// TC-4 (R-EF-009.C3): the menders fly to what is broken and make it whole, which sets off its
/// second target; it can be broken again, and those told to stay by it do. A saved game goes on with them.
#[test]
fn menders_make_what_is_broken_whole_again() {
    let menders: Keys = &[("classname", "ambient_etherian_fixits"), ("spawnflags", "1"), ("origin", "0 0 0")];
    let post: Keys = &[("classname", "misc_model_breakable"), ("targetname", "post"), ("origin", "300 0 0"), ("spawnflags", "5"), ("health", "5"), ("target", "off"), ("target2", "on")];
    let far: Keys = &[("classname", "misc_model_breakable"), ("targetname", "far"), ("origin", "3000 0 0"), ("spawnflags", "5"), ("health", "5")];
    let off: Keys = &[("classname", "target_counter"), ("targetname", "off"), ("count", "9")];
    let on: Keys = &[("classname", "target_counter"), ("targetname", "on"), ("count", "9")];
    let entities: &[Keys] = &[START, menders, post, far, off, on];
    let mut play = Play::new("mends", entities, &[]);
    let (id, post, far) = (of(&play, "ambient_etherian_fixits"), play.find("post"), play.find("far"));
    let left = |play: &Play, name| play.world.ents[play.find(name)].key("count").map(str::to_owned).unwrap();
    play.go(3.);
    assert!(play.world.ents[id].origin.length() < 80., "nothing is broken yet");
    play.world.fire_named("far", None);
    play.world.fire_named("post", None);
    play.go(1.);
    assert!(play.world.can_be_mended(post) && left(&play, "off") == "8" && left(&play, "on") == "9");
    let mut back = again("mends2", &play, entities);
    for play in [&mut play, &mut back] {
        play.go(8.);
        assert!(!play.world.can_be_mended(post) && play.world.ents[post].solid && left(play, "on") == "8");
        assert!(play.world.can_be_mended(far), "too far to be seen");
        play.go(4.);
        assert!(play.world.ents[id].origin.distance(vec3(300., 0., 0.)) < 80., "they stay by it");
        play.world.hurt_at(post, 9., None, "bullet", None);
        assert!(play.world.can_be_mended(post));
        play.go(4.);
        assert_eq!((left(play, "off").as_str(), left(play, "on").as_str()), ("7", "7"));
    }
}
