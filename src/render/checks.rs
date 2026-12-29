//! The renderer's own checks and captures.
use super::*;

impl Scene {
    /// An isolated original prop proves the detail threshold independently of
    /// whether the entrance camera happens to contain a distant decoration.
    pub async fn check_detail(&mut self) -> Result<()> {
        use anyhow::ensure;
        self.bind_atlas();
        let index = self
            .batches
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                !b.detail.is_empty()
                    && b.model.is_none()
                    && b.motion.is_none()
                    && b.deforms.is_empty()
                    && !b.transparent()
            })
            .min_by(|(_, a), (_, b)| {
                let ratio =
                    |b: &Batch| b.detail[0].error / (b.bounds.1 - b.bounds.0).length().max(0.001);
                ratio(a).total_cmp(&ratio(b))
            })
            .map(|(i, _)| i)
            .context("No authored model collapse data in scene")?;
        let b = &self.batches[index];
        let center = (b.bounds.0 + b.bounds.1) * 0.5;
        let radius = (b.bounds.1 - b.bounds.0).length() * 0.5;
        let far = (b.detail[0].error * screen_height() / 0.3 + radius * 2.).max(radius * 6.);
        for (label, distance) in [("near", radius * 3.), ("far", far)] {
            let camera = Camera3D {
                position: center + vec3(0., -distance, distance * 0.25),
                target: center,
                up: Vec3::Z,
                fovy: 75_f32.to_radians(),
                z_near: 0.1,
                z_far: distance * 4. + 100.,
                ..Default::default()
            };
            let mut pixels = Vec::new();
            let mut savings = 0;
            for enabled in [false, true] {
                clear_background(Color::from_hex(0x303038));
                set_camera(&camera);
                crate::render_fx::begin_view(&camera, 0., &Atmosphere::default(), true);
                for m in &self.bound_materials {
                    Atmosphere::default().apply(m, camera.position);
                    m.set_uniform("Fullbright", 1_f32);
                    m.set_uniform("SkyFade", 0_f32);
                }
                let mut context = DrawContext {
                    fade: 1.,
                    enabled,
                    required_pvs: false,
                    faces: None,
                    cluster: None,
                    visibility: &self.map.visibility,
                    stats: DrawStats::default(),
                };
                draw_batch(
                    &mut self.batches[index],
                    &self.materials,
                    camera.position,
                    0.,
                    None,
                    Vec3::ZERO,
                    false,
                    &mut context,
                );
                crate::render_fx::finish();
                let image = get_screen_data();
                image.export_png(&format!(
                    "private/sky-performance/detail-{label}-{enabled}.png"
                ));
                pixels.push(image.bytes);
                savings = context.stats.detail_saved;
                set_default_camera();
                next_frame().await;
            }
            let changed = pixels[0]
                .chunks_exact(4)
                .zip(pixels[1].chunks_exact(4))
                .filter(|(a, b)| a[..3] != b[..3])
                .count();
            if label == "near" {
                ensure!(savings == 0 && changed == 0, "Near prop detail changed");
            } else {
                ensure!(
                    savings > 0 && changed < 8160,
                    "Distant prop detail failed: savings {savings}, changed {changed}"
                );
            }
            println!("PASS original prop {label}: {savings} triangles saved, {changed} changed pixels, distance {distance:.2}");
        }
        Ok(())
    }
}
/// Use the actual world layer shader, not a substitute, for cutout/sky/fog regressions.
pub async fn check_layers(scene: &Scene) -> Result<()> {
    use anyhow::ensure;
    scene.bind_atlas();
    for m in &scene.materials {
        m.set_uniform("SkyFade", 0_f32);
    }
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
    let draw = |rgba: [u8; 4], test: u8, blend_mode: Blend, z: f32, sky: bool| {
        let vertices = [
            vec3(-1., -1., z),
            vec3(1., -1., z),
            vec3(1., 1., z),
            vec3(-1., 1., z),
        ]
        .into_iter()
        .map(|position| Vertex {
            position,
            uv: Vec2::splat(0.5),
            normal: Vec4::ZERO,
            color: [255; 4],
        })
        .collect::<Vec<_>>();
        let mut b = Batch {
            sky_box: None,
            live: None,
            name: String::new(),
            overlay: false,
                normals_ready: false,
            face_side: crate::materials::FaceSide::Both,
            motion: None,
            full_indices: vec![0, 1, 2, 0, 2, 3],
            parts: vec![],
            bounds: (Vec3::ZERO, Vec3::ZERO),
            detail: vec![],
            animation: None,
            base: vertices.clone(),
            normals: vec![Vec3::Z; 4],
            deforms: Vec::new(),
            sky,
            portal: sky,
            center: Vec3::ZERO,
            model: None,
            mesh: Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            },
            layers: vec![Layer {
                textures: vec![Texture2D::from_rgba8(1, 1, &rgba)],
                spec: Stage {
                    blend: blend_mode,
                    alpha_test: test,
                    ..Default::default()
                },
                lit: false,
                material: blend_index(blend_mode),
            }],
        };
        draw_batch(
            &mut b,
            &scene.materials,
            camera.position,
            0.,
            None,
            Vec3::ZERO,
            false,
            &mut DrawContext {
                fade: 1.,
                enabled: false,
                required_pvs: false,
                faces: None,
                cluster: None,
                visibility: &scene.map.visibility,
                stats: DrawStats::default(),
            },
        );
    };
    let center = || {
        let f = get_screen_data();
        f.get_pixel(f.width as u32 / 2, f.height as u32 / 2)
    };
    for (cutout, alpha, visible) in [
        (1, 0, false),
        (1, 1, true),
        (2, 127, false),
        (2, 128, true),
        (3, 127, true),
        (3, 128, false),
    ] {
        clear_background(Color::new(0., 0., 1., 1.));
        set_camera(&camera);
        for m in &scene.materials {
            Atmosphere::default().apply(m, camera.position);
            m.set_uniform("Fullbright", 1_f32);
        }
        draw([255, 0, 0, alpha], cutout, Blend::Opaque, 0., false);
        let c = center();
        ensure!(
            if visible {
                c.r > 0.98 && c.b < 0.02
            } else {
                c.b > 0.98 && c.r < 0.02
            },
            "World alpha test {cutout}/{alpha}: {c:?}"
        );
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    println!("PASS actual world shader GT0/GE128/LT128 cutout boundaries");
    // This exact two-stage operation is used by Pandemonium's green slime.
    for background in [Vec3::ZERO, vec3(0.2, 0.4, 0.6)] {
        for alpha in [0, 64, 255] {
            clear_background(Color::new(background.x, background.y, background.z, 1.));
            set_camera(&camera);
            for m in &scene.materials {
                Atmosphere::default().apply(m, camera.position);
            }
            depth_read_only(|| {
                draw([64, 128, 32, alpha], 0, Blend::AlphaColor, 0., false);
                draw([16, 64, 32, 255], 0, Blend::ColorAdd, 0., false);
            });
            let expected = vec3(64., 128., 32.) / 255.
                * (background + Vec3::splat(alpha as f32 / 255.))
                * (Vec3::ONE + vec3(16., 64., 32.) / 255.);
            let actual = center();
            ensure!(
                (vec3(actual.r, actual.g, actual.b) - expected)
                    .abs()
                    .max_element()
                    < 0.018,
                "Slime blend differs from authored factors: {actual:?} vs {expected:?}"
            );
            gl_use_default_material();
            set_default_camera();
            next_frame().await;
        }
    }
    println!("PASS two-stage slime blend on black/coloured backgrounds at three alpha levels");
    for b in [
        Blend::Filter,
        Blend::DoubleFilter,
        Blend::Add,
        Blend::AlphaColor,
    ] {
        clear_background(Color::new(0.2, 0.4, 0.6, 1.));
        set_camera(&camera);
        for m in &scene.materials {
            Atmosphere {
                distance: vec4(0.8, 0.1, 0.2, 5.),
                ..Default::default()
            }
            .apply(m, camera.position);
        }
        depth_read_only(|| draw([40, 80, 120, 255], 0, b, 0., false));
        let c = center();
        ensure!(
            (c.r - 0.2).abs() < 0.015 && (c.g - 0.4).abs() < 0.015 && (c.b - 0.6).abs() < 0.015,
            "Fogged {b:?} was not blend-neutral: {c:?}"
        );
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    println!("PASS additive/filter/double-filter layers fade to their neutral blend under fog");
    clear_background(Color::new(0., 0., 1., 1.));
    set_camera(&camera);
    for m in &scene.materials {
        Atmosphere::default().apply(m, camera.position);
    }
    draw([255; 4], 0, Blend::Invisible, 1., true);
    draw([255, 0, 0, 255], 0, Blend::Opaque, 0., false);
    let c = center();
    ensure!(
        c.b > 0.98 && c.r < 0.02,
        "Sky aperture did not occlude geometry beyond it: {c:?}"
    );
    draw([0, 255, 0, 255], 0, Blend::Opaque, 2., false);
    let c = center();
    ensure!(
        c.g > 0.98 && c.b < 0.02,
        "Sky aperture covered foreground geometry: {c:?}"
    );
    println!(
        "PASS sky aperture preserves sky colour, occludes far geometry and admits foreground walls"
    );
    // The ordinary fog regression above must stay unchanged in other maps.
    // Fortress alone substitutes the sky at the fully fogged end of the ramp.
    clear_background(BLACK);
    let sky = Texture2D::from_rgba8(1, 1, &[32, 96, 160, 255]);
    for m in &scene.materials {
        m.set_texture("SkyBackdrop", sky.clone());
        m.set_uniform("SkySize", Vec2::ONE);
        m.set_uniform("SkyFade", 1_f32);
        m.set_uniform("FogAMin", vec3(-100., -100., -100.));
        m.set_uniform("FogAMax", vec3(100., 100., 100.));
        m.set_uniform("FogA", vec4(0., 0., 0., 1.));
    }
    draw([255, 0, 0, 255], 0, Blend::Opaque, 0., false);
    let c = center();
    ensure!(
        (vec3(c.r, c.g, c.b) - vec3(32., 96., 160.) / 255.)
            .abs()
            .max_element()
            < 0.02,
        "Fortress fog failed to match sky: {c:?}"
    );
    println!("PASS Fortress fog fade matches the captured sky colour");
    scene.bind_atlas();
    gl_use_default_material();
    set_default_camera();
    next_frame().await;
    Ok(())
}
pub async fn check_depth() -> Result<()> {
    use anyhow::ensure;
    let source = crate::environment::fragment("#version 100\nprecision mediump float;\nvarying lowp vec4 color;\n// FOG\nvoid main(){gl_FragColor=vec4(fogged(color.rgb,0.0),color.a);}");
    let mut materials = Vec::new();
    for i in 0..7 {
        materials.push(
            load_material(
                ShaderSource::Glsl {
                    vertex: crate::render_fx::ACTOR_VERTEX,
                    fragment: &source,
                },
                MaterialParams {
                    pipeline_params: depth_pipeline(blend(i)),
                    uniforms: crate::environment::uniforms(),
                    ..Default::default()
                },
            )
            .map_err(|e| anyhow::anyhow!("Depth test shader: {e:?}"))?,
        );
    }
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
    let quad = |z: f32, color: Color| Mesh {
        vertices: [
            vec3(-1., -1., z),
            vec3(1., -1., z),
            vec3(1., 1., z),
            vec3(-1., 1., z),
        ]
        .into_iter()
        .map(|position| Vertex {
            position,
            uv: Vec2::ZERO,
            color: color.into(),
            normal: Vec4::ZERO,
        })
        .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    let plain = Atmosphere::default();
    let fog = Atmosphere {
        distance: vec4(0.7, 0.3, 0.4, 15.),
        ..Default::default()
    };
    for i in 1..7 {
        clear_background(BLACK);
        set_camera(&camera);
        plain.apply(&materials[0], camera.position);
        gl_use_material(&materials[0]);
        draw_mesh(&quad(2., Color::new(0.2, 0.2, 0.2, 1.)));
        depth_read_only(|| {
            fog.apply(&materials[i], camera.position);
            gl_use_material(&materials[i]);
            draw_mesh(&quad(0., Color::new(1., 0.8, 0.1, 0.8)));
        });
        let frame = get_screen_data();
        let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        ensure!(
            (c.r - 0.2).abs() < 0.015 && (c.g - 0.2).abs() < 0.015 && (c.b - 0.2).abs() < 0.015,
            "Blend {i}: fogged effect leaked through wall: {c:?}"
        );
        println!("PASS blend {i}: wall occludes fogged effect");
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    clear_background(BLACK);
    set_camera(&camera);
    plain.apply(&materials[0], camera.position);
    gl_use_material(&materials[0]);
    draw_mesh(&quad(0., Color::new(0.2, 0.2, 0.2, 1.)));
    depth_read_only(|| {
        plain.apply(&materials[1], camera.position);
        gl_use_material(&materials[1]);
        draw_mesh(&quad(4., Color::new(0., 1., 0., 0.5)));
        draw_mesh(&quad(3., Color::new(1., 0., 0., 0.5)));
    });
    let frame = get_screen_data();
    let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    ensure!(
        (c.r - 0.55).abs() < 0.02 && (c.g - 0.3).abs() < 0.02 && (c.b - 0.05).abs() < 0.02,
        "Transparent pass unexpectedly wrote depth: {c:?}"
    );
    println!("PASS transparent layers test depth without writing it; subsequent frames retain working opaque depth");
    clear_view_depth();
    // The local weapon may cover world colour, but still needs its own self-occlusion.
    let mut small = quad(-2., BLUE);
    for vertex in &mut small.vertices {
        vertex.position.x *= 0.25;
        vertex.position.y *= 0.25;
    }
    gl_use_material(&materials[0]);
    draw_mesh(&small);
    for vertex in &mut small.vertices {
        vertex.position.z = -3.;
        vertex.color = RED.into();
    }
    draw_mesh(&small);
    let frame = get_screen_data();
    let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    let outside = frame.get_pixel(
        frame.width as u32 / 2,
        frame.height as u32 / 2 + frame.height as u32 / 8,
    );
    ensure!(
        (c.b - BLUE.b).abs() < 0.015 && (c.g - BLUE.g).abs() < 0.015 && c.r < 0.02,
        "Weapon depth layer did not clear or self-occlude: {c:?}"
    );
    ensure!(
        (outside.r - 0.55).abs() < 0.02 && (outside.g - 0.3).abs() < 0.02,
        "Weapon depth clear damaged world colour: {outside:?}"
    );
    println!("PASS first-person depth layer preserves world colour and weapon self-occlusion");
    gl_use_default_material();
    set_default_camera();
    next_frame().await;
    Ok(())
}
/// Write what is on the screen to a PNG.
pub(crate) fn save_capture(path: &std::path::Path) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let frame = get_screen_data();
    // OpenGL reads rows from the bottom; PNG stores rows from the top.
    let mut pixels = frame.bytes;
    let stride = frame.width as usize * 4;
    // The window is opaque, but material stages write their texture alpha to the framebuffer.
    // Saved as-is, those pixels turn transparent and image viewers show the page behind them.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for y in 0..frame.height as usize / 2 {
        let opposite = frame.height as usize - 1 - y;
        let (top, bottom) = pixels.split_at_mut(opposite * stride);
        top[y * stride..(y + 1) * stride].swap_with_slice(&mut bottom[..stride]);
    }
    image::save_buffer(
        path,
        &pixels,
        frame.width as u32,
        frame.height as u32,
        image::ColorType::Rgba8,
    )?;
    println!("Capture: {}", path.display());
    Ok(())
}
