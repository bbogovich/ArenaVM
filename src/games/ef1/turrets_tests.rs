//! TC-1 to TC-4, TC-6 and TC-7 (R-EF-010), TC-12 (R-EF-003): turrets, from made-up entities.
use super::*;
use crate::arena::script::fighters::{PLAYER_AGAINST, PLAYER_TEAM, PLAYER_UNSEEN};
use crate::arena::script::fixtures::Version;
use crate::arena::script::turrets::{tick, ARM, HEAD};
use crate::arena::script::world::{Ent, Event, World, PLACED_BASE};
use crate::assets::Assets;
use crate::games::ef1::RULES;

fn keys(text: &str) -> Keys {
    format!("classname=misc_turret;{text}").split(';').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect()
}
struct Room {
    w: World,
    a: Assets,
    turret: usize,
}
/// A turret at the origin facing along x, and the player `at`.
fn room(text: &str, at: Vec3) -> Room {
    let mut w = World::default();
    (w.rules, w.player_health, w.time) = (&RULES, 100., 10.);
    let mut player = Ent::default();
    (player.name, player.class, player.origin) = ("player".into(), "player".into(), at);
    player.keys.insert(PLAYER_TEAM.into(), "starfleet".into());
    player.keys.insert(PLAYER_AGAINST.into(), String::new());
    w.player = w.add_named(player);
    let mut e = Ent::default();
    (e.class, e.name, e.map_index, e.loose, e.triggerable) = ("misc_turret".into(), "turret1".into(), Some(7), true, true);
    e.fit(fixture(&keys(text)));
    let turret = w.add_named(e);
    Room { w, a: Assets::fixture(), turret }
}
impl Room {
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / 0.05).round() as usize {
            tick(&mut self.w, &mut self.a, None, 0.05);
            self.w.time += 0.05;
        }
    }
    fn aim(&self) -> &crate::arena::script::turrets::Aim {
        self.w.ents[self.turret].turret.as_ref().unwrap()
    }
    fn shots(&self) -> usize {
        self.w.flying.len()
    }
}

#[test]
fn it_turns_to_the_player_and_fires_after_a_moment() {
    let mut r = room("", vec3(300., 100., -40.));
    r.run(0.5);
    assert!(r.aim().enemy.is_some());
    assert!(r.aim().yaw > 0. && r.aim().yaw <= 15.1, "30 degrees a second: {}", r.aim().yaw);
    assert_eq!(r.shots(), 0, "not for a second");
    r.run(2.);
    assert!(r.shots() >= 2);
    assert!((r.aim().yaw - 19.).abs() < 3. && r.aim().pitch < 0., "{:?}", r.aim());
    let shot = r.w.flying.last().unwrap();
    assert_eq!(shot.owner, r.turret);
    assert!(shot.velocity.normalize().dot((vec3(300., 100., -12.) - shot.at).normalize()) > 0.99, "{:?}", shot.velocity);
}

#[test]
fn its_arm_swings_no_further_than_sixty_degrees() {
    let mut r = room("", vec3(-300., 30., 0.));
    r.run(4.);
    assert!((r.aim().yaw - 60.).abs() < 0.01, "{}", r.aim().yaw);
}

#[test]
fn it_leaves_alone_whom_it_should() {
    for (text, at, unseen) in [("", vec3(600., 0., 0.), false), ("radius=200", vec3(300., 0., 0.), false), ("", vec3(300., 0., 0.), true), ("spawnflags=1", vec3(300., 0., 0.), false)] {
        let mut r = room(text, at);
        if unseen {
            r.w.ents[r.w.player].keys.insert(PLAYER_UNSEEN.into(), "1".into());
        }
        r.run(3.);
        assert_eq!((r.shots(), r.aim().enemy), (0, None), "{text} {at}");
    }
    let mut r = room("", vec3(300., 0., 0.));
    r.w.ents[r.w.player].keys.insert(PLAYER_TEAM.into(), "dreadnought".into());
    r.run(3.);
    assert_eq!(r.shots(), 0, "its own side");
}

#[test]
fn use_switches_it_on_and_off() {
    let mut r = room("spawnflags=3", vec3(300., 0., 0.));
    r.run(2.);
    assert_eq!(r.shots(), 0);
    r.w.fire_plainly(r.turret);
    r.run(2.);
    let fired = r.shots();
    assert!(fired > 0);
    r.w.fire_plainly(r.turret);
    r.run(2.);
    assert_eq!(r.shots(), fired);
}

#[test]
fn broken_it_stands_still_and_stays_broken() {
    let mut r = room("health=30", vec3(300., 0., 0.));
    let drawn = |w: &World| w.transforms(&|_| Vec3::ZERO).iter().map(|t| t.0).collect::<Vec<_>>();
    assert_eq!(drawn(&r.w), [Version::Whole.drawn_as(7), PLACED_BASE * ARM + 7, PLACED_BASE * HEAD + 7]);
    r.w.hurt(r.turret, 29., None);
    assert_eq!(r.w.ents[r.turret].version, Version::Whole);
    r.w.hurt(r.turret, 1., None);
    assert_eq!(r.w.ents[r.turret].version, Version::Broken);
    assert_eq!(drawn(&r.w), [Version::Broken.drawn_as(7)], "its base alone");
    r.w.fire_plainly(r.turret);
    r.run(3.);
    assert_eq!(r.shots(), 0);
    assert!(r.w.ents[r.turret].solid, "its base still stops");
}

