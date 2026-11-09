//! Free-flight map viewer: Phase 1's test tool, and later the game's fly mode.
use super::movers::{near, Movers};
use super::script::vm::Vm;
use super::script::world::{Event, World};
use super::Args;
use crate::assets::Assets;
use crate::collision::{PLAYER_CENTER, PLAYER_HALF};
use crate::movement::{Controls, FixedClock, Player};
use crate::render::Scene;
use anyhow::{Context, Result};
use macroquad::prelude::*;

pub fn config() -> macroquad::conf::Conf {
    let mut conf = crate::viewer::config();
    conf.miniquad_conf.window_title = format!("ArenaVM {}", env!("CARGO_PKG_VERSION"));
    conf
}

struct Camera {
    position: Vec3,
    yaw: f32,
    pitch: f32,
}
impl Camera {
    fn forward(&self) -> Vec3 {
        vec3(self.yaw.cos() * self.pitch.cos(), self.yaw.sin() * self.pitch.cos(), self.pitch.sin())
    }
}

fn start(scene: &Scene) -> Camera {
    let (position, yaw) = scene.map.spawn();
    Camera { position, yaw, pitch: 0. }
}

fn load(assets: &mut Assets, name: &str) -> Result<Scene> {
    Scene::load(assets, name).with_context(|| format!("Loading map {name}"))
}

/// What is true of the map being played, replaced whole on a level change.
struct Level {
    scene: Scene,
    movers: Movers,
    world: World,
    vm: Option<Vm>,
    player: Option<Player>,
}

fn apply_collision(level: &mut Level) {
    let mut colliders = level.world.colliders();
    colliders.extend(level.movers.colliders());
    level.scene.world.set_dynamic(colliders);
    level.world.collision_dirty = false;
}

/// Text of spoken lines, from the `.dlg` files, shown while they play.
#[derive(Default)]
struct Subtitles {
    lines: Option<std::collections::BTreeMap<String, String>>,
    shown: Vec<(String, f32)>,
}
impl Subtitles {
    fn show(&mut self, assets: &mut Assets, path: &str, now: f32) {
        let lines = self.lines.get_or_insert_with(|| {
            let mut all = std::collections::BTreeMap::new();
            let files = assets.names().filter(|n| n.ends_with(".dlg")).map(str::to_owned).collect::<Vec<_>>();
            for file in files {
                if let Ok(bytes) = assets.read(&file) {
                    all.extend(super::actors::parse_dialogue(&String::from_utf8_lossy(&bytes)));
                }
            }
            all
        });
        if let Some(text) = lines.get(path) {
            let length = assets.read(path).ok().and_then(|b| super::script::world::sound_length(&b)).unwrap_or(3.);
            self.shown.retain(|(t, _)| t != text);
            self.shown.push((text.clone(), now + length.max(1.5)));
        }
    }
    fn draw(&mut self, now: f32) {
        self.shown.retain(|s| s.1 > now);
        let mut y = screen_height() - 28. * self.shown.len() as f32 - 8.;
        for (text, _) in &self.shown {
            let size = measure_text(text, None, 24, 1.);
            let x = ((screen_width() - size.width) * 0.5).max(8.);
            draw_text(text, x + 1., y + 1., 24., BLACK);
            draw_text(text, x, y, 24., WHITE);
            y += 28.;
        }
    }
}

/// Characters who appeared since last time get their surfaces in the scene.
fn dress_new_bodies(level: &mut Level, assets: &mut Assets) {
    for id in std::mem::take(&mut level.world.new_bodies) {
        let Some(rig) = level.world.ents[id].actor.as_ref().map(|a| a.rig.clone()) else { continue };
        let handles = level.scene.add_live(assets, id, &rig);
        if let Some(actor) = &mut level.world.ents[id].actor {
            actor.live = handles;
        }
    }
}

