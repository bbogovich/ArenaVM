//! The shared transparency queue against authored maps.
use crate::assets::Assets;
use crate::environment::Atmosphere;
use crate::materials::{Blend, Stage};
use crate::render_fx::*;
use anyhow::Result;
use macroquad::prelude::*;

pub async fn check(assets: &mut Assets) -> Result<()> {
    use anyhow::ensure;
    std::fs::create_dir_all("private/render-fx")?;
    let mut scene = crate::render::Scene::load(assets, "skool1")?;
    let white = Texture2D::from_rgba8(1, 1, &[255; 4]);
    let quad = |z: f32, color: Color| Mesh {
        vertices: [
            vec3(-1., -1., z),
            vec3(1., -1., z),
            vec3(1., 1., z),
            vec3(-1., 1., z),
        ]
        .into_iter()
        .zip([vec2(0., 1.), vec2(1., 1.), vec2(1., 0.), vec2(0., 0.)])
        .map(|(position, uv)| Vertex {
            position,
            uv,
            color: color.into(),
            normal: Vec4::ZERO,
        })
        .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Some(white.clone()),
    };
    let camera = Camera3D {
        position: vec3(0., 0., 10.),
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: Projection::Orthographics,
        fovy: 4.,
        z_near: 0.1,
        z_far: 50.,
        ..Default::default()
    };
    crate::lighting::select(vec![], camera.position, &scene.world);
    for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
        clear_background(BLACK);
        set_camera(&camera);
        begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
        submit(
            vec![pass(
                quad(0., WHITE),
                &Stage::default(),
                true,
                false,
                Default::default(),
            )?],
            false,
        );
        for i in order {
            let color = [
                Color::new(0., 0., 1., 0.5),
                Color::new(1., 0., 0., 0.5),
                Color::new(0., 1., 0., 0.5),
            ][i];
            effect(&quad(i as f32 + 1., color), Blend::Alpha);
        }
        let (_, dropped) = finish();
        ensure!(dropped == 0, "Transparent queue dropped geometry");
        let frame = get_screen_data();
        let pixel = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        ensure!(
            (pixel.r - 0.375).abs() < 0.025
                && (pixel.g - 0.625).abs() < 0.025
                && (pixel.b - 0.25).abs() < 0.025,
            "Cross-category order changed compositing: {order:?} {pixel:?}"
        );
        next_frame().await;
    }
    println!("PASS triangle-sorted water/actor/pickup/effect alpha ordering across three submission permutations");
    let mut blue = quad(0., WHITE);
    blue.texture = Some(Texture2D::from_rgba8(1, 1, &[0, 0, 255, 255]));
    let mut red = quad(1., WHITE);
    red.texture = Some(Texture2D::from_rgba8(1, 1, &[255, 0, 0, 255]));
    for alpha in [0_f32, 0.12, 0.75, 1.] {
        clear_background(BLACK);
        set_camera(&camera);
        begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), true);
        skin(&blue);
        with_skin_opacity(alpha, || skin(&red));
        finish();
        let frame = get_screen_data();
        let p = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        ensure!(
            (p.r - alpha).abs() < 0.025 && (p.b - (1. - alpha)).abs() < 0.025,
            "Entity alpha was discarded or ignored: {alpha}/{p:?}"
        );
        next_frame().await;
        clear_background(BLACK);
        set_camera(&camera);
        begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), true);
        skin(&blue);
        finish();
        let frame = get_screen_data();
        let p = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        ensure!(p.b > 0.98, "Entity opacity leaked into another draw");
        next_frame().await;
    }
    let layers = crate::materials::parse("ghost_fixture\n{\nsurfaceparm trans\n{\nmap $whiteimage\nblendfunc blend\nrgbgen const 1 0 0\n}\n{\nmap $whiteimage\nblendfunc filter\nrgbgen const .5 .5 .5\n}\n}")?;
    let ghost_texture = Texture2D::from_rgba8(1, 1, &[255; 4]);
    let owner = register(assets, &ghost_texture, &["ghost_fixture".into()], &layers)?;
    let mut ghost = quad(1., WHITE);
    ghost.texture = Some(ghost_texture);
    for alpha in [0_f32, 0.12, 0.75, 1.] {
        clear_background(BLACK);
        set_camera(&camera);
        begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), true);
        skin(&blue);
        with_skin_opacity(alpha, || skin(&ghost));
        finish();
        let frame = get_screen_data();
        let p = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        let filter = 1. - 0.5 * alpha;
        ensure!(
            (p.r - alpha * filter).abs() < 0.025 && (p.b - (1. - alpha) * filter).abs() < 0.025,
            "Multiplicative ghost layer ignored entity fade: {alpha}/{p:?}"
        );
        next_frame().await;
    }
    drop(owner);
    println!("PASS Phantasmagoria opacity, low-alpha visibility and independent actor state");
    clear_background(BLACK);
    set_camera(&camera);
    begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
    submit(
        vec![pass(
            quad(4., Color::new(1., 0., 0., 1.)),
            &Stage::default(),
            true,
            false,
            Default::default(),
        )?],
        false,
    );
    effect(&quad(1., BLUE), Blend::Alpha);
    finish();
    let frame = get_screen_data();
    let pixel = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    ensure!(
        pixel.r > 0.98 && pixel.b < 0.02,
        "Transparent geometry bypassed opaque depth: {pixel:?}"
    );
    next_frame().await;
    println!("PASS queued transparency respects solid depth");
    let layered = crate::materials::parse("fixture\n{\nsurfaceparm trans\n{\nmap $whiteimage\nblendfunc add\nrgbgen const .2 0 0\n}\n{\nmap $whiteimage\nblendfunc filter\nrgbgen const .5 1 1\n}\n{\nmap $whiteimage\nblendfunc add\nrgbgen const 0 0 .3\n}\n}")?;
    let owner = register(assets, &white, &["fixture".into()], &layered)?;
    clear_background(Color::new(0.2, 0.2, 0.2, 1.));
    set_camera(&camera);
    begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
    skin(&quad(1., WHITE));
    finish();
    let frame = get_screen_data();
    let pixel = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    ensure!(
        (pixel.r - 0.2).abs() < 0.025
            && (pixel.g - 0.2).abs() < 0.025
            && (pixel.b - 0.5).abs() < 0.025,
        "Skin/pickup layer order changed: {pixel:?}"
    );
    drop(owner);
    next_frame().await;
    let mut translucent = quad(1., WHITE);
    translucent.texture = Some(Texture2D::from_rgba8(1, 1, &[255, 0, 0, 64]));
    clear_background(BLACK);
    set_camera(&camera);
    begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
    effect(&translucent, Blend::Add);
    finish();
    let frame = get_screen_data();
    let pixel = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    ensure!(
        (pixel.r - 0.25).abs() < 0.025 && pixel.g < 0.02,
        "Additive sprite lost texture alpha: {pixel:?}"
    );
    next_frame().await;
    println!("PASS registered model layers and additive sprite texture alpha");
    // Real light declarations and GPU contribution, including the models-only mask.
    let lights = vec![crate::lighting::Light {
        position: vec3(0., 0., 2.),
        color: vec3(0.4, 0., 0.),
        radius: 10.,
        only_models: false,
        flare: false,
    }];
    crate::lighting::fixture_lights(lights);
    clear_background(BLACK);
    set_camera(&camera);
    begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
    submit(
        vec![pass(
            quad(0., Color::new(0.2, 0.2, 0.2, 1.)),
            &Stage::default(),
            true,
            true,
            Default::default(),
        )?],
        false,
    );
    finish();
    let image = get_screen_data();
    let pixel = image.get_pixel(image.width as u32 / 2, image.height as u32 / 2);
    ensure!(
        pixel.r > pixel.g + 0.25 && pixel.g > 0.15,
        "Dynamic light did not reach GPU: {pixel:?}"
    );
    crate::render::save_capture(std::path::Path::new(
        "private/render-fx/light-regression.png",
    ))?;
    next_frame().await;
    println!("PASS dynamic-light colour/radius reaches actual world shader");
    let authored = crate::particles::declared_lights(assets, "croquetball")?;
    ensure!(
        !authored.is_empty(),
        "Missing supplied croquet light declaration"
    );
    for model in [false, true] {
        crate::lighting::fixture_lights(vec![crate::lighting::Light {
            position: vec3(0., 0., 2.),
            color: vec3(0.4, 0., 0.),
            radius: 10.,
            only_models: true,
            flare: false,
        }]);
        clear_background(BLACK);
        set_camera(&camera);
        begin(camera.position, -Vec3::Z, 0., &Atmosphere::default(), false);
        submit(
            vec![pass(
                quad(0., Color::new(0.2, 0.2, 0.2, 1.)),
                &Stage::default(),
                model,
                true,
                Default::default(),
            )?],
            false,
        );
        finish();
        let f = get_screen_data();
        let p = f.get_pixel(f.width as u32 / 2, f.height as u32 / 2);
        ensure!(
            if model {
                p.r > p.g + 0.25
            } else {
                (p.r - p.g).abs() < 0.025
            },
            "models-only light mask: {model} {p:?}"
        );
        next_frame().await;
    }
    let floor =
        crate::collision::World::fixture(&[(vec3(-200., -200., -10.), vec3(200., 200., 0.))]);
    let shadow_camera = Camera3D {
        position: Vec3::Z * 100.,
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: Projection::Orthographics,
        fovy: 80.,
        z_near: 0.1,
        z_far: 200.,
        ..Default::default()
    };
    crate::lighting::fixture_lights(vec![]);
    for height in [2., 200.] {
        clear_background(WHITE);
        set_camera(&shadow_camera);
        begin(
            shadow_camera.position,
            -Vec3::Z,
            0.,
            &Atmosphere::default(),
            false,
        );
        crate::lighting::shadow(&floor, Vec3::Z * height, 22.);
        finish();
        let f = get_screen_data();
        let p = f.get_pixel(f.width as u32 / 2, f.height as u32 / 2);
        ensure!(
            if height < 10. { p.r < 0.8 } else { p.r > 0.98 },
            "Projected source shadow height: {height} {p:?}"
        );
        next_frame().await;
    }
    let flare = crate::particles::declared_lights(assets, "fx_emitter_lensflare")?;
    ensure!(
        flare.len() == 1 && flare[0].flare,
        "Supplied lens flare declaration missing"
    );
    for occluded in [false, true] {
        let wall =
            crate::collision::World::fixture(&[(vec3(-20., -20., 20.), vec3(20., 20., 21.))]);
        crate::lighting::select(
            flare.clone(),
            shadow_camera.position,
            if occluded { &wall } else { &floor },
        );
        clear_background(BLACK);
        set_camera(&shadow_camera);
        begin(
            shadow_camera.position,
            -Vec3::Z,
            0.,
            &Atmosphere::default(),
            false,
        );
        crate::lighting::flares(shadow_camera.position, -Vec3::Z);
        finish();
        let f = get_screen_data();
        let p = f.get_pixel(f.width as u32 / 2, f.height as u32 / 2);
        ensure!(
            if occluded { p.b < 0.02 } else { p.b > 0.1 },
            "Source flare occlusion: {occluded} {p:?}"
        );
        next_frame().await;
    }
    println!("PASS supplied light declarations, models-only mask, projected shadow height and flare wall occlusion");
    let mut timings = Vec::new();
    for name in ["skool1", "potears1", "pandemonium"] {
        scene = crate::render::Scene::load(assets, name)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, name, None)?;
        let mut steam = crate::particles::Steam::load(assets, &scene.map)?;
        steam.animate(1.);
        steam.sync(|id| interactions.event_world.enabled(id));
        let eye = scene.map.spawn().0 + vec3(0., 0., 50.);
        for _ in 0..60 {
            steam.update(1. / 60., eye, &scene.world);
        }
        let direction = Vec3::Y;
        for mode in ["legacy", "queue", "queue_and_light"] {
            let enabled = mode == "queue_and_light";
            let mut total = 0.;
            let mut samples = Vec::new();
            let mut visible_lights = 0;
            for i in 0..8 {
                clear_background(scene.atmosphere.background());
                let view = Camera3D {
                    position: eye,
                    target: eye + direction,
                    up: Vec3::Z,
                    z_near: 2.,
                    z_far: 30000.,
                    fovy: 75f32.to_radians(),
                    ..Default::default()
                };
                set_camera(&view);
                let start = std::time::Instant::now();
                let mut lights = steam.lights();
                // A named fixture adds an actual authored projectile light ahead of
                // this fixed camera, so the on/off cost is measured even in unlit maps.
                lights.extend(crate::games::alice::weapons::lit_at(&authored, eye + direction * 32.));
                crate::lighting::select(if enabled { lights } else { vec![] }, eye, &scene.world);
                visible_lights = crate::lighting::count();
                if mode != "legacy" {
                    begin_view(&view, 1., &scene.atmosphere, false);
                }
                let transforms = interactions.transforms();
                scene.draw(eye, 1., false, false, &transforms);
                scene.draw_with_particles(eye, direction, 1., false, &transforms, &steam);
                let (_, dropped) = if mode != "legacy" { finish() } else { (0, 0) };
                ensure!(dropped == 0, "Queue budget exceeded in {name}");
                unsafe {
                    get_internal_gl().flush();
                    macroquad::miniquad::gl::glFinish();
                }
                if i > 1 {
                    let ms = start.elapsed().as_secs_f64() * 1000.;
                    total += ms;
                    samples.push(ms);
                }
                if enabled && i == 7 {
                    crate::render::save_capture(std::path::Path::new(&format!(
                        "private/render-fx/{name}.png"
                    )))?;
                }
                next_frame().await;
            }
            timings.push(
                serde_json::json!({"map":name,"mode":mode,"authored_projectile_fixture":enabled,"visible_lights":visible_lights,"mean_cpu_gpu_ms":total/6.,"samples_ms":samples}),
            );
        }
    }
    std::fs::write(
        "private/render-fx/performance.json",
        serde_json::to_vec_pretty(&timings)?,
    )?;
    println!("PASS three real-map particle/transparency fixtures; synchronized CPU+GPU timings: {timings:?}");
    Ok(())
}