#[test]
fn at_rest_its_parts_stand_where_the_map_has_them() {
    let r = room("angle=90", vec3(5000., 0., 0.));
    for (id, offset, turn) in r.w.transforms(&|_| Vec3::ZERO) {
        assert!(offset.length() < 0.01 && turn.angle_between(Quat::IDENTITY) < 0.01, "{id}: {offset} {turn}");
    }
    assert!(stands(&keys("angle=90"))[2].distance(vec3(18., 0., 4.)) < 0.01, "the map's angle turns it where drawn");
    let turned = fixture(&keys("angle=90"));
    assert!(turned.max.y >= 26. - 0.01 && turned.max.x <= 12.01, "its box is turned: {}", turned.max);
    assert!(stands(&keys("spawnflags=2"))[2].distance(vec3(14., 0., 2.)) < 0.01);
}

#[test]
fn the_two_makes_differ() {
    let (dn, forge) = (turret(&keys("dmg=10")), turret(&keys("spawnflags=2;dmg=10")));
    assert_eq!((dn.team.as_str(), dn.damage, dn.shots.len(), dn.radius, dn.turn), ("dreadnought", 10., 2, 512., 30.));
    assert_eq!((forge.team.as_str(), forge.damage, forge.splash, forge.speed), ("forge", 3., 4., 500.));
    let f = fixture(&keys(""));
    assert_eq!((f.health, f.blast, f.solid), (Some(100.), Some((10., 25.)), true));
}

#[test]
fn a_save_keeps_it_broken_or_as_it_stood() {
    use crate::arena::script::savestate::{apply, capture};
    let mut r = room("health=30", vec3(300., 100., 0.));
    r.run(1.);
    let aimed = (r.aim().yaw, r.aim().on);
    let save = capture(&r.w, None, "dn3", Vec3::ZERO, 0., 0., Vec::new());
    let mut again = room("health=30", vec3(300., 100., 0.));
    apply(&save, &mut again.w, None, &mut again.a);
    assert_eq!((again.aim().yaw, again.aim().on), aimed);
    r.w.hurt(r.turret, 30., None);
    let save = capture(&r.w, None, "dn3", Vec3::ZERO, 0., 0., Vec::new());
    let mut again = room("health=30", vec3(300., 100., 0.));
    apply(&save, &mut again.w, None, &mut again.a);
    assert_eq!(again.w.ents[again.turret].version, Version::Broken);
    again.run(3.);
    assert_eq!(again.shots(), 0);
}

/// TC-12 (R-EF-003.C10): a turret's shot has the images its game names for that weapon.
#[test]
fn its_shot_is_drawn_as_the_games_data_names_it() {
    let mut r = room("", vec3(300., 0., -8.));
    r.run(1.4);
    let shot = &r.w.flying[0].round;
    assert_eq!(shot.look.len(), 3);
    assert!(matches!(shot.look[0], Part::Tail { shader: "gfx/misc/yellowtrail", .. }));
    let forge = turret(&keys("spawnflags=2"));
    assert!(forge.look.iter().any(|p| matches!(p, Part::Sprite { shader: "gfx/misc/sunny_flare", .. })));
}

impl Room {
    /// The sounds made since last asked, by their file's name.
    fn heard(&mut self) -> Vec<String> {
        let name = |e: &Event| match e {
            Event::Sound(sound, _) => sound.rsplit('/').next().map(str::to_owned),
            _ => None,
        };
        let heard = self.w.events.iter().filter_map(name).collect();
        self.w.events.clear();
        heard
    }
}

/// TC-6 (R-EF-010.C7): it is heard turning and coming to rest, and sounds its search.
#[test]
fn its_turning_and_its_search_are_heard() {
    let mut r = room("", vec3(300., 100., -40.));
    r.run(0.3);
    assert_eq!(r.heard(), ["startup.wav", "move.wav"]);
    r.run(1.5);
    let heard = r.heard();
    assert_eq!(heard.iter().filter(|s| *s == "stop.wav").count(), 1, "{heard:?}");
    assert!(!heard.contains(&"move.wav".to_owned()), "{heard:?}");
    r.w.player_health = 0.;
    r.run(3.);
    let pings = r.heard().iter().filter(|s| *s == "ping.wav").count();
    assert!((3..=4).contains(&pings), "once a second: {pings}");
}

/// TC-7 (R-EF-010.C7): each round of firing plays its head's barrels once.
#[test]
fn a_round_of_firing_plays_its_barrels() {
    let mut r = room("", vec3(300., 0., 0.));
    r.run(2.);
    let played = r.w.events.iter().filter(|e| matches!(e, Event::Replay(model) if *model == PLACED_BASE * HEAD + 7)).count();
    assert_eq!(played, r.shots().div_ceil(2), "{} shots", r.shots());
    assert!(played >= 1);
}