fn load_level(assets: &mut Assets, name: &str) -> Result<Level> {
    let scene = load(assets, name)?;
    let movers = Movers::load(&scene.map)?;
    let (world, vm) = crate::arena::script::start_level(assets, &scene.map, name);
    let mut level = Level { scene, movers, world, vm, player: None };
    apply_collision(&mut level);
    let (eye, _) = level.scene.map.spawn();
    level.player = Player::spawn(&level.scene.world, eye);
    dress_new_bodies(&mut level, assets);
    crate::arena::script::acting::tick(&mut level.world, assets, Some(&level.scene.world), eye, 0.);
    Ok(level)
}

pub async fn run(mut assets: Assets, args: Args) -> Result<()> {
    if let Some(folder) = &args.sweep {
        return sweep(&mut assets, folder).await;
    }
    let maps = super::maps(&assets);
    anyhow::ensure!(!maps.is_empty(), "No maps in the game data");
    let chosen = args
        .map
        .as_ref()
        .map(|m| maps.iter().position(|n| n == m).with_context(|| format!("No map named {m}")))
        .transpose()?;
    let mut index = match chosen {
        Some(index) => index,
        None if args.frames.is_some() => 0,
        None => choose_map(&maps, 0).await,
    };
    let mut audio = crate::audio::Audio::new(args.no_audio || args.frames.is_some(), None);
    let mut level = load_level(&mut assets, &maps[index])?;
    audio.load(&mut assets, &maps[index], &level.scene.map);
    let mut camera = start(&level.scene);
    let mut flying = level.player.is_none() || args.fly;
    if let Some([x, y, z, yaw, pitch]) = args.at {
        camera = Camera { position: vec3(x, y, z), yaw: yaw.to_radians(), pitch: pitch.to_radians() };
        flying = true;
    }
    let mut clock = FixedClock::default();
    let mut look = crate::look::MouseLook::default();
    let mut captured = args.capture.is_none() && args.frames.is_none();
    let mut time = 0f32;
    let mut frame = 0u64;
    let mut fullbright = false;
    let mut pending: Option<usize> = None;
    let mut status = String::new();
    let mut subtitles = Subtitles::default();
    loop {
        let dt = get_frame_time().min(0.1);
        time += dt;
        if is_key_pressed(KeyCode::Escape) {
            captured = !captured;
            look.release();
        }
        if !captured && is_mouse_button_pressed(MouseButton::Left) && args.frames.is_none() {
            captured = true;
        }
        look.update(captured, &mut camera.yaw, &mut camera.pitch);
        let forward = camera.forward();
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        let axis = |plus, minus| is_key_down(plus) as i32 as f32 - is_key_down(minus) as i32 as f32;
        if is_key_pressed(KeyCode::V) {
            flying = !flying;
            if !flying {
                // Land where the camera is, if there is room; otherwise stay in the air.
                let eye = camera.position - Vec3::Z * crate::games::active().eye
                    + Vec3::Z * crate::movement::EYE_HEIGHT;
                match Player::spawn(&level.scene.world, eye) {
                    Some(player) => level.player = Some(player),
                    None => {
                        flying = true;
                        status = "No room to stand here".into();
                    }
                }
            }
        }
        if flying {
            let speed = if is_key_down(KeyCode::LeftShift) { 1600. } else { 500. } * dt;
            camera.position += forward * axis(KeyCode::W, KeyCode::S) * speed
                + right * axis(KeyCode::D, KeyCode::A) * speed
                + Vec3::Z * axis(KeyCode::E, KeyCode::Q) * speed;
        } else if let Some(player) = &mut level.player {
            let flat = vec2(camera.yaw.cos(), camera.yaw.sin());
            let side = vec2(flat.y, -flat.x);
            let before = player.feet;
            let (was_grounded, jumps, landings) = (player.grounded, player.jumps, player.landings);
            // A scene holds the player still by leaving out every movement input.
            let frozen = level.world.frozen;
            let wish = if frozen {
                Vec2::ZERO
            } else {
                flat * axis(KeyCode::W, KeyCode::S) + side * axis(KeyCode::D, KeyCode::A)
            };
            let controls = Controls {
                wish,
                jump: !frozen && is_key_pressed(KeyCode::Space),
                // Running is the default, as in a first-person shooter; Shift walks.
                run: !is_key_down(KeyCode::LeftShift),
                swim: forward * axis(KeyCode::W, KeyCode::S) + right * axis(KeyCode::D, KeyCode::A),
                rise: axis(KeyCode::Space, KeyCode::LeftControl),
                use_pressed: is_key_pressed(KeyCode::F),
            };
            clock.advance(dt as f64, &level.scene.world, player, controls);
            audio.movement(
                (player.feet - before).truncate().length(),
                player.grounded && was_grounded,
                player.jumps != jumps,
                player.landings != landings,
            );
            camera.position = player.feet + Vec3::Z * crate::games::active().eye;
        }
        // Holding Return hurries a scene along: it runs the script and the world faster.
        let speed = if is_key_down(KeyCode::Enter) { 8. } else { 1. };
        let world_dt = dt * speed;
        let feet = level.player.as_ref().map_or(camera.position, |p| p.feet);
        let using = is_key_pressed(KeyCode::F);
        if let Some(vm) = &mut level.vm {
            crate::arena::script::step(vm, &mut level.world, &mut assets, world_dt);
        }
        level.world.tick(world_dt, feet, using);
        dress_new_bodies(&mut level, &mut assets);
        let viewer = level.world.view().map_or(camera.position, |v| v.position);
        crate::arena::script::acting::tick(&mut level.world, &mut assets, Some(&level.scene.world), viewer, world_dt);
        let bodies = level.world.body_colliders(feet);
        level.scene.world.set_bodies(bodies);
        for event in std::mem::take(&mut level.world.events) {
            match event {
                Event::Sound(path, origin) => audio.world_effect_at(&path, origin),
                Event::Dialog(path, _) => {
                    subtitles.show(&mut assets, &path, level.world.time);
                    audio.speak_over(&mut assets, &path);
                }
                Event::VertexClip(id, clip, looping) => {
                    level.scene.play_vertex_clip(&mut assets, id, &clip, time, looping);
                }
                Event::Music(mood) => {
                    if let Err(error) = audio.mood(&mut assets, &mood) {
                        println!("Music {mood}: {error:#}");
                    }
                }
                Event::OpenDoor(model) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.requested = true;
                    }
                }
                Event::CloseDoor(model) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.requested = false;
                        door.position = door.position.max(0.);
                        if !matches!(door.state, super::movers::State::Closed) {
                            door.state = super::movers::State::Closing;
                        }
                    }
                }
                Event::LockDoor(model, locked) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.locked = locked;
                    }
                }
            }
        }
        if let (Some(goal), Some(player)) = (level.world.player_warp.take(), &mut level.player) {
            player.feet = goal + Vec3::Z;
            player.velocity = Vec3::ZERO;
            if !flying {
                camera.position = player.feet + Vec3::Z * crate::games::active().eye;
            }
        }
        if let Some(next) = level.world.next_level.take() {
            let next = next.split('$').next().unwrap_or(&next).to_ascii_lowercase();
            match maps.iter().position(|m| *m == next) {
                Some(found) => pending = Some(found),
                None => status = format!("The script asked for a map that isn't there: {next}"),
            }
        }
        // Doors answer whoever is near them, unless locked or waiting to be told.
        let body = level.player.as_ref().filter(|_| !flying).map(|p| p.feet);
        let listener = camera.position;
        let mut changed = false;
        for door in &mut level.movers.doors {
            let center = (door.min + door.max) * 0.5;
            let close = near(listener, door.min, door.max, 96.) || level.world.walker_near(door.min, door.max);
            if using && close && !door.locked {
                door.requested = true;
            }
            let wanted = door.requested || (door.auto && !door.locked && close);
            if door.requested && door.position >= door.travel {
                door.requested = false;
            }
            let blocked = body.is_some_and(|feet| {
                door.collider
                    .translated(door.offset())
                    .touches(feet + PLAYER_CENTER, feet + PLAYER_CENTER, PLAYER_HALF)
            });
            let was = door.position;
            if let Some(sound) = door.tick(dt, wanted, blocked).map(str::to_owned) {
                audio.world_effect_at(&sound, center);
            }
            changed |= door.position != was;
        }
        if changed || level.world.collision_dirty {
            apply_collision(&mut level);
        }
        audio.prepare(&mut assets, &level.scene.world, listener, false, dt);
        audio.update(dt, listener, camera.yaw, false, false);
        if let Some(feet) = body {
            if let Some((_, _, destination)) = level
                .movers
                .teleports
                .iter()
                .find(|(min, max, _)| near(feet + Vec3::Z * 28., *min, *max, 0.))
            {
                if let Some(player) = &mut level.player {
                    player.feet = *destination + Vec3::Z;
                    player.velocity = Vec3::ZERO;
                }
            }
            let exit = level
                .movers
                .level_exits
                .iter()
                .find(|(min, max, _)| near(feet + Vec3::Z * 28., *min, *max, 0.))
                .map(|(_, _, next)| next.split('$').next().unwrap_or(next).to_ascii_lowercase());
            if let Some(next) = exit.and_then(|next| maps.iter().position(|m| *m == next)) {
                pending = Some(next);
            }
        }
        if is_key_pressed(KeyCode::F2) {
            fullbright = !fullbright;
        }
        if is_key_pressed(KeyCode::F6) {
            // A hand-testing convenience; the full tool is `--extract`.
            let out = export_folder();
            let options = super::extract::Options {
                out: out.clone(),
                lighting: super::extract::Lighting::Original,
                anims: Vec::new(),
                scale: 0.0254,
            };
            match super::extract::run(&mut assets, "map", &maps[index], &options) {
                Ok(()) => status = format!("Exported to {}", out.display()),
                Err(error) => status = format!("Export failed: {error:#}"),
            }
            println!("{status}");
        }
        if is_key_pressed(KeyCode::Tab) {
            look.release();
            captured = false;
            pending = Some(choose_map(&maps, index).await);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            pending = Some((index + 1) % maps.len());
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            pending = Some((index + maps.len() - 1) % maps.len());
        }
        if let Some(next) = pending.take() {
            index = next;
            level = load_level(&mut assets, &maps[index])?;
            audio.load(&mut assets, &maps[index], &level.scene.map);
            camera = start(&level.scene);
            flying = level.player.is_none();
            clock = FixedClock::default();
        }
        // A cued scene camera takes over, unless the tester chose to fly free.
        let scene_view = if flying { None } else { level.world.view() };
        let (eye, facing, fov) = match scene_view {
            Some(v) => {
                let shown = Camera { position: v.position, yaw: v.yaw, pitch: v.pitch };
                (v.position, shown.forward(), v.fov.clamp(10., 150.))
            }
            None => (camera.position, camera.forward(), 75.),
        };
        // Script field of view is horizontal, as in the original games; macroquad's is vertical.
        let aspect = screen_width() / screen_height().max(1.);
        let fovy = if scene_view.is_some() {
            2. * ((fov.to_radians() * 0.5).tan() / aspect).atan()
        } else {
            fov.to_radians()
        };
        let view = Camera3D {
            position: eye,
            target: eye + facing,
            up: Vec3::Z,
            fovy,
            z_near: 2.,
            z_far: 60000.,
            ..Default::default()
        };
        clear_background(BLACK);
        set_camera(&view);
        let movers = &level.movers;
        let transforms = level.world.transforms(&|model| movers.slide(model));
        crate::lighting::select(Vec::new(), eye, &level.scene.world);
        crate::render_fx::begin_view(&view, time, &level.scene.atmosphere, fullbright);
        level.scene.draw(eye, time, fullbright, false, &transforms);
        level.scene.draw(eye, time, fullbright, true, &transforms);
        gl_use_default_material();
        for (from, to, _) in &level.world.tracers {
            draw_line_3d(*from, *to, Color::new(1., 0.8, 0.4, 1.));
        }
        set_default_camera();
        // Bars and fades go over the world, under the developer text.
        let bar = level.world.letterbox() * screen_height();
        if bar > 0. {
            draw_rectangle(0., 0., screen_width(), bar, BLACK);
            draw_rectangle(0., screen_height() - bar, screen_width(), bar, BLACK);
        }
        if let Some((amount, colour)) = level.world.fade().filter(|f| f.0 > 0.) {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(colour.x, colour.y, colour.z, amount));
        }
        draw_text(
            &format!(
                "{}  ({}/{})  {:.0} {:.0} {:.0}  {} fps  {}  health {:.0}   Tab maps  [ ] next  WASD move  Space jump  F use  V walk/fly  Shift walk or fast  Hold Return hurry  F2 fullbright  T material  F6 export",
                maps[index], index + 1, maps.len(), camera.position.x, camera.position.y, camera.position.z, get_fps(),
                if flying { "flying" } else { "walking" },
                level.world.player_health,
            ),
            12., 22., 20., WHITE,
        );
        if !status.is_empty() {
            draw_text(&status, 12., 46., 20., YELLOW);
        }
        subtitles.draw(level.world.time);
        frame += 1;
        if is_key_pressed(KeyCode::T) || args.frames.is_some_and(|limit| frame >= limit) {
            let dirs = probes(&camera);
            for (label, dir) in dirs {
                println!("{label}: {}", aimed(&level.scene, camera.position, dir));
            }
            // ARENAVM_PROBE="px py ..." names the material at window fractions 0..1.
            if let Ok(list) = std::env::var("ARENAVM_PROBE") {
                let v = list.split_whitespace().filter_map(|t| t.parse::<f32>().ok()).collect::<Vec<_>>();
                let f = camera.forward();
                let r = f.cross(Vec3::Z).normalize_or_zero();
                let u = r.cross(f);
                let half = (37.5f32).to_radians().tan();
                let aspect = screen_width() / screen_height();
                for pair in v.chunks_exact(2) {
                    let dir = (f + r * (pair[0] * 2. - 1.) * half * aspect + u * (1. - pair[1] * 2.) * half).normalize_or_zero();
                    println!("probe {} {}: {}", pair[0], pair[1], aimed(&level.scene, camera.position, dir));
                }
            }
        }
        if args.frames.is_some_and(|limit| frame >= limit) {
            if let Some(path) = &args.capture {
                crate::viewer::save_capture(path)?;
            }
            return Ok(());
        }
        next_frame().await;
    }
}

