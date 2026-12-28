//! Fortress views with and without visibility culling.
use crate::render::*;
use crate::assets::Assets;
use anyhow::Result;
use macroquad::prelude::*;

pub async fn fortress_check(assets: &mut Assets) -> Result<()> {
    super::portal_check::check(assets).await?;
    let mut scene = Scene::load(assets, "fortress1")?;
    check_layers(&scene).await?;
    let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
    interactions.set_entry(assets, &scene.map, "fortress1", None)?;
    let mut views = vec![
        (
            "sky-room",
            vec3(5240., -3872., -1296.),
            vec3(5240., -3300., -1336.),
        ),
        (
            "sky-outside",
            vec3(-3264., 2136., 48.),
            vec3(-2800., 2000., 400.),
        ),
        (
            "sky-school",
            vec3(-3060., 2700., 450.),
            vec3(-4060., 3088., 850.),
        ),
        (
            "sky-return",
            vec3(-3840., 3788., 510.),
            vec3(-3872., 3598., 570.),
        ),
        ("room", vec3(80., -2660., -144.), vec3(-250., -2050., 30.)),
        (
            "room-sky",
            vec3(80., -2660., -144.),
            vec3(80., -2100., 750.),
        ),
    ];
    let (eye, yaw) = crate::games::alice::interaction::spawn(&scene.map, None);
    views.push(("entry", eye, eye + vec3(yaw.cos(), yaw.sin(), 0.)));
    let f = interactions.fortress.as_mut().unwrap();
    f.state.cinema.beat = Some(crate::games::alice::fortress::cinema::Beat::Arrival);
    for (label, time) in [
        ("arrival", 4.),
        ("arrival-cave", 23.),
        ("arrival-exterior", 38.),
        ("arrival-landing", 83.2),
    ] {
        f.state.cinema.time = time;
        let c = f.cinema.camera(&f.state.cinema).unwrap();
        views.push((label, c.eye, c.target));
    }
    for (name, eye, target) in views {
        let mut reference = Vec::new();
        for optimized in [false, true] {
            scene.optimize = optimized;
            for frame in 0..3 {
                clear_background(BLACK);
                let camera = Camera3D {
                    position: eye,
                    target,
                    up: Vec3::Z,
                    fovy: 75_f32.to_radians(),
                    z_near: 2.,
                    z_far: 30000.,
                    ..Default::default()
                };
                set_camera(&camera);
                crate::lighting::select(vec![], eye, &scene.world);
                crate::render_fx::begin_view(&camera, 1., &scene.atmosphere, false);
                let poses = interactions.transforms();
                scene.draw(eye, 1., false, false, &poses);
                depth_read_only(|| scene.draw(eye, 1., false, true, &poses));
                crate::render_fx::finish();
                set_default_camera();
                if frame == 2 {
                    crate::render::save_capture(std::path::Path::new(&format!(
                        "private/fortress-{name}-{optimized}.png"
                    )))?;
                    let pixels = get_screen_data().bytes;
                    if matches!(name, "arrival" | "entry") {
                        let image = get_screen_data();
                        let p = image.get_pixel(20, image.height as u32 / 2);
                        anyhow::ensure!(
                            p.b > 0.03 && p.g > 0.03 && p.b > p.r,
                            "Missing Fortress sky in {name}: {p:?}"
                        );
                    }
                    if !optimized {
                        reference = pixels;
                    } else {
                        let changed = reference
                            .iter()
                            .zip(&pixels)
                            .filter(|(a, b)| a != b)
                            .count();
                        println!("Fortress {name} optimized difference: {changed} channels");
                        anyhow::ensure!(
                            reference
                                .iter()
                                .zip(&pixels)
                                .all(|(&a, &b)| a.abs_diff(b) <= 1),
                            "Fortress visibility regression in {name}"
                        );
                    }
                }
                next_frame().await;
            }
        }
    }
    Ok(())
}
