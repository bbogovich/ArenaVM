//! The push volumes, ropes and water of Alice's campaign, through the shared movement.
use crate::{bsp::Bsp, collision::World, entity::Id, movement::Player};
use anyhow::{Context, Result};
use macroquad::prelude::*;

#[path = "water_rope_check.rs"]
mod water_rope_check;

pub fn check(assets: &mut crate::assets::Assets) -> Result<()> {
    use anyhow::ensure;
    let mut pushes = 0;
    let mut ropes = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let world = World::from_bsp(&map).with_context(|| name.clone())?;
        pushes += world.traversal.pushes.len();
        ropes += world.traversal.ropes.len();
        for p in &world.traversal.pushes {
            ensure!(p.direction.is_finite(), "Invalid push direction");
            if world.liquid_at(p.origin) != 0 {
                println!(
                    "WATER FORCE {name} {} {:?} {:?} launch={}",
                    p.id.0, p.origin, p.direction, p.launch
                );
            }
        }
        if !world.traversal.ropes.is_empty() {
            println!("ROPES {name} {}", world.traversal.ropes.len());
        }
    }
    println!("PASS parsed campaign movement: {pushes} player push volumes, {ropes} ropes");
    water_rope_check::check(assets)?;
    for (name, id) in [("potears1", 7), ("gvillage", 9), ("garden1", 54)] {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let mut world = World::from_bsp(&map)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&map)?;
        interactions.set_entry(assets, &map, name, None)?;
        interactions.sync(&mut world);
        let force = world
            .traversal
            .pushes
            .iter()
            .find(|p| p.id == Id(id))
            .context("Missing authored force")?;
        let start = Player::spawn(&world, force.origin + Vec3::Z * 48.)
            .context("Force probe obstructed")?;
        let mut reference = None;
        for hz in [30, 60, 144] {
            let mut player = start.clone();
            let mut clock = crate::movement::FixedClock::default();
            for _ in 0..hz * 2 {
                clock.advance(
                    1. / hz as f64,
                    &world,
                    &mut player,
                    crate::movement::Controls::default(),
                );
                ensure!(
                    world.body_clear(player.feet),
                    "{name}: force penetrated solid geometry"
                );
            }
            println!(
                "LIVE {name} #{id} {hz}Hz {:?} -> {:?}",
                start.feet, player.feet
            );
            ensure!(
                player.feet.distance(start.feet) > 30.,
                "{name}: force did not move Alice"
            );
            if name == "potears1" {
                ensure!(
                    player.feet.x < start.feet.x - 30.,
                    "Current moved backwards"
                );
            } else {
                ensure!(player.feet.z > start.feet.z + 30., "Upward volume failed");
            }
            if let Some(expected) = reference {
                ensure!(
                    player.feet.distance(expected) < 0.01,
                    "Force varies with rendering rate"
                );
            }
            reference = Some(player.feet);
        }
        interactions.event_world.set_enabled(Id(id), false)?;
        let saved = serde_json::to_vec(&interactions.snapshot())?;
        let mut loaded = crate::games::alice::interaction::Interactions::load(&map)?;
        loaded.set_entry(assets, &map, name, None)?;
        loaded.restore(&serde_json::from_slice(&saved)?, &map)?;
        loaded.sync(&mut world);
        ensure!(
            !world
                .traversal
                .pushes
                .iter()
                .find(|p| p.id == Id(id))
                .unwrap()
                .enabled,
            "Disabled movement volume reactivated on load"
        );
        loaded.event_world.set_enabled(Id(id), true)?;
        loaded.sync(&mut world);
        ensure!(
            world
                .traversal
                .pushes
                .iter()
                .find(|p| p.id == Id(id))
                .unwrap()
                .enabled,
            "Restored movement volume cannot be enabled"
        );
        println!("PASS {name} #{id}: shared activation survives save and can resume");
    }
    // A real garden rope: find a clear point next to the hanging brush, grab,
    // climb/swing, and compare a mid-grip serialization with continued live input.
    for name in [
        "potears1", "garden1", "garden2", "funhouse", "hedge3", "rchess1",
    ] {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let world = World::from_bsp(&map)?;
        let mut mounted = None;
        'ropes: for rope in &world.traversal.ropes {
            for drop in [80., 160., 240.] {
                for offset in [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y] {
                    let feet = rope.anchor - Vec3::Z * (drop + 40.) + offset * 24.;
                    if drop > rope.length - 32. || !world.body_clear(feet) {
                        continue;
                    }
                    let mut player = Player::new(feet);
                    player.tick(
                        &world,
                        crate::movement::Controls {
                            use_pressed: true,
                            ..Default::default()
                        },
                    );
                    if player.rope.as_ref().is_some_and(|g| g.id == rope.id) {
                        mounted = Some(player);
                        break 'ropes;
                    }
                }
            }
        }
        let mut p = mounted.with_context(|| format!("No accessible {name} rope"))?;
        let before = p.feet;
        let mut loaded: Player = serde_json::from_value(serde_json::to_value(&p)?)?;
        for _ in 0..60 {
            let input = crate::movement::Controls {
                rise: 1.,
                wish: Vec2::X,
                ..Default::default()
            };
            p.tick(&world, input);
            loaded.tick(&world, input);
            p.validate_world(&world)?;
            ensure!(world.body_clear(p.feet), "Rope penetrated {name} geometry");
        }
        ensure!(
            serde_json::to_value(&p)? == serde_json::to_value(&loaded)?,
            "{name} saved rope diverged"
        );
        ensure!(p.feet.distance(before) > 5., "{name} rope cannot move");
        println!(
            "PASS {name}: original rope {:?}, climb/swing {:?} -> {:?}, restored grip matches",
            p.rope.as_ref().unwrap().id,
            before,
            p.feet
        );
    }
    Ok(())
}

/// Find a quiet, submerged staging point for breath/save checks, without changing
/// the authored world's collision or force activation.
pub fn water_probe(world: &World, origin: Vec3) -> Option<Vec3> {
    for z in [0., -64., -128., 64., -256.] {
        for y in [0., -64., 64., -128., 128., -256., 256., -512., 512.] {
            for x in [0., -64., 64., -128., 128., -256., 256., -512., 512.] {
                let p = origin + vec3(x, y, z);
                if !world.body_clear(p) || crate::water::Immersion::sample(world, p).level != 3 {
                    continue;
                }
                let mut test = Player::new(p);
                for _ in 0..24 {
                    test.tick(world, crate::movement::Controls::default());
                }
                if test.feet.distance(p) < 0.01 {
                    return Some(p);
                }
            }
        }
    }
    None
}