/// Directions for the material report: the view centre, and a few around it when capturing.
fn probes(camera: &Camera) -> Vec<(&'static str, Vec3)> {
    let f = camera.forward();
    let r = f.cross(Vec3::Z).normalize_or_zero();
    let u = r.cross(f);
    vec![
        ("centre", f),
        ("left", (f - r * 0.45).normalize_or_zero()),
        ("right", (f + r * 0.45).normalize_or_zero()),
        ("low", (f - u * 0.3).normalize_or_zero()),
        ("high", (f + u * 0.3).normalize_or_zero()),
    ]
}

/// The material of the nearest indexed surface along a ray. A developer tool: brute force.
fn aimed(scene: &Scene, from: Vec3, dir: Vec3) -> String {
    let map = &scene.map;
    let mut best = (f32::INFINITY, None);
    for (i, s) in map.surfaces.iter().enumerate() {
        if map.shaders[s.shader].flags & 0x80 != 0 {
            continue; // nodraw: collision or shadow casters nobody sees
        }
        let (v, ind) = map.triangulate(s);
        for t in ind.chunks_exact(3) {
            let (a, b, c) = (v[t[0] as usize].position, v[t[1] as usize].position, v[t[2] as usize].position);
            let (e1, e2) = (b - a, c - a);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-6 {
                continue;
            }
            let o = from - a;
            let u = o.dot(p) / det;
            let q = o.cross(e1);
            let w = dir.dot(q) / det;
            let d = e2.dot(q) / det;
            if u >= 0. && w >= 0. && u + w <= 1. && d > 0.5 && d < best.0 {
                best = (d, Some(i));
            }
        }
    }
    match best.1 {
        Some(i) => {
            let s = &map.surfaces[i];
            format!(
                "{} at {:.0}, surface {i}, lightmap {}, kind {}",
                map.shaders[s.shader].name, best.0, s.lightmap, s.kind
            )
        }
        None => "nothing".into(),
    }
}

