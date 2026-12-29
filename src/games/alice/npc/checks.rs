//! The cast's headless checks and staged placement views.
use super::*;

pub fn check_combat(assets: &mut Assets) -> Result<()> {
    let map = Bsp::parse(&assets.read("maps/skool1.bsp")?)?;
    let mut world = World::from_bsp(&map)?;
    let interactions = crate::games::alice::interaction::Interactions::load(&map)?;
    interactions.sync(&mut world);
    let data = Data::load(assets, "cardguard_club", &[])?;
    let timing = data.combat.context("Missing club guard combat clips")?;
    ensure!(
        timing.hit < timing.attack,
        "Strike falls outside attack clip"
    );
    let eye = vec3(-1888., 1752., -464.);
    let mut results = Vec::new();
    for fps in [30, 60, 144] {
        let mut guard = Guard::new(vec3(-1888., 2040., -504.), -std::f32::consts::FRAC_PI_2, 1.);
        let mut damage = 0.;
        for _ in 0..fps * 12 {
            damage += guard.advance(1. / fps as f32, &world, eye, timing).damage;
        }
        ensure!(
            damage > 0.,
            "Guard never reached or struck Alice at {fps} Hz"
        );
        ensure!(
            guard.feet.truncate().distance(eye.truncate()) < 65.,
            "Guard failed pursuit"
        );
        let targets = [guard.target(0)];
        let ctx = combat::Context {
            world: &world,
            targets: &targets,
        };
        let direction = (targets[0].center - eye).normalize();
        ensure!(
            combat::contact(&ctx, eye, eye + direction * 65., 2.).is_some(),
            "Blade cannot reach guard"
        );
        results.push((guard.feet, damage));
        for _ in 0..3 {
            guard.hurt(combat::weapon_damage(0, false));
        }
        ensure!(
            guard.health == 0. && guard.state == combat::State::Dead,
            "Guard survives three Blade hits"
        );
        println!("PASS school encounter {fps} Hz: pursuit, {damage} outgoing damage, Blade contact, defeat");
    }
    for r in &results[1..] {
        ensure!(
            (r.0 - results[0].0).length() < 0.1 && r.1 == results[0].1,
            "Frame-rate-dependent encounter"
        );
    }
    println!("PASS club guard: alert/walk/attack/pain/death clips and school floor encounter");
    Ok(())
}

