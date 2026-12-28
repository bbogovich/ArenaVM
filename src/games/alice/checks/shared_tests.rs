//! Tests of the shared movement and water that need what only Alice has.
use crate::{collision::World, movement::{Controls, FixedClock, Player}};
use crate::games::alice::inventory::Stats;
use macroquad::prelude::*;

fn floor() -> World {
    World::fixture(&[(vec3(-1000., -1000., -100.), vec3(1000., 1000., 0.))])
}
fn pool() -> World {
    let mut w = World::fixture(&[(vec3(-500., -500., -250.), vec3(500., 500., -200.))]);
    w.add_liquid(vec3(-500., -500., -200.), vec3(500., 500., 100.), 32, None);
    w
}
#[test]
fn walking_and_running_jumps_use_normal_height_without_self_damage() {
    let world = World::fixture(&[(vec3(-1000., -1000., -100.), vec3(1000., 1000., 0.))]);
    for (run, height) in [(false, 100.), (true, 100.)] {
        let mut p = Player::new(Vec3::Z * 0.04);
        p.tick(&world, Controls::default());
        let floor = p.feet.z;
        let mut apex = floor;
        let mut stats = Stats::default();
        for tick in 0..240 {
            let landings = p.landings;
            p.tick(
                &world,
                Controls {
                    jump: tick == 0,
                    run,
                    ..Default::default()
                },
            );
            apex = apex.max(p.feet.z);
            if p.landings > landings {
                stats.fall(p.landing_speed);
            }
        }
        assert!((apex - floor - height).abs() < 2.);
        assert_eq!(stats.sanity(), 100.);
        assert!(p.grounded && p.jumps == 1);
    }
}
#[test]
fn landing_preserves_impact_for_damage_once_then_stops() {
    let world = floor();
    for (height, damaging) in [(45., false), (500., true)] {
        let mut p = Player::new(vec3(0., 0., height));
        let mut stats = Stats::default();
        for _ in 0..360 {
            let before = p.landings;
            p.tick(&world, Controls::default());
            if p.landings > before {
                stats.fall(p.landing_speed);
            }
        }
        assert!(p.grounded);
        assert_eq!(p.landings, 1);
        assert_eq!(p.velocity.z, 0.);
        assert_eq!(stats.sanity() < 100., damaging);
        if damaging {
            assert!((880.0..910.0).contains(&p.landing_speed));
            assert!((45.0..55.0).contains(&stats.sanity()));
        }
    }
}
#[test]
fn underwater_restart_preserves_air_damage_cadence_and_eventual_death() {
    let w = pool();
    let mut p = Player::new(Vec3::ZERO);
    for _ in 0..599 {
        p.tick(&w, Controls::default());
    }
    let mut restored: Player =
        serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    let mut stats = Stats::default();
    for _ in 0..510 {
        p.tick(&w, Controls::default());
        restored.tick(&w, Controls::default());
        assert_eq!(p.breath.hits, restored.breath.hits);
        stats.damage(std::mem::take(&mut restored.liquid_damage));
    }
    assert!(!stats.alive() && p.breath.hits == 9);
    let json = serde_json::to_value(&p).unwrap();
    let mut clock = FixedClock::default();
    clock.pause();
    clock.advance(0., &w, &mut p, Controls::default());
    assert_eq!(serde_json::to_value(p).unwrap(), json);
}