/// Every map through the real GPU path. Reports each failure and carries on, so one bad map
/// does not hide the rest.
async fn sweep(assets: &mut Assets, folder: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let maps = super::maps(assets);
    let mut failed = Vec::new();
    for name in &maps {
        let mut level = match load_level(assets, name) {
            Ok(level) => level,
            Err(error) => {
                println!("FAIL {name}: {error:#}");
                failed.push(name.clone());
                continue;
            }
        };
        // Let the level script set the stage, as a player would see it.
        if let Some(vm) = &mut level.vm {
            for _ in 0..20 {
                crate::arena::script::step(vm, &mut level.world, assets, 0.05);
                level.world.tick(0.05, level.player.as_ref().map_or(Vec3::ZERO, |p| p.feet), false);
                level.world.events.clear();
            }
        }
        let movers = &level.movers;
        let transforms = level.world.transforms(&|model| movers.slide(model));
        let scene = &mut level.scene;
        let camera = start(scene);
        let target = camera.position + camera.forward();
        let view = Camera3D {
            position: camera.position,
            target,
            up: Vec3::Z,
            fovy: 75f32.to_radians(),
            z_near: 2.,
            z_far: 60000.,
            ..Default::default()
        };
        for _ in 0..3 {
            clear_background(BLACK);
            set_camera(&view);
            crate::lighting::select(Vec::new(), camera.position, &scene.world);
            crate::render_fx::begin_view(&view, 1., &scene.atmosphere, false);
            scene.draw(camera.position, 1., false, false, &transforms);
            scene.draw(camera.position, 1., false, true, &transforms);
            set_default_camera();
            next_frame().await;
        }
        clear_background(BLACK);
        set_camera(&view);
        crate::lighting::select(Vec::new(), camera.position, &scene.world);
        crate::render_fx::begin_view(&view, 1., &scene.atmosphere, false);
        scene.draw(camera.position, 1., false, false, &transforms);
        scene.draw(camera.position, 1., false, true, &transforms);
        set_default_camera();
        crate::viewer::save_capture(&folder.join(format!("{name}.png")))?;
        next_frame().await;
        println!("OK {name}");
    }
    println!("{} maps drawn, {} failed", maps.len() - failed.len(), failed.len());
    anyhow::ensure!(failed.is_empty(), "{} maps failed: {}", failed.len(), failed.join(", "));
    Ok(())
}