pub fn check(assets: &mut Assets) -> Result<()> {
    let specs = texture::read_materials(assets)?;
    let mut models: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut actors = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let spawns = placements(&map, &name, None, false);
        println!("{name}: {} eligible placements", spawns.len());
        actors += spawns.len();
        for s in spawns {
            let names = models.entry(s.model).or_default();
            if let Some(a) = s.animation {
                names.insert(a);
            }
        }
    }
    let mut valid = 0;
    let mut failed = 0;
    let mut clips = 0;
    for (name, extra) in &models {
        let checked = (|| -> Result<usize> {
            let data = Data::load(assets, name, &extra.iter().cloned().collect::<Vec<_>>())?;
            for s in &data.skeleton.surfaces {
                if data.meta.hidden.contains(&s.name) || data.meta.hidden.contains("all") {
                    continue;
                }
                let skin = data
                    .def
                    .skins
                    .get(&s.name)
                    .or_else(|| data.def.skins.get("all"))
                    .context("Missing skin")?;
                let path = texture::resolve(assets, &format!("{}/{skin}", data.def.path), &specs)
                    .or_else(|| texture::resolve(assets, skin, &specs))
                    .context("Unresolved NPC skin")?;
                texture::decode(assets, &path)?;
            }
            for (attachment, tag, _) in &data.meta.attachments {
                ensure!(
                    data.skeleton.bones.iter().any(|b| &b.name == tag),
                    "Missing attachment bone"
                );
                let (def, model) = crate::games::alice::weapons::read_model(assets, attachment)?;
                for surface in &model.surfaces {
                    let skin = def
                        .skins
                        .get(&surface.name)
                        .or_else(|| def.skins.get("all"))
                        .context("Missing attachment skin")?;
                    let path = texture::resolve(assets, &format!("{}/{skin}", def.path), &specs)
                        .or_else(|| texture::resolve(assets, skin, &specs))
                        .context("Unresolved attachment texture")?;
                    texture::decode(assets, &path)?;
                }
            }
            for clip in data.clips.values() {
                for frame in &clip.frames {
                    let pose = data.skeleton.global_pose(&frame.pose);
                    ensure!(
                        data.skeleton
                            .surfaces
                            .iter()
                            .flat_map(|s| &s.vertices)
                            .all(|v| v.position(&pose).is_finite()),
                        "Invalid NPC skinning"
                    );
                }
            }
            let listed = OFF_NORM_TAGS.iter().find(|(model, ..)| model == name);
            let allowed: BTreeSet<&str> = listed
                .map(|(_, tags, _)| tags.iter().copied().collect())
                .unwrap_or_default();
            let found: BTreeSet<&str> = data.off_norm_tags.iter().map(String::as_str).collect();
            ensure!(
                found.is_subset(&allowed),
                "Off-norm tag rotations {found:?} are not covered by the OFF_NORM_TAGS entry {allowed:?}"
            );
            ensure!(
                listed.is_none() || !found.is_empty(),
                "Stale OFF_NORM_TAGS entry: no loaded clip needs the tolerance"
            );
            if let Some((_, _, reason)) = listed {
                println!("ALLOWED NPC {name}: renormalised tag bones {found:?}: {reason}");
            }
            Ok(data.clips.len())
        })();
        match checked {
            Ok(count) => {
                valid += 1;
                clips += count;
                println!("OK NPC {name}: {count} clips");
            }
            Err(e) => {
                println!("DEFERRED NPC {name}: {e:#}");
                failed += 1;
            }
        }
    }
    ensure!(
        failed == 0 && valid > 0,
        "{failed} unexpected NPC validation failures"
    );
    println!("PASS NPC audit: {actors} eligible placements, {valid}/{} supported models, {clips} loaded clips",models.len());
    Ok(())
}

/// Read-only placement audit against each map's current solid geometry. This
/// does not imply that an unsupported map's scripted cast has been restored.
pub fn check_placement(assets: &mut Assets) -> Result<()> {
    let mut supported = 0;
    let mut airborne = 0;
    let mut unresolved = 0;
    let mut moved = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let mut world = World::from_bsp(&map)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&map)?;
        interactions.set_entry(assets, &map, &name, None)?;
        interactions.sync(&mut world);
        for s in placements(&map, &name, None, false) {
            let meta = metadata(&String::from_utf8_lossy(
                &assets.read(&format!("models/{}.tik", s.model))?,
            ))?;
            if meta.airborne {
                airborne += 1;
                continue;
            }
            let (min, max) = meta
                .bounds
                .unwrap_or((vec3(-16., -16., 0.), vec3(16., 16., 60.)));
            let center = (min + max) * 0.5 * s.scale;
            let half = (max - min) * 0.5 * s.scale;
            if let Some(p) = world.actor_footing(s.origin, center, half, 1024.) {
                let trace = world.sweep(p + center, p + center - Vec3::Z, half);
                ensure!(
                    !trace.start_solid && trace.fraction < 1. && trace.normal.z >= 0.65,
                    "Actor did not reach clear support: {name}/{}",
                    s.name
                );
                supported += 1;
                if (p.z - s.origin.z).abs() > 1. {
                    moved += 1;
                    println!(
                        "SETTLED {name}/{} {}: {:?} -> {:?}",
                        s.name, s.model, s.origin, p
                    );
                }
            } else {
                unresolved += 1;
                println!("UNRESOLVED {name}/{} {} {:?}", s.name, s.model, s.origin);
                if name.starts_with("centipede") {
                    let t = world.sweep(s.origin, s.origin - Vec3::Z * 1024., Vec3::splat(0.5));
                    let clear = [0., 8., 16., 32., 64., 128.].map(|lift| {
                        !world
                            .sweep(
                                s.origin + center + Vec3::Z * lift,
                                s.origin + center + Vec3::Z * lift,
                                half,
                            )
                            .start_solid
                    });
                    println!("  SUPPORT point {t:?}, clear at lift 0/8/16/32/64/128 {clear:?}");
                }
            }
        }
    }
    ensure!(
        supported > 0 && moved > 0 && airborne > 0,
        "Empty actor placement audit"
    );
    println!("PASS actor support audit: {supported} supported ({moved} corrected), {airborne} flyers/swimmers preserved, {unresolved} editor placements without safe support");
    Ok(())
}

