//! Ledge catches on Alice's own maps, and the pictures of one.
use crate::{bsp::Bsp, collision::World, ledge::{Hang, HAND_HEIGHT}, movement::{Controls, Player, FIXED_DT}, render::Scene};
use crate::games::alice::{character::{Character, WeaponInput}, combat, interaction::Interactions};
use anyhow::{ensure, Result};
use macroquad::prelude::*;

/// Find a real ledge for a repeatable local-asset traversal probe. This is a
/// staged recovery test, not an assertion that the campaign requires this edge.
pub fn probe(map: &crate::bsp::Bsp, world: &World) -> Option<(Vec3, Vec2)> {
    for vertex in map.vertices.iter().filter(|v| v.normal.z > 0.9) {
        for forward in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let side = vec2(-forward.y, forward.x);
            for shift in [-32., 32., 0.] {
                let feet = vertex.position - forward.extend(0.) * 16.2 + side.extend(0.) * shift
                    - Vec3::Z * (HAND_HEIGHT - 2.);
                if !world.body_clear(feet) {
                    continue;
                }
                if let Some(h) = Hang::catch(
                    world,
                    feet + Vec3::Z,
                    feet,
                    -Vec3::Z * 80.,
                    forward,
                    Controls::default(),
                ) {
                    if h.destination(world).is_some() {
                        let mut p = Player::new(feet);
                        p.velocity = -Vec3::Z * 80.;
                        p.tick(
                            world,
                            Controls {
                                wish: forward,
                                ..Default::default()
                            },
                        );
                        if p.ledge
                            .as_ref()
                            .is_some_and(|h| h.destination(world).is_some())
                        {
                            return Some((feet, forward));
                        }
                    }
                }
            }
        }
    }
    None
}
pub fn check(assets: &mut crate::assets::Assets) -> Result<()> {
    // Sloped rock shelves on the Pool riverbank: catches worked, pull-up failed.
    let map = Bsp::parse(&assets.read("maps/potears1.bsp")?)?;
    let world = World::from_bsp(&map)?;
    for feet in [
        vec3(-2640.2, 2624., 326.687),
        vec3(-2248.2, 3040., 1544.0905),
        vec3(-2248.2, 3104., 1559.1122),
        vec3(-2176.2, 3648., 1612.5306),
        vec3(-2160.2, 2368., 1863.3569),
        vec3(-2160.2, 2624., 1908.9702),
    ] {
        let mut p = Player::new(feet);
        p.velocity = -Vec3::Z * 80.;
        p.tick(
            &world,
            Controls {
                wish: Vec2::X,
                ..Default::default()
            },
        );
        ensure!(p.ledge.is_some(), "Pool shelf catch failed at {feet:?}");
        p.tick(
            &world,
            Controls {
                jump: true,
                ..Default::default()
            },
        );
        ensure!(
            p.ledge.as_ref().is_some_and(|h| h.pulling),
            "Pool shelf rejected pull-up at {feet:?}"
        );
        for tick in 0..360 {
            p.tick(&world, Controls::default());
            ensure!(
                world.body_clear(p.feet),
                "Pool shelf entered collision at {feet:?}"
            );
            if tick == 120 {
                p = serde_json::from_value(serde_json::to_value(&p)?)?;
                p.validate_world(&world)?;
            }
        }
        ensure!(
            p.ledge.is_none() && p.grounded && p.feet.z > feet.z + 50.,
            "Pool shelf failed to land at {feet:?}"
        );
        println!("PASS Pool slope {feet:?} -> {:?}: catch, Space pull, saved continuation and clear landing", p.feet);
    }
    for name in ["fortress1", "garden1", "wforest"] {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let mut world = World::from_bsp(&map)?;
        let mut i = Interactions::load(&map)?;
        i.set_entry(
            assets,
            &map,
            name,
            if name == "fortress1" {
                Some("fortress1_start2")
            } else {
                None
            },
        )?;
        i.sync(&mut world);
        let (feet, forward) =
            probe(&map, &world).ok_or_else(|| anyhow::anyhow!("No ledge fixture in {name}"))?;
        let mut p = Player::new(feet);
        p.velocity = -Vec3::Z * 80.;
        p.tick(
            &world,
            Controls {
                wish: forward,
                ..Default::default()
            },
        );
        ensure!(
            p.ledge.is_some(),
            "{name}: automatic airborne catch failed at {feet:?}"
        );
        p.tick(&world, Controls::default());
        p.tick(
            &world,
            Controls {
                wish: forward,
                ..Default::default()
            },
        );
        let mut loaded: Player = serde_json::from_value(serde_json::to_value(&p)?)?;
        for _ in 0..360 {
            p.tick(&world, Controls::default());
            loaded.tick(&world, Controls::default());
            ensure!(
                p.feet == loaded.feet && world.body_clear(p.feet),
                "Saved ledge diverged or entered a solid"
            );
        }
        ensure!(
            p.ledge.is_none() && p.grounded && p.feet.z > feet.z + 55.,
            "{name}: pull-up failed"
        );
        println!(
            "PASS ledge {name}: {feet:?}, facing {forward:?}, catch/pull-up/save -> {:?}",
            p.feet
        );
    }
    Ok(())
}