/// A plain list: arrows or wheel move, Enter or click opens. Typing narrows it by name.
async fn choose_map(maps: &[String], start: usize) -> usize {
    let mut selected = start;
    let mut filter = String::new();
    while get_char_pressed().is_some() {}
    loop {
        clear_background(Color::new(0.03, 0.04, 0.06, 1.));
        while let Some(c) = get_char_pressed() {
            if c.is_ascii_graphic() {
                filter.push(c.to_ascii_lowercase());
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            filter.pop();
        }
        let shown = maps
            .iter()
            .enumerate()
            .filter(|(_, n)| n.contains(&filter))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        let mut at = shown.iter().position(|&i| i == selected).unwrap_or(0) as i32;
        let wheel = mouse_wheel().1;
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::J) && filter.is_empty() || wheel < 0. {
            at += 1;
        }
        if is_key_pressed(KeyCode::Up) || wheel > 0. {
            at -= 1;
        }
        if !shown.is_empty() {
            at = at.clamp(0, shown.len() as i32 - 1);
            selected = shown[at as usize];
        }
        draw_text("ArenaVM: choose a map", 30., 44., 34., WHITE);
        draw_text(
            &format!("Up/Down or wheel, Enter to open, type to filter: {filter}"),
            30., 72., 20., GRAY,
        );
        let rows = ((screen_height() - 110.) / 24.).max(1.) as i32;
        let first = (at - rows / 2).clamp(0, (shown.len() as i32 - rows).max(0));
        for (row, &i) in shown.iter().skip(first as usize).take(rows as usize).enumerate() {
            let y = 104. + row as f32 * 24.;
            let hit = mouse_position().1 > y - 18. && mouse_position().1 <= y + 6.;
            if hit && is_mouse_button_pressed(MouseButton::Left) {
                return i;
            }
            let colour = if i == selected { YELLOW } else { LIGHTGRAY };
            draw_text(&maps[i], 42., y, 22., colour);
        }
        if is_key_pressed(KeyCode::Enter) && !shown.is_empty() {
            return selected;
        }
        next_frame().await;
    }
}

