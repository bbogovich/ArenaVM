//! The authored skies, and every map loaded and drawn once.
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::collision::World;
use crate::particles::Steam;
use crate::sky::*;
use anyhow::Result;
use macroquad::prelude::*;

pub fn check(assets: &mut Assets) -> Result<()> {
    crate::particles::check(assets)?;
    let specs = crate::texture::read_materials(assets)?;
    let mut portals = 0;
    let mut skies = 0;
    let mut reflective = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let sky = map
            .shaders
            .iter()
            .filter(|s| s.flags & 4 != 0 || specs.get(&s.name).is_some_and(|s| s.sky))
            .count();
        skies += usize::from(sky > 0);
        let origin = origin(assets, &name, &map)?;
        portals += usize::from(origin.is_some());
        reflective += map
            .shaders
            .iter()
            .filter(|s| {
                specs
                    .get(&s.name)
                    .is_some_and(|s| s.stages.iter().any(|s| s.environment))
            })
            .count();
        if sky > 0 {
            println!("Sky {name}: {sky} materials; portal {origin:?}");
        }
    }
    anyhow::ensure!(
        portals >= 10 && skies >= 10 && reflective > 0,
        "Missing authored rendering data"
    );
    println!("PASS {skies} sky maps, {portals} unambiguous portal viewpoints, {reflective} reflective map materials");
    Ok(())
}

/// Explicitly staged camera comparisons, separate from playable traversal proof.
pub async fn render_check(assets: &mut Assets) -> Result<()> {
    super::ambient_check::ambient_render(assets).await?;
    for (name, eye, target) in [
        ("skool1", vec3(208., 4200., 1450.), vec3(208., 4700., 1700.)),
        ("skool2", vec3(-64., -3440., 70.), vec3(-64., -2800., 480.)),
        (
            "garden1",
            vec3(-1772., -600., -220.),
            vec3(-1772., -160., -140.),
        ),
        (
            "potears1",
            vec3(-200., 3000., 2150.),
            vec3(-448., 3352., 2000.),
        ),
        (
            "gvillage",
            vec3(-5200., 5000., 250.),
            vec3(-3100., 3000., 600.),
        ),
        (
            "pandemonium",
            vec3(-4150., 2750., -170.),
            vec3(-3700., 2400., -376.),
        ),
        (
            "pandemonium",
            vec3(-3320., -700., -400.),
            vec3(-2950., -350., -704.),
        ),
        ("wforest", Vec3::ZERO, Vec3::ZERO),
    ] {
        let mut scene = crate::render::Scene::load(assets, name)?;
        if name == "skool1" {
            crate::render::check_layers(&scene).await?;
        }
        let lower_slime = name == "pandemonium" && eye.z < -300.;
        let (eye, target) = if name == "pandemonium" {
            let surface = scene
                .map
                .surfaces
                .iter()
                .filter(|s| scene.map.shaders[s.shader].name == "textures/liquid/green_slime2_1")
                .nth(usize::from(lower_slime))
                .unwrap();
            let (vertices, indices) = scene.map.triangulate(surface);
            let mut view = None;
            'triangles: for triangle in indices.chunks_exact(3) {
                let target = triangle
                    .iter()
                    .map(|&i| vertices[i as usize].position)
                    .sum::<Vec3>()
                    / 3.;
                for offset in [
                    vec3(160., 0., 80.),
                    vec3(-160., 0., 80.),
                    vec3(0., 160., 80.),
                    vec3(0., -160., 80.),
                ] {
                    let eye = target + offset;
                    let sight = scene
                        .world
                        .sweep(target + Vec3::Z * 8., eye, Vec3::splat(4.));
                    if !sight.start_solid
                        && sight.fraction == 1.
                        && scene.world.body_clear(eye - Vec3::Z * 48.)
                    {
                        view = Some((eye, target));
                        break 'triangles;
                    }
                }
            }
            anyhow::ensure!(view.is_some(), "No clear slime inspection camera");
            view.unwrap()
        } else if eye == Vec3::ZERO {
            let (eye, yaw) = crate::games::alice::interaction::spawn(&scene.map, None);
            (eye, eye + vec3(yaw.cos(), yaw.sin(), 0.4) * 300.)
        } else {
            (eye, target)
        };
        let mut particles = crate::particles::Steam::load(assets, &scene.map)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, name, None)?;
        interactions.sync(&mut scene.world);
        if name == "garden1" {
            check_runtime(&mut particles, &scene.world, &mut interactions.event_world)?;
        }
        println!(
            "Camera {name}: {eye:?}, body clear {}",
            scene.world.body_clear(eye - Vec3::Z * 48.)
        );
        let transforms = interactions.transforms();
        for frame in 0..121 {
            clear_background(scene.atmosphere.background());
            set_camera(&Camera3D {
                position: eye,
                target,
                up: Vec3::Z,
                fovy: 75_f32.to_radians(),
                z_near: 2.,
                z_far: 30000.,
                ..Default::default()
            });
            particles.update(1. / 60., eye, &scene.world);
            scene.draw(eye, frame as f32 / 60., false, false, &transforms);
            crate::render::depth_read_only(|| {
                scene.draw_with_particles(
                    eye,
                    (target - eye).normalize_or_zero(),
                    frame as f32 / 60.,
                    false,
                    &transforms,
                    &particles,
                );
            });
            if frame == 120 {
                let suffix = if lower_slime { "-lower" } else { "" };
                crate::render::save_capture(std::path::Path::new(&format!(
                    "private/fidelity-{name}{suffix}.png"
                )))?;
                println!(
                    "PASS staged {name}: {} triangles, {} missing images {:?}",
                    scene.triangles,
                    scene.missing.len(),
                    scene.missing
                );
            }
            set_default_camera();
            next_frame().await;
        }
    }
    crate::render::check_depth().await?;
    Ok(())
}

