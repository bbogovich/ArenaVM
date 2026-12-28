//! Swimming, slime and bank exits on Alice's own maps.
use crate::{assets::Assets, bsp::Bsp, collision::World, movement::{Controls, FixedClock, Player}, water::{Immersion, Liquid}};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;

pub fn check(assets: &mut Assets) -> Result<()> {
    let mut volumes = 0;
    let mut wet_maps = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let world = World::from_bsp(&map)?;
        volumes += world.liquid_count();
        wet_maps += usize::from(world.liquid_count() > 0);
        if name == "pandemonium" {
            let mut checked = 0;
            for s in map
                .surfaces
                .iter()
                .filter(|s| map.shaders[s.shader].name == "textures/liquid/green_slime2_1")
            {
                let (vertices, indices) = map.triangulate(s);
                let mut probe = None;
                'triangles: for triangle in indices.chunks_exact(3) {
                    let center = triangle
                        .iter()
                        .map(|&i| vertices[i as usize].position)
                        .sum::<Vec3>()
                        / 3.;
                    for depth in [8., 24., 48., 64.] {
                        let feet = center - Vec3::Z * depth;
                        if world.body_clear(feet)
                            && Immersion::sample(&world, feet).kind == Liquid::Slime
                        {
                            probe = Some(Player::new(feet));
                            break 'triangles;
                        }
                    }
                }
                let mut player =
                    probe.context("No accessible liquid below visible Pandemonium slime")?;
                let mut clock = FixedClock::default();
                for _ in 0..60 {
                    clock.advance(1. / 60., &world, &mut player, Controls::default());
                }
                ensure!(
                    player.liquid_damage > 0.,
                    "Pandemonium slime no longer causes damage"
                );
                checked += 1;
            }
            ensure!(checked == 3, "Missing Pandemonium slime surfaces");
            println!("PASS all 3 Pandemonium slime surfaces cover harmful liquid");
        }
    }
    println!("Liquid geometry: {volumes} convex volumes across {wet_maps} maps");
    let map = Bsp::parse(&assets.read("maps/garden1.bsp")?)?;
    let mut world = World::from_bsp(&map)?;
    // Isolate swimming/ledge behavior here. --traversal-check exercises the actual
    // active garden current which now carries the normal entrance out of this pool.
    for p in &mut world.traversal.pushes {
        p.enabled = false;
    }
    let mut reference = None::<Vec3>;
    for fps in [30, 60, 144] {
        let mut player = Player::spawn(&world, map.spawn().0).context("Blocked garden spawn")?;
        player.breath.shell = true;
        ensure!(
            player.immersion.level == 3,
            "Garden start must be submerged"
        );
        let origin = player.feet;
        let mut clock = FixedClock::default();
        for (phase, seconds, input) in [
            ("float", 3, Controls::default()),
            (
                "dive",
                1,
                Controls {
                    rise: -1.,
                    ..Default::default()
                },
            ),
            (
                "surface",
                5,
                Controls {
                    rise: 1.,
                    ..Default::default()
                },
            ),
            (
                "swim",
                1,
                Controls {
                    wish: Vec2::X,
                    swim: Vec3::X,
                    ..Default::default()
                },
            ),
            ("stop", 1, Controls::default()),
        ] {
            for _ in 0..fps * seconds {
                clock.advance(1. / fps as f64, &world, &mut player, input);
                ensure!(
                    player.feet.is_finite() && world.body_clear(player.feet),
                    "Invalid body during {phase} at {fps} Hz: {:?}",
                    player.feet
                );
            }
            if phase == "float" {
                ensure!(player.feet.distance(origin) < 0.01, "Idle swimmer sank");
            }
            if phase == "dive" {
                ensure!(player.feet.z < origin.z - 100., "Dive did not descend");
            }
            if phase == "surface" {
                ensure!(
                    player.immersion.level < 3 && player.swimming,
                    "Could not surface: {:?}",
                    player.feet
                );
            }
            println!(
                "{fps} Hz {phase}: {:?}, depth {}",
                player.feet, player.immersion.level
            );
        }
        ensure!(
            player.landings == 0 && player.liquid_damage == 0.,
            "Ordinary deep water caused damage/landing"
        );
        if let Some(expected) = reference {
            ensure!(
                player.feet.distance(expected) < 0.01,
                "Swim depends on rendering rate"
            );
        }
        reference = Some(player.feet);
    }
    println!("PASS isolated garden liquid controller: float, dive, surface, swim and stop at 30/60/144 Hz (currents checked separately)");
    for angle in 0..8 {
        let a = angle as f32 * std::f32::consts::FRAC_PI_4;
        let direction = vec2(a.cos(), a.sin());
        let mut player = Player::spawn(&world, map.spawn().0).unwrap();
        for _ in 0..360 {
            player.tick(
                &world,
                Controls {
                    rise: 1.,
                    ..Default::default()
                },
            );
        }
        for _ in 0..1200 {
            player.tick(
                &world,
                Controls {
                    wish: direction,
                    swim: direction.extend(0.),
                    rise: 1.,
                    ..Default::default()
                },
            );
            ensure!(
                world.body_clear(player.feet),
                "Bank probe {angle} entered solid: {:?}",
                player.feet
            );
            if player.grounded && player.immersion.level == 0 {
                break;
            }
        }
        println!(
            "Garden bank direction {angle}: {:?}, grounded={}, depth={}, climbs={}",
            player.feet, player.grounded, player.immersion.level, player.climbs
        );
        if angle == 4 || angle == 5 {
            ensure!(
                player.grounded && player.immersion.level == 0,
                "Garden bank exit {angle} failed"
            );
            ensure!(player.climbs > 0, "Unexpected bank exit mode");
        }
    }
    println!("PASS garden bank routes: checked climbs out to the west and southwest; eight approaches stay outside solids");
    Ok(())
}
