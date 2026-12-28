//! The school window and the pupil seen through it.
use crate::render::*;
use crate::assets::Assets;
use macroquad::camera::Camera;
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;

pub async fn check(assets: &mut Assets) -> Result<()> {
    let mut scene = Scene::load(assets, "fortress1")?;
    ensure!(
        scene
            .camera_portals
            .iter()
            .any(|p| p.model == 10 && p.figure.is_some()),
        "School camera portal missing"
    );
    let mut fortress = crate::games::alice::fortress::Fortress::load(assets, &scene.map, true)?;
    fortress.state.shutters = true;
    for (label, dx, time) in [("center", 0., 0.), ("left", -140., 3.), ("right", 140., 6.)] {
        let mut state = serde_json::to_value(fortress.snapshot())?;
        state["age"] = time.into();
        fortress.restore(&serde_json::from_value(state)?, &scene.map)?;
        let transforms: Vec<_> = fortress.transforms().collect();
        let (_, origin, rotation) = transforms
            .iter()
            .find(|t| t.0 == 10)
            .context("Window hidden")?;
        let center = *origin + *rotation * vec3(0., 6., 0.);
        let camera = Camera3D {
            position: center + *rotation * vec3(dx, 420., 24.),
            target: center,
            up: Vec3::Z,
            fovy: 60_f32.to_radians(),
            z_near: 2.,
            z_far: 30000.,
            ..Default::default()
        };
        let portal = scene.camera_portals.iter().find(|p| p.model == 10).unwrap();
        let bounds = portal
            .local
            .iter()
            .map(|p| {
                let v = camera.matrix() * (*origin + *rotation * *p).extend(1.);
                vec2(
                    (v.x / v.w * 0.5 + 0.5) * screen_width(),
                    (v.y / v.w * 0.5 + 0.5) * screen_height(),
                )
            })
            .fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(lo, hi), p| (lo.min(p), hi.max(p)),
            );
        let mut samples = Vec::new();
        for mode in 0..5 {
            if mode == 4 {
                let state = serde_json::to_vec(&fortress.snapshot())?;
                scene = Scene::load(assets, "fortress1")?;
                fortress.restore(&serde_json::from_slice(&state)?, &scene.map)?;
            }
            let pupils: Vec<_> = if mode == 1 {
                scene
                    .camera_portals
                    .iter_mut()
                    .map(|p| p.figure.take())
                    .collect()
            } else {
                Vec::new()
            };
            set_camera(&camera);
            clear_background(BLACK);
            if mode > 0 {
                scene.prepare_camera_portals(&camera, time, false, &transforms);
            } else {
                for p in &mut scene.camera_portals {
                    p.ready = false;
                }
            }
            crate::render_fx::begin_view(&camera, time, &scene.atmosphere, false);
            scene.draw(camera.position, time, false, false, &transforms);
            scene.draw(camera.position, time, false, true, &transforms);
            crate::render_fx::finish();
            set_default_camera();
            if mode == 2 {
                crate::render::save_capture(std::path::Path::new(&format!(
                    "private/fortress-window-{label}.png"
                )))?;
            }
            samples.push(get_screen_data());
            if mode == 1 {
                for (portal, pupil) in scene.camera_portals.iter_mut().zip(pupils) {
                    portal.figure = pupil;
                }
            }
            next_frame().await;
        }
        let pixels = crate::games::alice::character::visible_pixels(&samples[0], &samples[2]);
        ensure!(
            pixels > 1000,
            "School portal view missing at {label}: {pixels} pixels"
        );
        ensure!(
            samples[2].bytes == samples[3].bytes && samples[2].bytes == samples[4].bytes,
            "Paused or rebuilt portal changed (pause={}, rebuild={})",
            crate::games::alice::character::visible_pixels(&samples[2], &samples[3]),
            crate::games::alice::character::visible_pixels(&samples[2], &samples[4])
        );
        let pupil_pixels = crate::games::alice::character::visible_pixels(&samples[1], &samples[2]);
        if label == "center" {
            ensure!(pupil_pixels > 50, "Portal pupil is missing: {pupil_pixels}");
        }
        for (i, (a, b)) in samples[0]
            .bytes
            .chunks_exact(4)
            .zip(samples[2].bytes.chunks_exact(4))
            .enumerate()
        {
            let point = vec2(
                (i % samples[0].width as usize) as f32,
                (i / samples[0].width as usize) as f32,
            );
            if point.cmplt(bounds.0 - Vec2::splat(2.)).any()
                || point.cmpgt(bounds.1 + Vec2::splat(2.)).any()
            {
                ensure!(a == b, "Portal leaked outside its aperture at {point:?}");
            }
        }
        println!("PASS school window {label}: {pixels} interior pixels, {pupil_pixels} pupil pixels, no exterior changes, identical pause/rebuild");
    }
    // The same doorway stays closed on the first visit and before the return
    // reveal. The portal must remain behind its shutters and ordinary scenery.
    for returning in [false, true] {
        let fortress = crate::games::alice::fortress::Fortress::load(assets, &scene.map, returning)?;
        let transforms: Vec<_> = fortress.transforms().collect();
        let camera = Camera3D {
            position: vec3(-3840., 4100., 570.),
            target: vec3(-3840., 3500., 530.),
            up: Vec3::Z,
            fovy: 60_f32.to_radians(),
            z_near: 2.,
            z_far: 30000.,
            ..Default::default()
        };
        let mut samples = Vec::new();
        for enabled in [false, true] {
            set_camera(&camera);
            clear_background(BLACK);
            // Keep the separate lower-route portal identical in both images.
            scene.prepare_camera_portals(&camera, 0., false, &transforms);
            for p in &mut scene.camera_portals {
                if p.model == 10 {
                    ensure!(returning || !p.ready, "School portal active on first visit");
                    if !enabled {
                        p.ready = false;
                    }
                }
            }
            crate::render_fx::begin_view(&camera, 0., &scene.atmosphere, false);
            scene.draw(camera.position, 0., false, false, &transforms);
            scene.draw(camera.position, 0., false, true, &transforms);
            crate::render_fx::finish();
            set_default_camera();
            if enabled {
                crate::render::save_capture(std::path::Path::new(&format!(
                    "private/fortress-window-closed-{returning}.png"
                )))?;
            }
            samples.push(get_screen_data());
            next_frame().await;
        }
        ensure!(
            samples[0].bytes == samples[1].bytes,
            "Closed shutters reveal the portal (return={returning}, pixels={}, prepared={:?})",
            crate::games::alice::character::visible_pixels(&samples[0], &samples[1]),
            scene
                .camera_portals
                .iter()
                .filter(|p| p.ready)
                .map(|p| p.model)
                .collect::<Vec<_>>()
        );
        println!(
            "PASS closed school window (return={returning}): portal hidden by visit state/shutters"
        );
    }
    Ok(())
}
