//! TC-1 (R-EF-008): sides and senses, and what harm does.
use super::super::acting::pushing;
use super::super::figures::Manner;
use super::*;
use crate::bsp::Bsp;

const FAR: Vec3 = vec3(-400., -400., 0.);

pub(in crate::arena::script) fn arm(attack: Attack, range: f32) -> Arm {
    Arm { name: "gun".into(), attack, range, burst: (1, 1), between: 0.1, pause: 0.5, sound: String::new(), clips: Vec::new(), ready: None }
}
pub(in crate::arena::script) fn fight() -> Fight {
    let gun = arm(Attack::Ray { damage: 5., chance: 1., stray: 0. }, 1024.);
    Fight { sight: 1024., across: 60., up: 45., hearing: 1024., vigilance: 0.1, aggression: 4., stance: Stance::Stands, arm: Some(gun), ..Fight::default() }
}
pub(in crate::arena::script) fn someone(team: &str, against: &str, fight: Fight) -> State {
    let manner = Manner { stand: "STAND".into(), walk: "WALK".into(), run: "RUN".into(), die: "DIE".into(), crouch: Default::default() };
    let sides = (team.to_owned(), against.to_owned());
    State { team: sides.0, enemy_team: sides.1, half_width: 16., height: 56., health: 100., max_health: 100., scale: 1., falls: true, yaw_speed: 90., walk_speed: 100., run_speed: 300., manner, fight: Some(Box::new(fight)), ..State::default() }
}
pub(in crate::arena::script) fn put(world: &mut World, at: Vec3, state: State) -> usize {
    world.add_named(Ent { origin: at, solid: true, figure: Some(Figure::new(state)), ..Ent::default() })
}
/// The player of one side, and nobody else.
pub(in crate::arena::script) fn place(player: Vec3) -> (World, Solid) {
    let mut walled = Bsp::two_boxes();
    walled.world_brushes = 0..2;
    let mut world = World::new(&walled);
    world.ents[0].origin = player;
    world.ents[0].keys.insert(PLAYER_TEAM.into(), "blue".into());
    world.player_health = 100.;
    (world, Solid::from_bsp(&walled).unwrap())
}
pub(in crate::arena::script) fn go(world: &mut World, solid: &Solid, seconds: f32) {
    let mut assets = Assets::fixture();
    for _ in 0..(seconds * 20.).round() as usize {
        world.time += 0.05;
        world.hear_noises();
        tick(world, &mut assets, Some(solid));
        figures::tick(world, Some(solid), 0.05);
    }
}
pub(in crate::arena::script) fn state(world: &World, id: usize) -> &State {
    &world.ents[id].figure.as_ref().unwrap().state
}
fn mind(world: &World, id: usize) -> &Mind {
    &state(world, id).fight.as_ref().unwrap().mind
}

/// C3: sides fight when either is against the other, and never within one.
#[test]
fn sides_fight_those_they_are_against() {
    for (a, b, fight) in [(("red", "blue"), ("blue", ""), true), (("blue", ""), ("RED", "Blue"), true), (("red", "blue"), ("red", "blue"), false), (("blue", ""), ("green", ""), false), (("", ""), ("", ""), false), (("red", "red"), ("red", "blue"), false)] {
        assert_eq!(hostile(a, b), fight, "{a:?} {b:?}");
    }
}

