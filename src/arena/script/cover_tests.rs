//! TC-4 (R-EF-008.C2): places to fight from and to hide at, chosen, taken and left. The slab of
//! the test map, 64 wide at y = 0, is what hides one.
use super::super::fighters::tests::{fight, go, place, put, someone, state};
use super::super::fighters::{Fight, Stance};
use super::super::world::Ent;
use super::*;

const CLASS: &str = "place";
/// The player's feet; a place they see, and one behind the slab.
const PLAYER: Vec3 = vec3(32., 200., 0.);
const OPEN: Vec3 = vec3(200., -150., 24.);
const BEHIND: Vec3 = vec3(32., -100., 24.);

fn point(world: &mut World, at: Vec3, flags: &str) -> usize {
    let mut e = Ent { class: CLASS.into(), origin: at, ..Ent::default() };
    e.keys.insert("spawnflags".into(), flags.into());
    world.add_named(e)
}
fn fighter(world: &mut World, at: Vec3) -> usize {
    let ahead = (PLAYER - at).truncate();
    let fight = Fight { across: 180., stance: Stance::Chases, cover: Some(Cover::among(CLASS)), charges: true, ..fight() };
    let id = put(world, at, someone("red", "blue", fight));
    world.ents[id].rotation = Quat::from_rotation_z(ahead.y.atan2(ahead.x));
    id
}
fn cover(world: &World, id: usize) -> &Cover {
    state(world, id).fight.as_ref().unwrap().cover.as_ref().unwrap()
}
/// Goes on until something is so: chance decides when.
fn until(world: &mut World, solid: &Solid, seconds: f32, so: impl Fn(&World) -> bool) {
    let end = world.time + seconds;
    while !so(world) {
        assert!(world.time < end, "{:?}", world.ents.iter().filter_map(|e| e.figure.as_ref()).filter_map(|f| f.state.fight.as_ref()).map(|f| &f.cover).collect::<Vec<_>>());
        go(world, solid, 0.05);
    }
}
fn chosen(world: &World, solid: &Solid, id: usize, hide: bool) -> Option<usize> {
    let middle = PLAYER + Vec3::Z * 30.;
    let enemy = Facing { sees: true, middle, head: middle + Vec3::Z * 25., reaches: true, runs: true };
    choose(world, Some(solid), world.ents[id].origin, state(world, id), cover(world, id), &enemy, hide)
}

/// The nearest that shows the enemy, or doesn't; not one near them, on the way to them, far off,
/// kept for an ambush or somebody else's.
#[test]
fn a_place_is_chosen_by_what_it_is_for() {
    let (mut world, solid) = place(PLAYER);
    let id = fighter(&mut world, vec3(200., 0., 24.));
    assert_eq!(chosen(&world, &solid, id, false), None);
    let (open, behind) = (point(&mut world, OPEN, "0"), point(&mut world, BEHIND, "0"));
    assert_eq!((chosen(&world, &solid, id, false), chosen(&world, &solid, id, true)), (Some(open), Some(behind)));
    point(&mut world, vec3(200., -60., 24.), "8");
    point(&mut world, vec3(120., 150., 24.), "0");
    point(&mut world, vec3(130., 90., 24.), "0");
    point(&mut world, vec3(200., -520., 24.), "0");
    assert_eq!(chosen(&world, &solid, id, false), Some(open));
    let other = fighter(&mut world, vec3(300., 0., 24.));
    let its = |world: &mut World, point| world.ents[other].figure.as_mut().unwrap().state.fight.as_mut().unwrap().cover.as_mut().unwrap().point = point;
    its(&mut world, Some(open));
    assert_eq!(chosen(&world, &solid, id, false), None);
    // The dead have none.
    figures::hurt(&mut world, other, 1000.);
    assert_eq!(chosen(&world, &solid, id, false), Some(open));
}