fn export_folder() -> std::path::PathBuf {
    std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Documents/ArenaVM Exports")
        .join(crate::games::active().slug)
}

/// With no window: stand a player on every map and let them settle. A player who falls for
/// seconds, or can't fit at the start, means the map's collision was not read correctly.
pub fn walk_check(assets: &mut Assets) -> Result<()> {
    use crate::bsp::Bsp;
    let names = super::maps(assets);
    let (mut good, mut problems) = (0, Vec::new());
    let (mut doors_tested, mut doors_good) = (0, 0);
    for name in &names {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let mut world = crate::collision::World::from_bsp(&map)?;
        let movers = Movers::load(&map)?;
        let mut colliders = World::new(&map).colliders();
        colliders.extend(movers.colliders());
        world.set_dynamic(colliders);
        let starts = map.entities.iter().filter(|e| e.get("classname").is_some_and(|c| {
            c == "info_player_start" || c == "info_player_deathmatch"
        })).count();
        let (eye, _) = map.spawn();
        let Some(mut player) = Player::spawn(&world, eye) else {
            problems.push(format!("{name}: no room to stand at {eye:.0} ({starts} starts)"));
            continue;
        };
        let mut clock = FixedClock::default();
        for _ in 0..240 {
            clock.advance(1. / 60., &world, &mut player, Controls::default());
        }
        let start_feet = player.feet;
        if !player.grounded {
            problems.push(format!("{name}: still in the air after 4 s at {:.0}", player.feet));
            continue;
        }
        // A short walk must move them, and the ground must hold.
        for _ in 0..120 {
            let wish = vec2(1., 0.);
            clock.advance(1. / 60., &world, &mut player, Controls { wish, ..Default::default() });
        }
        // Walking off a real ledge is fine: they land. Falling out of the map is not.
        for _ in 0..600 {
            clock.advance(1. / 60., &world, &mut player, Controls::default());
        }
        if !player.grounded && !player.swimming {
            problems.push(format!(
                "{name}: left the map walking: start {:.0}, now {:.0}",
                start_feet, player.feet
            ));
            continue;
        }
        // An open door must stop blocking the doorway, and a closed one must block it.
        for door in movers.doors.iter().filter(|d| d.travel > 16.) {
            let center = (door.min + door.max) * 0.5;
            doors_tested += 1;
            let closed = door.collider.touches(center, center, PLAYER_HALF * 0.25);
            let open = door.collider.translated(door.direction * door.travel).touches(center, center, PLAYER_HALF * 0.25);
            if closed && !open {
                doors_good += 1;
            }
        }
        good += 1;
    }
    println!("{doors_good} of {doors_tested} doors block when closed and clear when open");
    println!("{good} of {} maps: player stands and walks", names.len());
    for problem in &problems {
        println!("  {problem}");
    }
    Ok(())
}