/// C1: by sight, as far and as far round as it can see, and not through a wall.
#[test]
fn one_sees_an_enemy_before_it() {
    let sees = |player: Vec3, at: Vec3, sight: f32| {
        let (mut world, solid) = place(player);
        let id = put(&mut world, at, someone("red", "blue", Fight { sight, arm: None, ..fight() }));
        go(&mut world, &solid, 0.3);
        mind(&world, id).enemy == Some(0)
    };
    let at = vec3(-400., -100., 24.);
    assert!(sees(vec3(-200., -100., 0.), at, 1024.));
    assert!(!sees(vec3(-600., -100., 0.), at, 1024.), "behind it");
    assert!(!sees(vec3(-200., -100., 0.), at, 150.), "too far");
    // It looks along x; the slab is between.
    let (mut world, solid) = place(vec3(32., 100., 0.));
    let id = put(&mut world, vec3(32., -100., 24.), someone("red", "blue", Fight { across: 180., ..fight() }));
    go(&mut world, &solid, 0.5);
    assert_eq!(mind(&world, id).enemy, None);
    world.ents[0].origin = vec3(200., -100., 0.);
    go(&mut world, &solid, 0.5);
    assert_eq!(mind(&world, id).enemy, Some(0));
}

/// C1: by sound: one alone makes it look there, several and it knows; its own side's are nothing.
#[test]
fn one_hears_an_enemy_behind_it() {
    let (mut world, solid) = place(vec3(-600., -100., 0.));
    let id = put(&mut world, vec3(-300., -100., 24.), someone("red", "blue", Fight { vigilance: 0.2, arm: None, ..fight() }));
    let player = world.player;
    world.make_noise(vec3(-600., -100., 0.), Some(player));
    let mut assets = Assets::fixture();
    world.hear_noises();
    tick(&mut world, &mut assets, Some(&solid));
    assert!(mind(&world, id).enemy.is_none() && state(&world, id).facing.is_some());
    world.make_noise(vec3(-600., -100., 0.), Some(player));
    world.hear_noises();
    assert_eq!(mind(&world, id).enemy, Some(player));
    // One of its own side's.
    let other = put(&mut world, vec3(-300., -300., 24.), someone("red", "blue", Fight { vigilance: 0., arm: None, ..fight() }));
    world.make_noise(vec3(-300., -200., 0.), Some(id));
    world.hear_noises();
    assert_eq!(mind(&world, other).enemy, None);
}

/// C1, C3: harm shows it who did it; the peaceful bear it.
#[test]
fn one_hurt_from_behind_turns_on_who_did_it() {
    let (mut world, solid) = place(vec3(-600., -100., 0.));
    let id = put(&mut world, vec3(-300., -100., 24.), someone("red", "blue", Fight { stance: Stance::Quiet, ..fight() }));
    let friend = put(&mut world, vec3(-300., -300., 24.), someone("blue", "", fight()));
    let player = world.player;
    for who in [id, friend] {
        world.hurt_at(who, 10., Some(player), "gun", None);
    }
    assert_eq!((mind(&world, id).enemy, mind(&world, friend).enemy), (Some(player), None));
    assert!(world.stage.harmed.contains(&(id, false)) && world.stage.told.contains(&(friend, Told::HurtByOwn)));
    go(&mut world, &solid, 1.5);
    assert!(world.player_health < 100., "it fights back");
}

/// C2: it shoots the player with its pause between, not before it has reacted; and none of its own.
#[test]
fn one_shoots_in_its_own_time() {
    let (mut world, solid) = place(vec3(-200., -100., 0.));
    let id = put(&mut world, vec3(-400., -100., 24.), someone("red", "blue", Fight { reaction: 0.5, ..fight() }));
    go(&mut world, &solid, 0.4);
    assert_eq!(world.player_health, 100.);
    go(&mut world, &solid, 2.);
    let health = world.player_health;
    assert!((75. ..=90.).contains(&health), "{health}");
    assert!(world.stage.told.contains(&(id, Told::Attacks)));
    // Another of its side steps in front.
    let other = put(&mut world, vec3(-300., -100., 24.), someone("red", "blue", Fight { arm: None, ..fight() }));
    go(&mut world, &solid, 2.);
    assert_eq!((world.player_health, state(&world, other).health), (health, 100.));
    // Told to hold its fire.
    world.ents[other].removed = true;
    world.ents[id].figure.as_mut().unwrap().state.fight.as_mut().unwrap().holds_fire = true;
    go(&mut world, &solid, 2.);
    assert_eq!(world.player_health, health);
}