/// Badly hurt, it gets out of the player's sight, stays there a while and comes back out.
#[test]
fn one_badly_hurt_gets_away() {
    let (mut world, solid) = place(PLAYER);
    let id = fighter(&mut world, vec3(200., 0., 24.));
    let behind = point(&mut world, BEHIND, "0");
    // Not of its own accord.
    world.ents[id].figure.as_mut().unwrap().state.fight.as_mut().unwrap().cover.as_mut().unwrap().roams = 1.;
    go(&mut world, &solid, 0.3);
    assert_eq!(cover(&world, id).point, None);
    let player = world.player;
    world.hurt_at(id, 70., Some(player), "gun", None);
    until(&mut world, &solid, 5., |w| cover(w, id).doing == Doing::Hides);
    assert_eq!(cover(&world, id).point, Some(behind));
    assert!(world.ents[id].origin.distance(BEHIND) <= THERE, "{}", world.ents[id].origin);
    world.add_named(Ent { class: "waypoint".into(), origin: vec3(200., 0., 24.), ..Ent::default() });
    // Nobody hides for good: it goes after them again.
    until(&mut world, &solid, 30., |w| w.ents[id].origin.distance(BEHIND) > THERE);
}

/// Of its own accord it goes to a place to shoot from, and shoots from there; with nobody left to
/// fight the place is free.
#[test]
fn one_shoots_from_a_place_and_leaves_it() {
    let (mut world, solid) = place(PLAYER);
    let id = fighter(&mut world, vec3(200., 0., 24.));
    let open = point(&mut world, OPEN, "0");
    world.player_health = 1e6;
    let there = |w: &World| cover(w, id).point == Some(open) && w.ents[id].origin.distance(OPEN) <= THERE;
    until(&mut world, &solid, 60., there);
    let before = world.player_health;
    until(&mut world, &solid, 60., |w| w.player_health < before && there(w));
    world.player_health = 0.;
    go(&mut world, &solid, 0.5);
    assert_eq!((cover(&world, id).point, cover(&world, id).doing), (None, Doing::Fights));
}

/// Two never have one place, and what a script sends one to do comes before any.
#[test]
fn no_two_take_one_place() {
    let (mut world, solid) = place(PLAYER);
    let pair = [fighter(&mut world, vec3(200., 0., 24.)), fighter(&mut world, vec3(260., 0., 24.))];
    let points = [point(&mut world, OPEN, "0"), point(&mut world, vec3(300., -150., 24.), "0")];
    world.player_health = 1e6;
    let mut had = 0;
    for _ in 0..2000 {
        go(&mut world, &solid, 0.05);
        let own = pair.map(|id| cover(&world, id).point);
        assert!(own[0].is_none() || own[0] != own[1]);
        had += usize::from(own.iter().all(|p| p.is_some_and(|p| points.contains(&p))));
        if had > 20 {
            break;
        }
    }
    assert!(had > 20, "{had}");
    let ways = figures::ways(&world);
    world.ents[pair[0]].figure.as_mut().unwrap().state.go(vec3(400., 300., 24.), ways);
    go(&mut world, &solid, 0.1);
    assert_eq!(cover(&world, pair[0]).point, None);
}

/// When the enemy is out of sight one of them goes to look, and the others wait.
#[test]
fn one_of_them_hunts() {
    let (mut world, solid) = place(PLAYER);
    let pair = [fighter(&mut world, vec3(200., 0., 24.)), fighter(&mut world, vec3(260., 40., 24.))];
    go(&mut world, &solid, 0.3);
    // Behind a wall for them both: nothing is where they can see it.
    world.ents[0].origin = vec3(-420., -30., 0.);
    for id in pair {
        world.ents[id].figure.as_mut().unwrap().state.fight.as_mut().unwrap().sight = 100.;
    }
    let hunting = |world: &World| pair.iter().filter(|id| cover(world, **id).doing == Doing::Hunts).count();
    until(&mut world, &solid, 10., |w| hunting(w) > 0);
    assert_eq!(hunting(&world), 1);
    go(&mut world, &solid, LOOKS_AGAIN - 0.2);
    assert_eq!(hunting(&world), 1);
    // The one that finds no way holds the other up no longer.
    let (hunter, other) = if cover(&world, pair[0]).doing == Doing::Hunts { (pair[0], pair[1]) } else { (pair[1], pair[0]) };
    let held = |w: &World| friends(w, w.ents[other].origin, state(w, other), w.ents[0].origin).hunting;
    assert!(held(&world));
    let its = &mut world.ents[hunter].figure.as_mut().unwrap().state;
    its.walk = None;
    its.fight.as_mut().unwrap().cover.as_mut().unwrap().until = 0.;
    assert!(!held(&world));
}