pub async fn render_check(assets: &mut crate::assets::Assets) -> Result<()> {
    for name in ["fortress1", "potears1"] {
        let mut scene = Scene::load(assets, name)?;
        let mut i = Interactions::load(&scene.map)?;
        i.set_entry(
            assets,
            &scene.map,
            name,
            if name == "fortress1" {
                Some("fortress1_start2")
            } else {
                None
            },
        )?;
        i.sync(&mut scene.world);
        let (feet, forward) = if name == "potears1" {
            (vec3(-2248.2, 3040., 1544.0905), Vec2::X)
        } else {
            probe(&scene.map, &scene.world).ok_or_else(|| anyhow::anyhow!("No render ledge"))?
        };
        let mut p = Player::new(feet);
        p.velocity = -Vec3::Z * 80.;
        let mut alice = Character::load(assets)?;
        let mut pull_sounds = 0;
        alice.reset(&p, forward.y.atan2(forward.x));
        for frame in 0..440 {
            let input = if frame == 0 || frame == 80 {
                Controls {
                    wish: forward,
                    ..Default::default()
                }
            } else {
                Controls::default()
            };
            p.tick(&scene.world, input);
            alice.update(
                FIXED_DT,
                &p,
                false,
                WeaponInput {
                    selected: 0,
                    dice: 0,
                    click: Some(false),
                    aim: forward.extend(0.),
                    first_person: false,
                },
                &combat::Context {
                    world: &scene.world,
                    targets: &[],
                },
            );
            pull_sounds += alice
                .take_audio()
                .iter()
                .filter(|c| c.path.ends_with("ledge_climb.wav"))
                .count();
            if frame < 360 {
                ensure!(alice.visual_counts().0 == 0, "Hanging fired a weapon");
            }
            let target = p.feet + Vec3::Z * 38.;
            let eye = target - forward.extend(0.) * 135.
                + vec3(-forward.y, forward.x, 0.) * 90.
                + Vec3::Z * 35.;
            clear_background(BLACK);
            set_camera(&Camera3D {
                position: eye,
                target,
                up: Vec3::Z,
                z_near: 2.,
                z_far: 30000.,
                fovy: 75_f32.to_radians(),
                ..Default::default()
            });
            let poses = i.transforms();
            scene.draw(eye, frame as f32 * FIXED_DT, false, false, &poses);
            alice.atmosphere(&scene.atmosphere, eye);
            alice.draw(p.feet, false);
            crate::render::depth_read_only(|| {
                scene.draw(eye, frame as f32 * FIXED_DT, false, true, &poses)
            });
            set_default_camera();
            if [30, 160, 280, 400].contains(&frame) {
                crate::render::save_capture(std::path::Path::new(&format!(
                    "private/ledge-{name}-{frame}.png"
                )))?;
            }
            next_frame().await;
        }
        ensure!(p.ledge.is_none() && p.grounded, "Native pull-up failed");
        ensure!(
            pull_sounds == 1,
            "Pull-up sound should occur once, got {pull_sounds}"
        );
        println!("PASS native ledge catch, held weapon, pull-up and return to ground");
    }
    Ok(())
}