/// C2: with blows it goes up to the player past the map's points, and strikes.
#[test]
fn one_comes_round_a_wall_to_strike() {
    let (mut world, solid) = place(vec3(32., 100., 0.));
    for at in [vec3(-60., -80., 24.), vec3(-60., 80., 24.)] {
        world.add_named(Ent { origin: at, class: "waypoint".into(), ..Ent::default() });
    }
    let club = arm(Attack::Blow { damage: 7. }, 64.);
    let id = put(&mut world, vec3(32., -100., 24.), someone("red", "blue", Fight { stance: Stance::Chases, charges: true, arm: Some(club), ..fight() }));
    let player = world.player;
    world.ents[id].figure.as_mut().unwrap().state.fight.as_mut().unwrap().mind.take(Some(player), 0.);
    go(&mut world, &solid, 5.);
    let far = world.ents[id].origin.distance(vec3(32., 100., 24.));
    assert!((pushing::PERSONAL_SPACE - 8. ..=64.).contains(&far), "{far}");
    assert!(world.player_health < 100. && state(&world, id).walk.is_none());
}

/// C2: two whom the map puts inside each other, or at one place, still both come, and not as one.
#[test]
fn two_in_each_other_come_apart() {
    for second in [vec3(-379., -279., 24.), vec3(-400., -300., 24.)] {
        let (mut world, solid) = place(vec3(-100., -300., 0.));
        let club = || Some(arm(Attack::Blow { damage: 0. }, 64.));
        let two = [vec3(-400., -300., 24.), second].map(|at| put(&mut world, at, someone("red", "blue", Fight { stance: Stance::Chases, charges: true, arm: club(), ..fight() })));
        go(&mut world, &solid, 4.);
        for id in two {
            let far = world.ents[id].origin.distance(vec3(-100., -300., 24.));
            assert!(far < 110., "{far}");
        }
        let apart = world.ents[two[0]].origin.distance(world.ents[two[1]].origin);
        assert!(apart > 25., "{apart}");
    }
}

/// C2: a friend standing in a passage, or beside the way near the player, doesn't keep one from coming.
#[test]
fn one_squeezes_past_a_friend_in_its_way() {
    for friend in [vec3(-350., -300., 24.), vec3(-270., -320., 24.)] {
        let (mut world, solid) = place(vec3(-100., -300., 0.));
        put(&mut world, friend, someone("red", "blue", Fight { arm: None, sight: 1., ..fight() }));
        let club = arm(Attack::Blow { damage: 0. }, 64.);
        let id = put(&mut world, vec3(-400., -300., 24.), someone("red", "blue", Fight { stance: Stance::Chases, charges: true, arm: Some(club), ..fight() }));
        go(&mut world, &solid, 2.2);
        assert!(world.ents[id].origin.x > -180., "{friend}: {}", world.ents[id].origin);
    }
}

/// C3: those of the player's side who fight shoot the enemy, and win.
#[test]
fn a_friend_fights_beside_the_player() {
    let (mut world, solid) = place(FAR);
    let friend = put(&mut world, vec3(-400., -100., 24.), someone("blue", "", fight()));
    let enemy = put(&mut world, vec3(-200., -100., 24.), State { health: 20., ..someone("red", "blue", Fight { arm: None, ..fight() }) });
    go(&mut world, &solid, 5.);
    assert!(state(&world, enemy).dead && !world.ents[enemy].solid);
    assert!(world.stage.harmed.contains(&(enemy, true)));
    assert_eq!((mind(&world, friend).enemy, world.player_health), (None, 100.));
}

