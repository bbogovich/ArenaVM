//! TC-2 (R-EF-008.C2): those after the same one come at them from different sides.
use super::super::fighters::tests::{arm, fight, go, place as stage, put, someone, state};
use super::super::fighters::{Attack, Fight, Stance};
use super::*;

fn striker(world: &mut World, at: Vec3) -> usize {
    let fight = Fight { across: 180., stance: Stance::Chases, charges: true, arm: Some(arm(Attack::Blow { damage: 1. }, 64.)), ..fight() };
    put(world, at, someone("red", "blue", fight))
}

#[test]
fn strikers_come_from_different_sides() {
    let player = vec3(200., 200., 0.);
    let (mut world, solid) = stage(player);
    world.player_health = 1e6;
    let three = [vec3(200., -200., 24.), vec3(210., -260., 24.), vec3(190., -320., 24.)].map(|at| striker(&mut world, at));
    go(&mut world, &solid, 6.);
    let bearing = |id: usize| {
        let to = (world.ents[id].origin - player).truncate();
        assert!(to.length() < 64., "#{id} is {} off", to.length());
        to.y.atan2(to.x).to_degrees()
    };
    let sides = three.map(bearing);
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        assert!(((sides[a] - sides[b] + 180.).rem_euclid(360.) - 180.).abs() > 25., "{sides:?}");
    }
}

/// One alone goes straight to them.
#[test]
fn one_alone_goes_straight() {
    let (mut world, solid) = stage(vec3(32., 200., 0.));
    let at = vec3(32., 200., 24.);
    let (first, second) = (striker(&mut world, vec3(32., 140., 24.)), striker(&mut world, vec3(40., 60., 24.)));
    go(&mut world, &solid, 0.2);
    let spot = |world: &World, id: usize| place(world, Some(&solid), id, state(world, id), world.player, at, 51.);
    assert_eq!(spot(&world, first), None);
    let beside = spot(&world, second).expect("a side of its own");
    assert!((beside.distance(at) - 46.).abs() < 1.);
    world.ents[first].removed = true;
    assert_eq!(spot(&world, second), None);
}