/// Loading all maps catches late-campaign texture/model/parser regressions.
/// Entrance screenshots are smoke tests, not proof of those maps' playability.
pub async fn corpus_check(assets: &mut Assets) -> Result<()> {
    fn resident_pixels(scene: &mut crate::render::Scene) -> Vec<u8> {
        let eye = vec3(208., 4200., 1450.);
        clear_background(scene.atmosphere.background());
        set_camera(&Camera3D {
            position: eye,
            target: vec3(208., 4700., 1700.),
            up: Vec3::Z,
            fovy: 75_f32.to_radians(),
            z_near: 2.,
            z_far: 30000.,
            ..Default::default()
        });
        crate::lighting::select(vec![], eye, &scene.world);
        crate::render_fx::begin(eye, vec3(0., 500., 250.), 1., &scene.atmosphere, false);
        scene.draw(eye, 1., false, false, &[]);
        scene.draw(eye, 1., false, true, &[]);
        crate::render_fx::finish();
        let pixels = get_screen_data().bytes;
        gl_use_default_material();
        set_default_camera();
        pixels
    }
    // Keep another scene alive, as normal map/save replacement does. Re-render it
    // after every new scene to check the shared pipeline's lightmap rebinding too.
    let mut resident = crate::render::Scene::load(assets, "skool1")?;
    let reference = resident_pixels(&mut resident);
    next_frame().await;
    let names = assets.maps();
    let mut fallbacks = Vec::new();
    for name in &names {
        let mut scene = crate::render::Scene::load(assets, name)?;
        let mut particles = crate::particles::Steam::load(assets, &scene.map)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, name, None)?;
        interactions.sync(&mut scene.world);
        let transforms = interactions.transforms();
        let (eye, yaw) = crate::games::alice::interaction::spawn(&scene.map, None);
        let direction = vec3(yaw.cos(), yaw.sin(), 0.2).normalize();
        particles.sync(|id| interactions.event_world.enabled(id));
        particles.update(1. / 30., eye, &scene.world);
        clear_background(scene.atmosphere.background());
        set_camera(&Camera3D {
            position: eye,
            target: eye + direction,
            up: Vec3::Z,
            fovy: 75_f32.to_radians(),
            z_near: 2.,
            z_far: 30000.,
            ..Default::default()
        });
        crate::lighting::select(particles.lights(), eye, &scene.world);
        crate::render_fx::begin(eye, direction, 1., &scene.atmosphere, false);
        scene.draw(eye, 1., false, false, &transforms);
        scene.draw_with_particles(eye, direction, 1., false, &transforms, &particles);
        let (_, dropped) = crate::render_fx::finish();
        anyhow::ensure!(dropped == 0, "Transparency queue budget exceeded in {name}");
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
        anyhow::ensure!(
            resident_pixels(&mut resident) == reference,
            "Shared renderer changed the resident scene after drawing {name}"
        );
        next_frame().await;
        if !scene.missing.is_empty() {
            fallbacks.push((name.clone(), scene.missing.clone()));
        }
        println!("PASS corpus {name}");
    }
    println!(
        "PASS native load/draw for {} maps; fallback image references {fallbacks:?}",
        names.len()
    );
    println!("PASS simultaneous scenes reuse GPU pipelines and preserve exact resident lightmap/sky pixels across all map changes");
    Ok(())
}

fn check_runtime(
    steam: &mut Steam,
    world: &World,
    state: &mut crate::games::alice::event::Runtime,
) -> Result<()> {
    use anyhow::ensure;
    ensure!(
        !steam.emitters.is_empty(),
        "Particle runtime fixture needs emitters"
    );
    let saved = state.snapshot();
    let eye = steam.emitters[0].origin;
    steam.sync(|id| state.enabled(id));
    steam.update(0.05, eye, world);
    ensure!(!steam.puffs.is_empty(), "Active waterfall did not emit");
    let before = steam
        .puffs
        .iter()
        .map(|p| (p.position, p.age))
        .collect::<Vec<_>>();
    steam.update(0., eye, world);
    ensure!(
        before
            == steam
                .puffs
                .iter()
                .map(|p| (p.position, p.age))
                .collect::<Vec<_>>(),
        "Pause moved particles"
    );
    for e in &steam.emitters {
        state.set_enabled(crate::entity::Id(e.id), false)?;
    }
    // Round-trip the shared saved state, then verify it controls rebuilt emitters.
    let encoded = serde_json::to_vec(&state.snapshot())?;
    state.restore(&serde_json::from_slice(&encoded)?)?;
    steam.sync(|id| state.enabled(id));
    steam.puffs.clear();
    for _ in 0..120 {
        steam.update(1. / 60., eye, world);
    }
    ensure!(steam.puffs.is_empty(), "Disabled saved emitter restarted");
    state.restore(&saved)?;
    steam.sync(|id| state.enabled(id));
    steam.update(0.05, eye, world);
    ensure!(
        !steam.puffs.is_empty(),
        "Re-enabled emitter remained stopped"
    );
    steam.stop();
    ensure!(
        steam.emitters.iter().any(|e| e.enabled),
        "School steam shutdown disabled waterfall spray"
    );
    for _ in 0..900 {
        steam.update(1. / 60., eye, world);
    }
    ensure!(
        steam.puffs.len() <= 4096
            && steam
                .puffs
                .iter()
                .all(|p| p.position.is_finite() && p.age < p.life),
        "Unbounded/invalid particle lifetime"
    );
    steam.puffs.clear();
    println!("PASS emitter pause, persisted activation, reactivation, selective steam stop and bounded expiry");
    Ok(())
}
