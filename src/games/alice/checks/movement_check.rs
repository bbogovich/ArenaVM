//! Walking and jumping from a map's start, on the player's own data.
use crate::{bsp::Bsp, collision::World, movement::{Controls, Player}};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;

/// A deterministic real-data route, intended for skool1. It checks invariants rather
/// than asserting parity with the original game. Other start scripts may need gameplay.
pub fn check_map(map: &Bsp) -> Result<()> {
    let world = World::from_bsp(map)?;
    let (eye, yaw) = map.spawn();
    let mut player = Player::spawn(&world, eye).context("No clear player body at map spawn")?;
    let forward = Vec2::new(yaw.cos(), yaw.sin());
    let right = Vec2::new(yaw.sin(), -yaw.cos());
    let origin = player.feet;
    let mut maximum_z = f32::NEG_INFINITY;
    let phases = [
        ("settle", 120, Vec2::ZERO, false),
        ("walk", 360, forward, false),
        ("wall", 180, right, false),
        ("jump", 120, Vec2::ZERO, true),
        ("rest", 120, Vec2::ZERO, false),
    ];
    for (name, count, wish, jump) in phases {
        let before = player.feet;
        for tick in 0..count {
            player.tick(
                &world,
                Controls {
                    wish,
                    jump: jump && tick == 0,
                    run: false,
                    ..Default::default()
                },
            );
            ensure!(
                player.feet.is_finite() && player.velocity.is_finite(),
                "Non-finite state in {name}"
            );
            ensure!(
                world.body_clear(player.feet),
                "Body penetrated collision during {name} tick {tick}: {:?}",
                player.feet
            );
            ensure!(
                player.feet.z > world.min.z - 128.,
                "Fell out of world during {name}"
            );
            if jump {
                maximum_z = maximum_z.max(player.feet.z);
            }
        }
        println!(
            "{name}: feet={:?}, moved={:.2}, grounded={}, jumps={}, landings={}",
            player.feet,
            player.feet.distance(before),
            player.grounded,
            player.jumps,
            player.landings
        );
    }
    ensure!(
        (player.feet - origin).truncate().length() > 50.,
        "Player could not make meaningful progress"
    );
    ensure!(
        player.grounded && player.jumps == 1 && player.landings >= 2,
        "Jump/landing route incomplete"
    );
    println!("PASS: 900 fixed ticks, no solid overlap, jump apex {maximum_z:.2}, {} brush hulls + {} patch facets.",world.brush_count,world.patch_count);
    Ok(())
}