/// Explicit staged views of the reported maps; does not touch campaign saves.
pub async fn render_placement(assets: &mut Assets) -> Result<()> {
    ambient::render_check(assets).await?;
    for (map, name) in [
        ("gvillage", "torchgnome1"),
        ("gvillage", "torchgnome3"),
        ("centipede1", "ant_runner1"),
        ("centipede2", "ant_guard2"),
        ("skool1", "return_insane2"),
    ] {
        let mut scene = crate::render::Scene::load(assets, map)?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, map, None)?;
        interactions.sync(&mut scene.world);
        let mut npcs = Npcs::load(assets, &scene.map, map, None, false, false)?;
        npcs.update(0., &scene.world, Vec3::splat(100000.));
        ensure!(
            npcs.actors.iter().any(|a| a.spawn.name == name),
            "Missing placement fixture actor"
        );
        // Isolate the inspected actor so a neighbouring ant cannot obscure the
        // feet or face. The authored world and this actor's placement are intact.
        npcs.actors.retain(|a| a.spawn.name == name);
        let index = 0;
        let target = npcs.actors[index].target();
        let mut candidates = (0..16).filter_map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 16.;
            let eye = target + vec3(angle.cos() * 155., angle.sin() * 155., 24.);
            let t = scene.world.sweep(target, eye, Vec3::splat(2.));
            (!t.start_solid && t.fraction >= 1.).then_some(eye)
        });
        let eye = candidates.next().context("No clear actor fixture camera")?;
        let target_yaw = (eye.y - target.y).atan2(eye.x - target.x);
        npcs.actors[index].yaw = target_yaw + std::f32::consts::PI;
        for _ in 0..240 {
            npcs.update(1. / 60., &scene.world, eye);
        }
        let a = &npcs.actors[index];
        ensure!(
            a.walk.is_some()
                || vec2(a.yaw.cos(), a.yaw.sin()).dot((eye - a.target()).truncate().normalize())
                    > 0.99,
            "Actor did not turn toward Alice: {map}/{name}"
        );
        let identity = a.spawn.clone();
        let saved = npcs.snapshot();
        npcs.restore(&saved)?;
        ensure!(
            npcs.actors[index].spawn == identity,
            "Grounding changed saved identity"
        );
        for frame in 0..3 {
            clear_background(BLACK);
            set_camera(&Camera3D {
                position: eye,
                target,
                up: Vec3::Z,
                fovy: 65_f32.to_radians(),
                z_near: 2.,
                z_far: 30000.,
                ..Default::default()
            });
            let transforms = interactions.transforms();
            scene.draw(eye, 0., false, false, &transforms);
            npcs.draw(eye, (target - eye).normalize(), &scene.atmosphere, false);
            crate::render::depth_read_only(|| scene.draw(eye, 0., false, true, &transforms));
            set_default_camera();
            if frame == 2 {
                crate::render::save_capture(std::path::Path::new(&format!(
                    "private/actor-{map}-{name}.png"
                )))?;
            }
            next_frame().await;
        }
        println!(
            "PASS staged actor {map}/{name}: {:?} -> {:?}, facing and saved identity retained",
            identity.origin,
            npcs.actors[index].position()
        );
    }
    Ok(())
}