/// One that can get down on its heels.
fn kneeler(world: &mut World, at: Vec3) -> usize {
    let id = fighter(world, at);
    let its = &mut world.ents[id].figure.as_mut().unwrap().state;
    (its.crouch_height, its.manner.crouch) = (40., ["DOWN", "LOW", "LOWWALK", "UP"].map(String::from));
    id
}

/// TC-5 (C2): the foremost of those who fight together kneels, so that the one behind shoots over it;
/// one alone doesn't, and with nobody left to fight it gets up.
#[test]
fn the_foremost_kneels() {
    let (mut world, solid) = place(PLAYER);
    world.player_health = 1e6;
    let front = kneeler(&mut world, vec3(200., 0., 24.));
    go(&mut world, &solid, 1.);
    assert!(!state(&world, front).crouched, "nobody is behind it");
    let back = kneeler(&mut world, vec3(260., -80., 24.));
    until(&mut world, &solid, 3., |w| state(w, front).crouched);
    assert!(state(&world, front).tall() == 40. && !state(&world, back).crouched);
    let stood = world.ents[front].origin.truncate();
    go(&mut world, &solid, 2.);
    assert_eq!(world.ents[front].origin.truncate(), stood);
    // The one behind hits the player all the while.
    let before = world.player_health;
    world.ents[front].figure.as_mut().unwrap().state.fight.as_mut().unwrap().holds_fire = true;
    until(&mut world, &solid, 10., |w| w.player_health < before);
    world.player_health = 0.;
    until(&mut world, &solid, 1., |w| !state(w, front).crouched);
}

/// TC-5 (C2): at a place it kneels too, and gets up again.
#[test]
fn one_kneels_at_its_place() {
    let (mut world, solid) = place(PLAYER);
    world.player_health = 1e6;
    let id = kneeler(&mut world, vec3(200., 0., 24.));
    let open = point(&mut world, OPEN, "0");
    until(&mut world, &solid, 60., |w| state(w, id).crouched);
    assert!(cover(&world, id).point == Some(open) && world.ents[id].origin.distance(OPEN) <= THERE);
    until(&mut world, &solid, KNEELS_THERE.1 + 0.2, |w| !state(w, id).crouched);
}

/// TC-5 (C2): one that a script made crouch isn't made to stand.
#[test]
fn one_told_to_crouch_stays_down() {
    let (mut world, solid) = place(PLAYER);
    let id = kneeler(&mut world, vec3(200., 0., 24.));
    world.ents[id].figure.as_mut().unwrap().state.crouch(true, 0.);
    world.player_health = 0.;
    go(&mut world, &solid, 1.);
    assert!(state(&world, id).crouched);
}

/// TC-5 (C2): who strikes with a blade takes no place, nor kneels, but goes for the enemy.
#[test]
fn one_with_a_blade_uses_no_place() {
    let (mut world, solid) = place(PLAYER);
    world.player_health = 1e6;
    let pair = [kneeler(&mut world, vec3(200., 0., 24.)), kneeler(&mut world, vec3(260., -80., 24.))];
    point(&mut world, OPEN, "0");
    point(&mut world, BEHIND, "0");
    for id in pair {
        let its = &mut world.ents[id].figure.as_mut().unwrap().state;
        its.fight.as_mut().unwrap().arm = Some(super::super::fighters::tests::arm(super::super::fighters::Attack::Blow { damage: 3. }, 64.));
    }
    for _ in 0..200 {
        go(&mut world, &solid, 0.05);
        assert!(pair.iter().all(|&id| cover(&world, id).point.is_none() && !state(&world, id).crouched));
    }
    assert!(pair.iter().any(|&id| world.ents[id].origin.distance(PLAYER) < 100.));
}