/// C4: what keeps it from harm or from death, and pain that stops it.
#[test]
fn harm_heeds_what_the_scripts_say() {
    let (mut world, _) = place(FAR);
    let player = world.player;
    let mut hurt = |fight: Fight| {
        let id = put(&mut world, vec3(-200., -100., 24.), someone("red", "blue", fight));
        world.hurt_at(id, 500., Some(player), "gun", None);
        state(&world, id).health
    };
    assert_eq!(hurt(Fight { invincible: true, ..fight() }), 100.);
    assert_eq!(hurt(Fight { undying: true, ..fight() }), 1.);
    assert!(hurt(fight()) <= 0.);
    let id = put(&mut world, vec3(-200., -100., 24.), someone("red", "blue", Fight { pains: vec!["OUCH".into()], ..fight() }));
    world.hurt_at(id, 5., Some(player), "gun", None);
    assert_eq!(state(&world, id).torso.as_ref().map(|p| p.clip.as_str()), Some("OUCH"));
    assert!(mind(&world, id).flinches > world.time);
}

/// C6: such as adapt take nothing more from a weapon after so many hits by it, whichever was hit.
#[test]
fn a_weapon_stops_working_on_those_who_adapt() {
    let (mut world, _) = place(FAR);
    let player = world.player;
    let shield = || Fight { shield: Some(Shield { after: 3, never: vec!["clever".into()], ..Default::default() }), ..fight() };
    let two = [(); 2].map(|_| put(&mut world, vec3(-200., -100., 24.), someone("red", "blue", shield())));
    for hit in 0..5 {
        world.hurt_at(two[hit % 2], 10., Some(player), "gun", None);
    }
    assert_eq!(two.map(|id| state(&world, id).health), [90., 90.]);
    assert_eq!(world.stage.told.iter().filter(|t| t.1 == Told::Adapted).count(), 1);
    world.hurt_at(two[0], 10., Some(player), "other", None);
    assert_eq!(state(&world, two[0]).health, 80.);
    for _ in 0..5 {
        world.hurt_at(two[0], 10., Some(player), "clever", None);
    }
    assert_eq!(state(&world, two[0]).health, 30.);
}

/// One told to leave everyone be, who has been roused by the player all the same, is against them.
#[test]
fn whoever_is_after_the_player_is_against_them() {
    let (mut world, _) = place(FAR);
    let id = put(&mut world, vec3(-200., -100., 24.), someone("red", "", fight()));
    assert!(!against_player(&world, id));
    let player = world.player;
    let mind = &mut world.ents[id].figure.as_mut().unwrap().state.fight.as_mut().unwrap().mind;
    mind.take(Some(player), 0.);
    assert!(against_player(&world, id));
}

/// TC-5 (R-EF-010.C6): a gun against its side is its enemy, seen for all that the gun's own box
/// stands in the line, while it is on.
#[test]
fn one_fights_a_gun_that_stands_against_it() {
    for on in [true, false] {
        let (mut world, mut solid) = place(vec3(-600., -100., 0.));
        world.ents[0].keys.insert(PLAYER_UNSEEN.into(), "1".into());
        let gun = crate::arena::script::turrets::Turret { team: "red".into(), against: "blue".into(), off: !on, ..Default::default() };
        let mut e = Ent { origin: vec3(-200., -100., 24.), ..Ent::default() };
        e.fit(crate::arena::script::fixtures::Fixture { min: Vec3::splat(-16.), max: Vec3::splat(16.), solid: true, health: Some(100.), turret: Some(Box::new(gun)), ..Default::default() });
        let turret = world.add_named(e);
        let one = put(&mut world, vec3(-340., -100., 24.), someone("blue", "", fight()));
        solid.set_dynamic(world.colliders());
        go(&mut world, &solid, 2.);
        assert_eq!(mind(&world, one).enemy, on.then_some(turret));
        assert_eq!(world.ents[turret].durability.is_some_and(|left| left < 100.), on, "{:?}", world.ents[turret].durability);
    }
}

