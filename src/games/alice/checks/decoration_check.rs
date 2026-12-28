//! Staged before and after pictures of restored decorations, through the scene normal play uses.
use crate::render::*;
use crate::assets::Assets;
use anyhow::{Context, Result};
use macroquad::prelude::*;

pub async fn check_decorations(assets: &mut Assets) -> Result<()> {
    for (name, entity) in [
        ("skool1", 93),
        ("skool2", 98),
        ("garden1", 159),
        ("hatter1", 661),
        ("fortress1", 142),
    ] {
        let mut scene = Scene::load(assets, name)?;
        let catalog = crate::decorations::Catalog::load(assets, &scene.map, name)?;
        let prop = catalog
            .placements
            .iter()
            .find(|p| p.entity == entity)
            .context("Missing staged decoration")?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, name, None)?;
        interactions.sync(&mut scene.world);
        let poses = interactions.transforms();
        let parent = prop
            .parent
            .map(|id| {
                poses
                    .iter()
                    .find(|p| p.0 == id)
                    .context("Missing decoration mover transform")
            })
            .transpose()?;
        let world_point = |p| {
            let p = prop.point(p);
            parent.map_or(p, |(_, o, r)| *o + *r * p)
        };
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in prop.model.surfaces.iter().flat_map(|s| &s.frames[0]) {
            let p = world_point(*p);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let target = (lo + hi) * 0.5;
        let distance = ((hi - lo).length() * 1.2).clamp(100., 800.);
        let eye = (0..16)
            .find_map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 16.;
                let eye = target + vec3(a.cos(), a.sin(), 0.22) * distance;
                // Several missing furnishings already have authored clip brushes.
                // Inspect from outside them; their centre need not be walkable.
                let hit = scene.world.sweep(eye, target, Vec3::splat(2.));
                (!hit.start_solid && hit.fraction > 0.65).then_some(eye)
            })
            .with_context(|| format!("No clear decoration camera {name}/{entity}"))?;
        println!("Decoration camera {name}/{entity}: {eye:?} -> {target:?}");
        let mut props = scene.batches.split_off(scene.decoration_start);
        let mut sky_props = std::mem::take(&mut scene.sky_props);
        let mut before = Vec::new();
        for restored in [false, true] {
            if restored {
                scene.batches.append(&mut props);
                scene.sky_props.append(&mut sky_props);
            }
            clear_background(scene.atmosphere.background());
            set_camera(&Camera3D {
                position: eye,
                target,
                up: Vec3::Z,
                fovy: 65_f32.to_radians(),
                z_near: 2.,
                z_far: 30000.,
                ..Default::default()
            });
            scene.draw(eye, 1., false, false, &poses);
            depth_read_only(|| scene.draw(eye, 1., false, true, &poses));
            let pixels = get_screen_data().bytes;
            if restored {
                let changed = pixels
                    .chunks_exact(4)
                    .zip(before.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                anyhow::ensure!(
                    changed > 1000,
                    "Decoration is not visible: {name}/{entity}, {changed} pixels"
                );
                println!(
                    "PASS visible restored decoration {name}/{entity}: {changed} changed pixels"
                );
            } else {
                before = pixels;
            }
            let suffix = if restored { "restored" } else { "without" };
            crate::render::save_capture(std::path::Path::new(&format!(
                "private/decorations-{name}-{suffix}.png"
            )))?;
            gl_use_default_material();
            set_default_camera();
            next_frame().await;
        }
    }
    println!(
        "PASS staged decorations through normal scene placement, layers and parent transforms"
    );
    Ok(())
}