/// TC-3 (C7): a hit stops one as often as its game says, by how hard it is.
#[test]
fn one_shows_pain_as_often_as_it_should() {
    for (small, big, harm, shows) in [(1., 0., 5., true), (0., 1., 5., false), (0., 1., 50., true), (1., 0., 50., false)] {
        let (mut world, _) = place(FAR);
        let wounded = Fight { pains: vec!["PAIN".into()], winces: Some(Winces { small, big, from: 50. }), ..fight() };
        let id = put(&mut world, vec3(-400., -100., 24.), someone("red", "blue", wounded));
        world.time = 10.;
        world.hurt_at(id, harm, Some(0), "gun", None);
        assert_eq!(state(&world, id).torso.is_some(), shows, "{small} {big} {harm}");
    }
}

/// TC-3 (C7): one busy with somebody else turns on the player who hurts it, as often as its game says.
#[test]
fn one_fighting_another_may_turn_on_the_player() {
    for (turns, enemy) in [(0., Some(true)), (1., Some(false))] {
        let (mut world, solid) = place(vec3(-400., -500., 0.));
        let id = put(&mut world, vec3(-400., -100., 24.), someone("red", "blue", Fight { turns, arm: None, ..fight() }));
        let other = put(&mut world, vec3(-300., -100., 24.), someone("blue", "red", Fight { arm: None, ..fight() }));
        go(&mut world, &solid, 0.5);
        assert!(mind(&world, id).enemy == Some(other) && mind(&world, id).sees);
        world.hurt_at(id, 5., Some(0), "gun", None);
        assert_eq!(mind(&world, id).enemy.map(|e| e == other), enemy);
    }
}

/// TC-3 (C7): a shot that goes after its shooter's enemy turns to where that one has gone.
#[test]
fn a_shot_may_go_after_its_shooters_enemy() {
    let (mut world, solid) = place(vec3(-200., -500., 0.));
    let id = put(&mut world, vec3(-400., -500., 24.), someone("red", "blue", Fight { holds_fire: true, ..fight() }));
    go(&mut world, &solid, 0.5);
    world.rounds.insert("rocket".into(), Some(arsenal::Round { speed: 100., pursues: Some(0.1), life: Some(10.), ..Default::default() }));
    arsenal::launch(&mut world, &mut Assets::fixture(), "rocket", vec3(-380., -500., 30.), Vec3::X, id);
    world.ents[0].origin = vec3(-300., -400., 0.);
    let mut shot = world.flying.pop().unwrap();
    super::super::homing::pursue(&world, 0.1, &mut shot);
    assert_eq!(shot.velocity, Vec3::X * 100., "not at once");
    world.time += 0.2;
    super::super::homing::pursue(&world, 0.1, &mut shot);
    assert!(shot.velocity.y > 40. && (shot.velocity.length() - 100.).abs() < 0.1, "{}", shot.velocity);
}

/// TC-1 (R-EF-008): what a check aims at on one behind low cover is the head that shows over it.
#[test]
fn a_head_over_cover_can_be_aimed_at() {
    let (mut world, _) = place(Vec3::ZERO);
    let id = put(&mut world, vec3(200., 0., 24.), someone("red", "blue", fight()));
    let eye = vec3(0., 0., 50.);
    let at = |world: &World| world.foe_in_sight(None, eye, 1024., &[]).zip(world.aim_point(None, eye, 1024.));
    let (first, middle) = at(&world).unwrap();
    assert_eq!(first, id);
    let (low, high) = figures::target(&world.ents[id]).unwrap();
    assert_eq!(middle, (low + high) * 0.5);
    put(&mut world, vec3(160., 0., 24.), State { height: 40., ..someone("blue", "", fight()) });
    let (second, head) = at(&world).unwrap();
    assert_eq!((second, head.z), (id, high.z - 6.));
    // Nothing of it shows.
    put(&mut world, vec3(120., 0., 24.), State { height: 90., ..someone("blue", "", fight()) });
    assert_eq!(at(&world), None);
}
