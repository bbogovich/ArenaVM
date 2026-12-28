//! Free-flight map viewer: Phase 1's test tool, and later the game's fly mode.
use super::movers::{near, Movers};
use super::script::vm::Vm;
use super::script::world::{Event, Push, World};
use super::Args;
use crate::assets::Assets;
use crate::collision::{player_slice, PLAYER_CENTER, PLAYER_HALF};
use crate::movement::{Controls, FixedClock, Player};
use crate::render::Scene;
use anyhow::{Context, Result};
use macroquad::prelude::*;

pub fn config() -> macroquad::conf::Conf {
    let mut conf = crate::platform::config();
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

fn start(level: &Level) -> Camera {
    let (position, yaw) = level.arrival;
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
    /// Where the player arrived: eye position and facing.
    arrival: (Vec3, f32),
}

fn apply_collision(level: &mut Level) {
    let mut colliders = level.world.colliders();
    colliders.extend(level.movers.colliders(|model| level.world.door(model).is_none_or(|e| e.solid && !e.removed)));
    level.scene.world.set_dynamic(colliders);
    level.scene.world.set_obstacles(level.world.obstacles());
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
                    all.extend(super::actors::parse_dialogue(&super::ui::game_text(&bytes)));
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
    fn clear(&mut self) {
        self.shown.clear();
    }
    fn draw(&mut self, now: f32) {
        self.shown.retain(|s| s.1 > now);
        let limit = screen_width() * 0.8;
        let mut rows = Vec::new();
        for (text, _) in &self.shown {
            let mut row = String::new();
            for word in text.split_whitespace() {
                let longer = if row.is_empty() { word.to_owned() } else { format!("{row} {word}") };
                if measure_text(&longer, None, 24, 1.).width > limit && !row.is_empty() {
                    rows.push(std::mem::take(&mut row));
                    row = word.to_owned();
                } else {
                    row = longer;
                }
            }
            rows.push(row);
        }
        // Above the status panels, which take the bottom of the screen.
        let mut y = screen_height() * (1. - 72. / 480.) - 28. * rows.len() as f32;
        for row in &rows {
            let width = measure_text(row, None, 24, 1.).width;
            let x = (screen_width() - width) * 0.5;
            draw_text(row, x + 1., y + 1., 24., BLACK);
            draw_text(row, x, y, 24., WHITE);
            y += 28.;
        }
    }
}

/// Characters who appeared since last time get their surfaces in the scene.
fn dress_new_bodies(level: &mut Level, assets: &mut Assets) {
    for id in std::mem::take(&mut level.world.new_bodies) {
        let Some(rig) = level.world.ents[id].actor.as_ref().map(|a| a.rig.clone()) else { continue };
        let handles = level.scene.add_live(assets, id, &rig);
        if level.world.ents[id].class == "viewmodel" {
            level.scene.set_overlay(id);
        }
        if let Some(actor) = &mut level.world.ents[id].actor {
            actor.live = handles;
        }
    }    for id in std::mem::take(&mut level.world.new_props) {
        let e = &level.world.ents[id];
        let Some(path) = e.key("model").map(str::to_owned) else { continue };
        let scale = e.key("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.).unwrap_or(1.);
        let (origin, rotation) = (e.start_origin, e.rotation);
        let Some(placement) = crate::decorations::Placement::spawned(assets, &path, id, origin, rotation, scale) else { continue };
        level.scene.add_prop(assets, &placement);
    }
}

/// Show the level's loading screen for a frame, while it loads.
async fn show_loading(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, map: &str) {
    if let Some(screen) = ui.loading_screen(assets, map) {
        clear_background(BLACK);
        ui.draw_screen(assets, &screen);
        next_frame().await;
    }
}

/// Load a level for the player to arrive in. `name` may end in `$spot`, the player start to
/// arrive at.
/// Seed the random numbers afresh, for scripts and all else. The original does so at each level's
/// start, with a number its engine passes in (gamex86.dll `InitGame`, `0x10209986`); that the number
/// comes from the clock, and that loading a saved game counts as a start, are assumed.
/// `ARENAVM_SEED=<number>` gives the same one each time, for checks.
fn seed_random(level: &mut Level) {
    let given = std::env::var("ARENAVM_SEED").ok().and_then(|s| s.trim().parse::<u32>().ok());
    let clock = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_nanos() as u32);
    let seed = given.unwrap_or_else(clock);
    macroquad::rand::srand(seed.into());
    if let Some(vm) = &mut level.vm {
        vm.seed(seed);
    }
}

fn load_level(assets: &mut Assets, name: &str) -> Result<Level> {
    let (name, spot) = name.split_once('$').unwrap_or((name, ""));
    let scene = load(assets, name)?;
    let movers = Movers::load(&scene.map)?;
    let (mut world, vm) = crate::arena::script::start_level(assets, &scene.map, name);
    world.areas = crate::arena::script::noise::Areas::new(&scene.map, movers.doors.iter().map(|d| (d.min, d.max)));
    let arrival = world.arrive(spot).unwrap_or_else(|| scene.map.spawn());
    let mut level = Level { scene, movers, world, vm, player: None, arrival };
    apply_collision(&mut level);
    let (eye, _) = arrival;
    level.player = Player::spawn(&level.scene.world, eye);
    seed_random(&mut level);
    dress_new_bodies(&mut level, assets);
    // Stood up for the first picture, but with no thoughts yet: the level's script says who is a
    // friend and whose AI is off in its first step, which is still to come.
    let held = std::mem::replace(&mut level.world.ai_held, true);
    crate::arena::script::acting::tick(&mut level.world, assets, Some(&level.scene.world), eye, 0.);
    level.world.ai_held = held;
    Ok(level)
}

pub async fn run(mut assets: Assets, args: Args) -> Result<()> {
    if let Some(folder) = &args.sweep {
        return sweep(&mut assets, folder).await;
    }
    crate::arena::crash::install();
    // `ARENAVM_CRASH_AT=<seconds>` panics then, to check the crash report.
    let crash_at = std::env::var("ARENAVM_CRASH_AT").ok().and_then(|s| s.trim().parse::<f32>().ok());
    let mut kept_at = f32::NEG_INFINITY;
    let maps = super::maps(&assets);
    anyhow::ensure!(!maps.is_empty(), "No maps in the game data");
    let chosen = args
        .map
        .as_ref()
        .map(|m| m.split('$').next().unwrap_or(m))
        .map(|m| maps.iter().position(|n| n == m).with_context(|| format!("No map named {m}")))
        .transpose()?;
    // `--map name$spot` arrives at a named player start, as a level change can.
    let mut arrive_at = args.map.as_ref().and_then(|m| m.split_once('$')).map(|(_, s)| s.to_owned()).unwrap_or_default();
    let mut ui = crate::arena::ui::Ui::load(&mut assets);
    let mut audio = crate::audio::Audio::new(args.no_audio || args.frames.is_some(), None);
    let mut start_save = None;
    // `ARENAVM_LOAD=<save>` starts from a saved game (`auto`, `quick`, a slot), for checks.
    let loaded = std::env::var("ARENAVM_LOAD").ok().and_then(|name| load_save(&maps, name.trim()));
    let mut index = match chosen {
        _ if loaded.is_some() => {
            let (index, save) = loaded.expect("checked");
            start_save = Some(save);
            index
        }
        Some(index) => index,
        None if args.frames.is_some() => 0,
        None => match main_menu(&mut ui, &mut assets, &audio, &maps).await {
            MenuChoice::Quit => return Ok(()),
            MenuChoice::Map(index) => index,
            MenuChoice::Load(name) => match load_save(&maps, &name) {
                Some((index, save)) => {
                    start_save = Some(save);
                    index
                }
                None => 0,
            },
        },
    };
    let first = std::mem::take(&mut arrive_at);
    show_loading(&mut ui, &mut assets, &maps[index]).await;
    let mut level = load_level(&mut assets, &if first.is_empty() { maps[index].clone() } else { format!("{}${first}", maps[index]) })?;
    audio.load(&mut assets, &maps[index], &level.scene.map);
    let mut camera = start(&level);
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
    // Levels left by a level change, kept to come back to (see `keep_level`), and whether the
    // change pending is one.
    let mut kept: std::collections::BTreeMap<String, crate::arena::script::savestate::Save> = Default::default();
    let mut keep_left = false;
    // A drive's `save` step, taken where saves are made.
    let mut drive_save: Option<String> = None;
    let mut status = String::new();
    let mut subtitles = Subtitles::default();
    let mut last_voice = (String::new(), -1f32);
    let mut carry: Option<Carry> = None;
    let mut dead_since: Option<f32> = None;
    let mut last_save = String::new();
    let mut notice: Option<(String, f32)> = None;
    let mut developer = false;
    // Frame time in milliseconds, smoothed, for the overlay and the dump.
    let mut frame_ms = 0f32;
    // ARENAVM_TRACE_FRAME: print each frame's time split into simulation, world drawing and the
    // interface, with what the world pass drew.
    let trace_frame = std::env::var_os("ARENAVM_TRACE_FRAME").is_some();
    let prefs = crate::preferences::Preferences::default();
    let mut input = crate::input::Input::default();
    let mut had_pad = false;
    let mut was_open = false;
    let mut crouched = false;
    let mut eye_drop = 0f32;
    let mut ladder_release = 0f32;
    // Sounds the player's own body makes, from the definition of the model the script gave them.
    let mut voice = PlayerVoice::default();
    ui.huds.push("healthhud".into());
    let mut script_huds: Vec<String> = Vec::new();
    // For checks with no hands on the controls: start with a weapon, hold the trigger, open a menu.
    // ARENAVM_GIVE takes several weapons separated by commas; ARENAVM_SWITCH=<seconds> changes
    // to the next one at that time of play.
    if let Ok(paths) = std::env::var("ARENAVM_GIVE") {
        for path in paths.split(',') {
            crate::arena::script::arsenal::give_weapon(&mut level.world, &mut assets, path.trim());
        }
        level.world.arsenal.current = Some(0);
    }
    // ARENAVM_GOD: the player takes no harm, so a check can keep firing.
    let god = std::env::var_os("ARENAVM_GOD").is_some();
    let trace_sound = std::env::var_os("ARENAVM_TRACE_SOUND").is_some();
    let mut switch_at = std::env::var("ARENAVM_SWITCH").ok().and_then(|s| s.trim().parse::<f32>().ok());
    // ARENAVM_FIRE=2 holds the alternate fire instead.
    let hold_fire = std::env::var("ARENAVM_FIRE").ok().map(|v| if v.trim() == "2" { 1 } else { 0 });
    // ARENAVM_FIRE_AT=<seconds>: hold it only from that time of play.
    let fire_at = std::env::var("ARENAVM_FIRE_AT").ok().and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.);
    // ARENAVM_NIGHTVISION=<seconds>: switch night vision on at that time of play.
    let mut night_vision_at = std::env::var("ARENAVM_NIGHTVISION").ok().and_then(|s| s.trim().parse::<f32>().ok());
    // ARENAVM_AIM: turn to face the nearest enemy or target, as a steady hand would.
    let auto_aim = std::env::var_os("ARENAVM_AIM").is_some();
    // ARENAVM_PUZZLES=1 or 0: play the tricorder's puzzles, or solve them by holding Use, whatever
    // the setting says. A drive holds, unless told to play.
    let play_puzzles = std::env::var("ARENAVM_PUZZLES").ok().map(|v| v != "0").or_else(|| std::env::var_os("ARENAVM_DRIVE").map(|_| false));
    // Looping sounds' names, kept for the life of the program as the audio's loops want them.
    let mut loop_names = std::collections::HashMap::<String, &'static str>::new();
    // The loops playing last frame, for ARENAVM_TRACE_SOUND.
    let mut looping: Vec<(usize, &'static str)> = Vec::new();
    // ARENAVM_WALK="seconds [turn]": hold forward from then, turning so many degrees a second.
    let walk_hook = std::env::var("ARENAVM_WALK").ok().map(|s| s.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>());
    let mut use_at = std::env::var("ARENAVM_USE").ok().and_then(|s| s.trim().parse::<f32>().ok());
    // ARENAVM_LOOK=<targetname>: keep the view on that entity's face; ARENAVM_FOV=<degrees>
    // narrows the view to zoom in. ARENAVM_CAPTURE_EVERY=<frames> saves a capture that often.
    let look_at = std::env::var("ARENAVM_LOOK").ok();
    // ARENAVM_CHOICE=<n>[,<n>…]: answer conversation choices with option n, counting from 1: the first
    // with the first number and so on, and the rest with the last.
    let mut choices = super::script::choices();
    let view_fov = std::env::var("ARENAVM_FOV").ok().and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(75.);
    let capture_every = std::env::var("ARENAVM_CAPTURE_EVERY").ok().and_then(|s| s.trim().parse::<usize>().ok()).filter(|n| *n > 0);
    // ARENAVM_TRACE_FEET: print where the player stands every frame.
    let trace_feet = std::env::var_os("ARENAVM_TRACE_FEET").is_some();
    // ARENAVM_TRACE_ACTORS=<seconds>: print every character near the player that often (what
    // `acting::report` says: place, clip, state and behaviour).
    let trace_actors = std::env::var("ARENAVM_TRACE_ACTORS").ok().and_then(|s| s.trim().parse::<f32>().ok());
    let mut traced_actors_at = f32::MIN;
    // ARENAVM_TRACE_THINGS=<start of a name>: print where everything so named is, ten times a second.
    let trace_things = std::env::var("ARENAVM_TRACE_THINGS").ok().map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
    let mut traced_things_at = f32::MIN;
    // "seconds x y z", repeated: put the player places at set times, to look at later stages.
    let mut teleports = std::env::var("ARENAVM_TELEPORT").ok().map_or_else(Vec::new, |t| {
        let v = t.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>();
        v.chunks_exact(4).rev().map(|c| (c[0], vec3(c[1], c[2], c[3]))).collect::<Vec<_>>()
    });
    // ARENAVM_PRESS="seconds command [hold], ...": press a bound command (`+aim`, `+leanleft`,
    // `+holster`, `pause`) at that many seconds of the run, held for so long.
    let mut hooks = Presses::from_env();
    // The game paused by the pause command, and how far the player leans (-1 left to 1 right).
    let mut game_paused = false;
    let mut lean = 0f32;
    // The player's field of view, narrowed by a weapon's zoom, vertical in radians.
    let mut player_fovy = view_fov.to_radians();
    // ARENAVM_DRIVE: play the level through these steps, as a player would (see drive.rs).
    let mut drive = super::drive::Drive::from_env();
    let mut drive_done_at: Option<f32> = None;
    if let Ok(menu) = std::env::var("ARENAVM_MENU") {
        ui.push(&mut assets, &menu);
    }
    if let Some(save) = start_save.take() {
        restore(&mut level, &mut assets, &save, &mut camera);
        kept.clone_from(&save.kept);
    }
    let mut paced = None;
    loop {
        let frame_start = std::time::Instant::now();
        // Macroquad times frames by the wall clock, which can step back (a clock correction), so
        // a frame can come out negative; it is taken as no time, or every rate built on it (turns,
        // leaning, zoom) would clamp with its bounds crossed.
        let real_dt = get_frame_time().clamp(0., 0.1);
        let raw_ms = get_frame_time().max(0.) * 1000.;
        frame_ms = if frame_ms == 0. { raw_ms } else { frame_ms * 0.9 + raw_ms * 0.1 };
        input.update(&prefs, crate::platform::window_focused());
        if input.connected() != had_pad {
            had_pad = input.connected();
            notice = Some((if had_pad { "Controller connected" } else { "Controller disconnected" }.to_owned(), level.world.time + 3.));
        }
        // Screens the player opens pause the game. Ones the level's script shows, as the credits'
        // pages, don't, or the script that shows the next one would never run.
        hooks.advance(real_dt);
        // The pause command stops the game where it is until pressed again, with the HUD's pause
        // sign; it isn't taken while a menu is open.
        if !ui.open() && (ui.bindings.pressed(&input, "pause") || hooks.pressed("pause")) {
            game_paused = !game_paused;
        }
        ui.huds.retain(|h| h != "pausehud");
        if game_paused {
            ui.huds.push("pausehud".into());
        }
        let paused = game_paused || ui.stack.iter().any(|m| m.name != "levelexit" && !ui.scripted.contains(&m.name));
        let pointer = ui.stack.iter().any(|m| m.name != "levelexit");
        // Slow motion (`time_scale`) slows everything, the player too.
        let dt = if paused { 0. } else { real_dt * level.world.time_scale.unwrap_or(1.) };
        time += dt;
        // Choosing a key on the controls screen takes every press until it's chosen.
        let grabbing = ui.capture(&input);
        let back = !grabbing && (is_key_pressed(KeyCode::Escape) || input.pad_pressed("Start"));
        if (back || (!grabbing && ui.open() && input.pad_pressed("B"))) && args.frames.is_none() {
            if ui.open() {
                if !ui.stack.last().is_some_and(|m| m.no_escape) {
                    ui.stack.pop();
                    ui.clear_focus();
                }
            } else if level.world.skip_scene() {
                // Esc in a scene that can be skipped skips it (assumed: the original's key isn't
                // in the data).
            } else if !ui.push(&mut assets, "ingame_singleplayer") {
                captured = !captured;
            }
            look.release();
        }
        if ui.open() && !grabbing {
            menu_pad(&mut ui, &input);
        }
        // The button that closed a menu shouldn't also act in the game.
        if was_open && !ui.open() {
            input.suppress();
        }
        was_open = ui.open();
        if !pointer && args.frames.is_none() {
            captured = true;
        } else if pointer {
            captured = false;
        }
        // The game's own settings: Invert Mouse (or ArenaVM's Invert Look) turns looking up and
        // down around for the mouse and the right stick alike; 5 is the game's usual sensitivity.
        let invert = ui.settings.on("m_invert_pitch");
        look.inverted = invert;
        look.sensitivity = (ui.settings.number("sensitivity") / 5.).max(0.05);
        let held_view = (camera.yaw, camera.pitch);
        look.update(captured, &mut camera.yaw, &mut camera.pitch);
        if game_paused {
            (camera.yaw, camera.pitch) = held_view;
        }
        if !paused {
            // Radians a second at full stick; the player's sensitivity scales it.
            let turn = input.look(&prefs) * dt * vec2(1., if invert { -1. } else { 1. });
            camera.yaw -= turn.x * PAD_YAW;
            camera.pitch = (camera.pitch + turn.y * PAD_PITCH).clamp(-1.5, 1.5);
            // Turning and looking from the keyboard, at the stick's full speed.
            camera.yaw -= ui.bindings.axis(&input, "+right", "+left") * PAD_YAW * dt;
            if let Some([at, turn, ..]) = walk_hook.as_deref().filter(|w| w.len() > 1) {
                if level.world.time >= *at {
                    camera.yaw += turn.to_radians() * dt;
                }
            }
            camera.pitch = (camera.pitch + ui.bindings.axis(&input, "+lookup", "+lookdown") * PAD_PITCH * dt).clamp(-1.5, 1.5);
            if ui.bindings.pressed(&input, "centerview") {
                camera.pitch = 0.;
            }
        }
        let driven = match drive.as_mut().filter(|_| !paused) {
            Some(drive) => {
                let seen = super::drive::Seen {
                    map: &maps[index],
                    eye: camera.position,
                    feet: level.player.as_ref().filter(|_| !flying).map(|p| p.feet),
                    grounded: level.player.as_ref().is_some_and(|p| p.grounded),
                    speed: level.player.as_ref().map_or(Vec2::ZERO, |p| p.velocity.truncate()),
                    frozen: level.world.frozen || level.world.arsenal.immobile || level.world.view().is_some(),
                    world: &level.world,
                    solid: Some(&level.scene.world),
                };
                let driven = drive.tick(dt, &seen);
                if let Some((yaw, pitch)) = driven.face {
                    camera.yaw = yaw;
                    camera.pitch = pitch;
                }
                if driven.skip {
                    level.world.skip_scene();
                }
                if driven.save.is_some() {
                    drive_save.clone_from(&driven.save);
                }
                if let Some(name) = &driven.thread {
                    level.world.start_thread_public(name, None);
                }
                if let Some(name) = &driven.press {
                    println!("press {name}: {}", if ui.press_named(name) { "done" } else { "no such button" });
                }
                if let (Some(to), Some(player)) = (driven.teleport, &mut level.player) {
                    player.feet = to;
                    player.velocity = Vec3::ZERO;
                }
                if let Some(slot) = driven.weapon.filter(|s| *s < level.world.arsenal.weapons.len()) {
                    level.world.arsenal.choose(slot);
                }
                if drive.finished() && drive_done_at.is_none() {
                    drive_done_at = Some(time);
                }
                driven
            }
            None => super::drive::Controls::default(),
        };
        macroquad::input::show_mouse(!captured);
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
        } else if let (Some(player), false) = (&mut level.player, paused) {
            let flat = vec2(camera.yaw.cos(), camera.yaw.sin());
            let side = vec2(flat.y, -flat.x);
            let before = player.feet;
            let (was_grounded, jumps, landings) = (player.grounded, player.jumps, player.landings);
            // A scene holds the player still by leaving out every movement input.
            let frozen = level.world.frozen || level.world.arsenal.immobile || level.world.player_health <= 0. || !ui.played.is_empty();
            let wish = if frozen {
                Vec2::ZERO
            } else {
                let stick = input.movement();
                let walking = walk_hook.as_ref().and_then(|w| w.first()).is_some_and(|t| level.world.time >= *t);
                let keys = flat * (ui.bindings.axis(&input, "+forward", "+back") + if walking { 1. } else { 0. }) + side * ui.bindings.axis(&input, "+moveright", "+moveleft");
                keys + flat * stick.y + side * stick.x + driven.wish
            };
            // Crouch: legs come up under the body in the air, knees bend on the ground. Rising
            // again waits for headroom.
            let profile = crate::games::active();
            let ducking = !frozen && (ui.bindings.held(&input, "+movedown") || driven.crouch);
            let solid = &level.scene.world;
            if ducking && !crouched {
                crouched = profile.crouched_body < profile.body;
                if crouched && !player.grounded {
                    let lift = Vec3::Z * (profile.body - profile.crouched_body);
                    if solid.room_for(player.feet + lift, profile.crouched_body) {
                        player.feet += lift;
                    }
                }
            } else if !ducking && crouched {
                let feet = if player.grounded { player.feet } else { player.feet - Vec3::Z * (profile.body - profile.crouched_body) };
                if solid.room_for(feet, profile.body) {
                    crouched = false;
                    player.feet = feet;
                }
            }
            solid.set_body_height(if crouched { profile.crouched_body } else { profile.body });
            // Against a ladder, pushing forward climbs the way the player is looking.
            let height = if crouched { profile.crouched_body } else { profile.body };
            // Letting go holds the player where they are; jumping lets go of the ladder for a moment.
            let push = input.movement().y + ui.bindings.axis(&input, "+forward", "+back") + driven.wish.dot(flat);
            let jumping = ui.bindings.pressed(&input, "+moveup") || driven.jump;
            if jumping && player.ladder.is_some() {
                ladder_release = 0.4;
                player.velocity = (-flat * 120.).extend(80.);
            }
            ladder_release = (ladder_release - dt).max(0.);
            player.ladder = if !frozen && ladder_release <= 0. && level.world.on_ladder(player.feet, height) {
                let up = if camera.pitch > -0.35 { push.signum() } else { -push.signum() };
                Some(if push.abs() > 0.2 { up * LADDER_SPEED } else { 0. })
            } else {
                None
            };
            // In a turret the player doesn't walk; Use gets out unless the script locked it.
            let wish = if level.world.vehicle.is_some() { Vec2::ZERO } else { wish };
            if level.world.vehicle.as_ref().is_some_and(|v| !v.locked) && ui.bindings.pressed(&input, "+use") {
                level.world.leave_vehicle();
            }
            // Which way the player is walking, for pushing characters aside.
            level.world.player_push = wish.clamp_length_max(1.);
            let controls = Controls {
                wish,
                jump: !frozen && jumping,
                // Always Run (the game's `cl_run`, on unless changed) makes Shift walk; off, Shift runs.
                run: ui.settings.on("cl_run") != ui.bindings.held(&input, "+speed") && !crouched,
                swim: forward * ui.bindings.axis(&input, "+forward", "+back") + right * ui.bindings.axis(&input, "+moveright", "+moveleft") + driven.wish.extend(0.),
                rise: ui.bindings.axis(&input, "+moveup", "+movedown") + f32::from(driven.jump),
                use_pressed: ui.bindings.pressed(&input, "+use"),
            };
            player.gravity = level.world.gravity;
            // A push trigger throws the player toward its target, or carries them along.
            match level.world.push_at(player.feet, height, super::script::world::PLAYERS) {
                Some(Push::Throw(v)) if level.world.vehicle.is_none() => player.knockback(v - player.velocity),
                Some(Push::Blow(v)) if level.world.vehicle.is_none() => {
                    let along = v.normalize_or_zero();
                    let short = v.length() - player.velocity.dot(along);
                    // Added to how they move, not instead of it, so walking still steers.
                    if short > 0. {
                        player.velocity += along * short;
                    }
                }
                _ => {}
            }
            player.drawn = false;
            if level.world.vehicle.is_none() {
                let paths = level.world.gravity_paths(|at| level.scene.world.liquid_at(at) & 0x20 != 0);
                player.drawn_along(&level.scene.world, &paths, dt);
            }
            clock.advance(dt as f64, &level.scene.world, player, controls);
            // In a turret the player stands where it is, looking out from its origin.
            if let Some(origin) = level.world.vehicle.as_ref().and_then(|v| level.world.ents.get(v.ent)).map(|e| e.origin) {
                player.feet = origin - Vec3::Z * crate::games::active().eye;
                player.velocity = Vec3::ZERO;
            }
            if player.landings != landings && !frozen {
                if let Some(&(_, damage)) = profile.hard_landing.iter().find(|(speed, _)| player.landing_speed > *speed) {
                    let me = level.world.player;
                    level.world.hurt_at(me, damage, None, "falling", None);
                    voice.say(&mut assets, &mut level.world, "sndland", player.feet);
                }
            }
            audio.movement(
                (player.feet - before).truncate().length(),
                player.grounded && was_grounded,
                player.jumps != jumps,
                player.landings != landings,
            );
            // The view comes down with the body, over a moment rather than a jump.
            let wanted = if crouched { profile.eye - profile.crouched_eye } else { 0. };
            eye_drop += (wanted - eye_drop) * (dt * 12.).min(1.);
            camera.position = player.feet + Vec3::Z * (profile.eye - eye_drop);
        }
        // Leaning: the eye moves to the side and the view rolls with it, over a moment, as far as
        // the walls let it. Neither distance nor angle is in the data (assumed).
        let leaning = if flying || paused || level.world.frozen || level.world.view().is_some() {
            0.
        } else {
            (ui.bindings.held(&input, "+leanright") || hooks.held("+leanright")) as i32 as f32
                - (ui.bindings.held(&input, "+leanleft") || hooks.held("+leanleft")) as i32 as f32
        };
        let step = dt / LEAN_TIME;
        lean += (leaning - lean).clamp(-step, step);
        let lean_offset = if lean != 0. && level.player.is_some() {
            let side = camera.forward().cross(Vec3::Z).normalize_or_zero() * lean * LEAN_DISTANCE;
            let reach = level.scene.world.shot_sweep(camera.position, camera.position + side, Vec3::splat(4.)).fraction;
            side * reach
        } else {
            Vec3::ZERO
        };
        let lean_roll = lean * LEAN_ANGLE.to_radians();
        // Holding Return hurries a scene along: it runs the script and the world faster.
        let speed = if is_key_down(KeyCode::Enter) && developer { 8. } else { 1. };
        let world_dt = dt * speed;
        level.world.arsenal.flash = (level.world.arsenal.flash - dt).max(0.);
        let feet = level.player.as_ref().map_or(camera.position, |p| p.feet);
        // ARENAVM_USE="seconds": press Use once at that time, for checks with no hands on the keys.
        let scripted_use = use_at.is_some_and(|at| level.world.time >= at);
        if scripted_use {
            use_at = None;
        }
        let using = !paused && (ui.bindings.pressed(&input, "+use") || scripted_use || driven.use_pressed);
        if trace_actors.is_some_and(|every| level.world.time - traced_actors_at >= every) {
            traced_actors_at = level.world.time;
            println!("actors {:.2} player {:.0}", level.world.time, feet);
            for line in crate::arena::script::acting::report(&level.world, feet) {
                println!("actor {:.2} {line}", level.world.time);
            }
        }
        if let Some(start) = trace_things.as_ref().filter(|_| level.world.time < traced_things_at || level.world.time - traced_things_at >= 0.1) {
            traced_things_at = level.world.time;
            for e in level.world.ents.iter().filter(|e| !e.removed && e.name.starts_with(start.as_str())) {
                let facing = (e.rotation * Vec3::X).truncate().to_angle().to_degrees();
                println!("thing {:.2} {} {:.0} {:.0} {:.0} facing {facing:.0}{}", level.world.time, e.name, e.origin.x, e.origin.y, e.origin.z, if e.hidden { " hidden" } else { "" });
            }
        }
        if trace_feet {
            if let Some(p) = &level.player {
                let held = if level.world.frozen { " frozen" } else if level.world.arsenal.immobile { " immobile" } else { "" };
                println!("feet {:.2} {:.1} {:.1} {:.1} vz {:.0} {}{held}", level.world.time, p.feet.x, p.feet.y, p.feet.z, p.velocity.z, if p.grounded { "ground" } else { "air" });
            }
        }
        let holding = !paused && (ui.bindings.held(&input, "+use") || driven.use_held);
        level.world.set_skill(ui.settings.number("skill"));
        level.world.plays_puzzles = play_puzzles.unwrap_or_else(|| ui.settings.on("arenavm_puzzles"));
        level.world.player_grounded = !flying && level.player.as_ref().is_some_and(|p| p.grounded);
        level.world.player_look = camera.forward();
        // The tricorder's scan: what it is on solves puzzles held long enough, and shows captions.
        level.world.scanned = if paused { None } else { crate::arena::script::arsenal::scan_target(&level.world, Some(&level.scene.world)) };
        let scanned = level.world.scanned;
        level.world.tick_puzzle(world_dt, feet, using, holding, scanned);
        if !paused {
            crate::arena::script::arsenal::work_puzzle(&mut level.world, &mut assets, Some(&level.scene.world), holding);
        }
        super::script::arsenal::tick_dispensers(&mut level.world, using, holding, world_dt);
        if let Some(&(at, to)) = teleports.last() {
            if level.world.time >= at {
                teleports.pop();
                if let Some(player) = &mut level.player {
                    player.feet = to;
                    player.velocity = Vec3::ZERO;
                }
            }
        }
        let view_position = level.world.view();
        let in_sights = level.world.aim_point(Some(&level.scene.world), camera.position, 4096.).filter(|_| auto_aim && !driven.holds_view);
        if let Some(at) = in_sights {
            let to = at - camera.position;
            camera.yaw = to.y.atan2(to.x);
            camera.pitch = to.z.atan2(to.truncate().length());
        }
        if let Some(at) = look_at.as_deref().and_then(|n| level.world.origin_of(n)) {
            let to = at + Vec3::Z * crate::games::active().eye - camera.position;
            camera.yaw = to.y.atan2(to.x);
            camera.pitch = to.z.atan2(to.truncate().length());
        }
        // In a turret the view turns only as far as it does.
        // and its model turns with it.
        if let Some(vehicle) = &level.world.vehicle {
            (camera.yaw, camera.pitch) = vehicle.clamp_view(camera.yaw, camera.pitch);
            let ent = vehicle.ent;
            if let Some(e) = level.world.ents.get_mut(ent) {
                e.rotation = crate::arena::script::vehicle::Vehicle::turned(camera.yaw, camera.pitch);
            }
        }
        level.world.arsenal.eye = camera.position + lean_offset;
        // Earthquakes shake what the player sees and the hands with it, not where they aim. A flying
        // camera is no one's eyes.
        let shake = if flying { Vec3::ZERO } else { level.world.view_shake(feet) } * (std::f32::consts::PI / 180.);
        level.world.arsenal.forward = camera.forward();
        level.world.arsenal.rotation = Quat::from_rotation_z(camera.yaw + shake.y) * Quat::from_rotation_y(-camera.pitch + shake.x) * Quat::from_rotation_x(lean_roll + shake.z);
        // Played through a cued camera, the player still fights and is drawn in their model.
        let played = level.world.played_through_camera() && !flying;
        let velocity = level.player.as_ref().map_or(Vec3::ZERO, |p| p.velocity);
        crate::arena::script::acting::tick_player_body(&mut level.world, &mut assets, played, camera.yaw, velocity);
        let fighting = (view_position.is_none() || played) && !flying && !paused && level.world.player_health > 0.;
        let hold_fire = hold_fire.filter(|_| level.world.time >= fire_at);
        // A drive aiming with ARENAVM_AIM pulls the trigger only with something in its sights, as
        // a player saving ammunition would.
        let driven_fire = driven.fire.filter(|_| !auto_aim || driven.fire_blind || in_sights.is_some());
        // It lets go of a charged shot as soon as it is drawn, as a tap would, or it would never leave.
        let driven_fire = driven_fire.filter(|_| level.world.arsenal.charging.is_none());
        // In scenes too, where a battle may go on round the player.
        if god && level.world.player_health > 0. {
            level.world.player_health = 100.;
        }
        if fighting {
            if !ui.played.is_empty() {
                // The clicks are the puzzle's.
            } else if ui.bindings.held(&input, "+attackleft") || hold_fire == Some(0) || driven_fire == Some(0) {
                crate::arena::script::arsenal::pull_trigger(&mut level.world, &mut assets, Some(&level.scene.world), 0);
            } else if ui.bindings.held(&input, "+attackright") || hold_fire == Some(1) || driven_fire == Some(1) {
                crate::arena::script::arsenal::pull_trigger(&mut level.world, &mut assets, Some(&level.scene.world), 1);
            }
            if switch_at.is_some_and(|t| level.world.time >= t) {
                switch_at = None;
                level.world.arsenal.cycle(1);
            }
            if ui.bindings.pressed(&input, "nextinv") {
                level.world.player_switch_weapon(1, None);
            }
            if ui.bindings.pressed(&input, "previnv") {
                level.world.player_switch_weapon(-1, None);
            }
            for slot in 0..6 {
                if ui.bindings.pressed(&input, &format!("warpinv {}", slot + 1)) {
                    level.world.player_switch_weapon(0, Some(slot));
                }
            }
            if ui.bindings.pressed(&input, "+reload") {
                crate::arena::script::arsenal::reload_view(&mut level.world, &mut assets);
            }
            if ui.bindings.pressed(&input, "+holster") || hooks.pressed("+holster") {
                level.world.arsenal.toggle_holster();
            }
        }
        level.world.arsenal.aiming = fighting && (ui.bindings.held(&input, "+aim") || hooks.held("+aim"));
        let night_vision_hook = night_vision_at.is_some_and(|t| level.world.time >= t);
        if night_vision_hook {
            night_vision_at = None;
        }
        if !paused && (ui.bindings.pressed(&input, "nightvision") || night_vision_hook) {
            level.world.toggle_night_vision();
        }
        crate::arena::script::arsenal::tick_view(&mut level.world, &mut assets, world_dt, view_position.is_none() && !flying);
        if !paused {
            let places = level.world.solid_places();
            if let Some(vm) = &mut level.vm {
                crate::arena::script::step(vm, &mut level.world, &mut assets, world_dt);
            }
            level.world.tick(world_dt, feet, using);
            // Any harm, from a fall or a shot, gets a cry of pain, but not one on every hit.
            if let Some(player) = &level.player {
                if level.world.player_health < voice.last_health - 0.5 && level.world.player_health > 0. && level.world.time > voice.quiet_until {
                    let which = ["snd_pain1", "snd_pain2", "snd_pain3"][(level.world.time * 10.) as usize % 3];
                    voice.say(&mut assets, &mut level.world, which, player.feet);
                    voice.quiet_until = level.world.time + 0.6;
                }
            }
            voice.last_health = level.world.player_health;
            // A lift or platform the script moved takes whoever stands on it along.
            if let Some(player) = level.player.as_mut().filter(|_| !flying) {
                let body = if crouched { crate::games::active().crouched_body } else { crate::games::active().body };
                if let Some(turn) = level.world.tipped_under(&places, player.feet).filter(|_| player.grounded) {
                    player.velocity = turn * player.velocity;
                }
                let carried = level.world.carried(&places, player.feet);
                let carried = level.scene.world.carried_by(player.feet, body, carried);
                if carried != Vec3::ZERO {
                    // One just landing on it goes on falling the last little way: stopped short of it,
                    // they would ride in the air, unable to walk or jump, till it did.
                    player.feet += carried;
                }
            }
            dress_new_bodies(&mut level, &mut assets);
            let viewer = level.world.view().map_or(camera.position, |v| v.position);
            // Characters find their footing on where things stand now: a lift that moved this
            // frame, under one riding it, is where it has moved to.
            if level.world.collision_dirty {
                apply_collision(&mut level);
                let body = if crouched { crate::games::active().crouched_body } else { crate::games::active().body };
                let solid = &level.scene.world;
                let caught = |at: Vec3| solid.held_at(at, body) || level.world.curve_moved_into(&places, at, body);
                if let Some(player) = level.player.as_mut().filter(|p| !flying && caught(p.feet)) {
                    if let Some(to) = level.world.pushed_out(player.feet, |at| !caught(at)) {
                        if trace_feet {
                            println!("feet {:.2} pushed out from {:.1} to {to:.1}", level.world.time, player.feet);
                        }
                        player.feet = to;
                    }
                }
            }
            let cluster = level.scene.map.visibility.cluster(viewer, &level.scene.map.planes);
            crate::arena::script::fx::look(&mut level.world, |min, max| level.scene.map.visibility.bounds(cluster, min, max));
            crate::arena::script::acting::tick(&mut level.world, &mut assets, Some(&level.scene.world), viewer, world_dt);
        }
        let bodies = level.world.body_colliders(feet);
        level.scene.world.set_bodies(bodies);
        let mut fired_doors = Vec::new();
        for event in std::mem::take(&mut level.world.events) {
            match event {
                Event::Sound(path, origin) => {
                    // ARENAVM_TRACE_SOUND: print each sound effect as it is played.
                    if trace_sound {
                        println!("sound {:7.2} {path} at {:.0} {:.0} {:.0}", level.world.time, origin.x, origin.y, origin.z);
                    }
                    audio.world_effect_at(&path, origin)
                }
                Event::Dialog(path, origin) => {
                    if trace_sound {
                        println!("dialog  {:7.2} {path} at {:.0} {:.0} {:.0}", level.world.time, origin.x, origin.y, origin.z);
                    }
                    subtitles.show(&mut assets, &path, level.world.time);
                    // Scripts often say a line twice, for the face and for the sound.
                    if last_voice.0 != path || level.world.time - last_voice.1 > 0.25 {
                        audio.speak_over(&mut assets, &path);
                    }
                    last_voice = (path, level.world.time);
                }
                Event::StopVoices => {
                    audio.stop_over();
                    subtitles.clear();
                }
                Event::VertexClip(id, clip, looping) => {
                    level.scene.play_vertex_clip(&mut assets, id, &clip, time, looping);
                }
                Event::Music(mood) => {
                    if let Err(error) = audio.mood(&mut assets, &mood) {
                        println!("Music {mood}: {error:#}");
                    }
                }
                Event::OpenDoor(model) => level.movers.open(model),
                Event::FireDoor(model) => {
                    if std::env::var_os("ARENAVM_TRACE_FIRES").is_some() {
                        let state = level.movers.door_mut(model).map_or(0, |d| d.state_code());
                        println!("fires {:.2} door *{model}, {}", level.world.time, ["shut", "opening", "open", "closing"][state as usize]);
                    }
                    level.movers.fire(model, &mut fired_doors)
                }
                Event::CloseDoor(model) => level.movers.close(model),
                Event::LockDoor(model, locked) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.locked = locked;
                    }
                }
                Event::DoorWait(model, wait) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.wait = wait;
                    }
                }
                Event::DoorNoise(model, sound) => {
                    if let Some(door) = level.movers.door_mut(model) {
                        door.noise = Some(sound).filter(|s| !s.is_empty());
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
        if let Some((pitch, yaw)) = level.world.player_turn.take().filter(|_| !flying) {
            // Angles look down as they grow, and either way round.
            let level_pitch = (pitch + 180.).rem_euclid(360.) - 180.;
            (camera.yaw, camera.pitch) = (yaw.to_radians(), -level_pitch.to_radians());
        }
        if let Some(next) = level.world.next_level.take() {
            let (map, spot) = next.split_once('$').unwrap_or((&next, ""));
            let map = map.to_ascii_lowercase();
            match maps.iter().position(|m| *m == map) {
                Some(found) => {
                    carry = Some(Carry::from(&level.world));
                    pending = Some(found);
                    keep_left = true;
                    arrive_at = spot.to_owned();
                }
                None => status = format!("The script asked for a map that isn't there: {next}"),
            }
        }
        // Death and failure end the same way, once the moment has had time to land.
        let lost = level.world.player_health <= 0. || level.world.mission_failed;
        if lost && dead_since.is_none() {
            dead_since = Some(level.world.time);
            let thread = level.world.death_thread.clone();
            if !thread.is_empty() && level.world.player_health <= 0. {
                level.world.run_thread(&thread);
            }
        }
        if let Some(since) = dead_since {
            if level.world.time - since > 2. && !ui.open() {
                ui.push(&mut assets, "missionfailure");
            }
        }
        // A conversation choice: ARENAVM_CHOICE makes it for checks, otherwise the player does.
        if let Some(branch) = level.world.branch.clone() {
            if let Some(n) = super::script::next_choice(&mut choices) {
                if let Some(thread) = level.world.choose(n) {
                    println!("Choice {n} of {}: {thread}", branch.name);
                }
            } else if !ui.stack.iter().any(|m| m.name.eq_ignore_ascii_case("branchdialog")) {
                if ui.push_choice(&mut assets, &branch.question, &branch.options) {
                    ui.clear_focus();
                } else {
                    level.world.choose(1);
                }
            }
        }
        // Words from the scripts and the interface.
        let mut asked = Vec::new();
        let before = ui.stack.iter().map(|m| std::rc::Rc::as_ptr(m)).collect::<Vec<_>>();
        for command in std::mem::take(&mut level.world.ui_commands) {
            ui.run(&mut assets, &command, &mut asked);
        }
        let shown = ui.stack.iter().filter(|m| !before.contains(&std::rc::Rc::as_ptr(m))).map(|m| m.name.clone()).collect::<Vec<_>>();
        ui.scripted.extend(shown);
        for command in std::mem::take(&mut ui.commands) {
            ui.run(&mut assets, &command, &mut asked);
        }
        let mut quit = false;
        let mut load_named: Option<String> = None;
        let mut leave = false;
        let mut save_named: Option<String> = drive_save.take();
        for words in asked {
            match words[0].to_ascii_lowercase().as_str() {
                "map" => {
                    if let Some(found) = words.get(1).and_then(|m| maps.iter().position(|n| n.eq_ignore_ascii_case(m))) {
                        ui.stack.clear();
                        pending = Some(found);
                    }
                }
                "quit" => quit = true,
                "disconnect" => leave = true,
                "ui_loadlastsave" => load_named = Some(last_save.clone()),
                "ui_load" => load_named = words.get(1).cloned(),
                "ui_save" => {
                    save_named = words.get(1).cloned();
                    ui.stack.clear();
                }
                "ui_savegame" | "ui_autosavegame" => save_named = Some("auto".to_owned()),
                // A button that starts a level thread, as the credits' way back to the menu.
                "serverthreadtorun" => {
                    if let Some(thread) = words.get(1) {
                        level.world.run_thread(thread);
                    }
                }
                // `script thread name`, which a widget runs as the pointer comes and goes.
                "script" if words.get(1).is_some_and(|w| w.eq_ignore_ascii_case("thread")) => {
                    if let Some(thread) = words.get(2) {
                        level.world.run_thread(thread);
                    }
                }
                _ => {}
            }
        }
        if quit {
            return Ok(());
        }
        if ui.bindings.pressed(&input, "ui_quicksave") && !paused {
            save_named = Some("quick".to_owned());
        }
        if ui.bindings.pressed(&input, "ui_quickload") && !paused {
            load_named = Some("quick".to_owned());
        }
        if let Some(name) = save_named {
            if crate::arena::script::savestate::blocked(&level.world) {
                notice = Some(("Can't save during a scene or a puzzle".to_owned(), level.world.time + 2.));
            } else {
                match write_save(&level, &maps[index], &camera, flying, &kept, &name) {
                    Ok(()) => {
                        last_save = name;
                        notice = Some(("Game saved".to_owned(), level.world.time + 2.));
                    }
                    Err(error) => notice = Some((format!("Save failed: {error:#}"), level.world.time + 4.)),
                }
            }
        }
        if let Some(name) = load_named {
            let name = if name.is_empty() { crate::arena::script::savestate::list().first().cloned().unwrap_or_default() } else { name };
            if let Some((found, save)) = load_save(&maps, &name) {
                ui.stack.clear();
                index = found;
                show_loading(&mut ui, &mut assets, &maps[index]).await;
                level = load_level(&mut assets, &maps[index])?;
                audio.load(&mut assets, &maps[index], &level.scene.map);
                restore(&mut level, &mut assets, &save, &mut camera);
                kept.clone_from(&save.kept);
                flying = level.player.is_none();
                clock = FixedClock::default();
                dead_since = None;
                pending = None;
            } else {
                notice = Some(("No saved game to load".to_owned(), level.world.time + 3.));
            }
        }
        if leave && args.frames.is_some() {
            // A scripted run has no one to use the menu: say where it ended and stop.
            println!("At the end: {} at {:.1} s of play, disconnected to the menu", maps[index], level.world.time);
            return Ok(());
        }
        if leave {
            ui.stack.clear();
            look.release();
            audio.silence();
            audio.stop_over();
            match main_menu(&mut ui, &mut assets, &audio, &maps).await {
                MenuChoice::Quit => return Ok(()),
                MenuChoice::Map(found) => pending = Some(found),
                MenuChoice::Load(name) => {
                    if let Some((found, save)) = load_save(&maps, &name) {
                        index = found;
                        show_loading(&mut ui, &mut assets, &maps[index]).await;
                        level = load_level(&mut assets, &maps[index])?;
                        audio.load(&mut assets, &maps[index], &level.scene.map);
                        restore(&mut level, &mut assets, &save, &mut camera);
                        kept.clone_from(&save.kept);
                        flying = level.player.is_none();
                        dead_since = None;
                    }
                }
            }
        }
        // Doors answer whoever is near them, unless locked or waiting to be told.
        let body = level.player.as_ref().filter(|_| !flying).map(|p| p.feet);
        let listener = camera.position;
        let mut changed = false;
        for (index, door) in level.movers.doors.iter_mut().enumerate() {
            if level.world.door(door.model).is_some_and(|e| e.removed) {
                level.world.areas.set_open(index, true);
                continue;
            }
            let center = (door.min + door.max) * 0.5;
            let close = near(listener, door.min, door.max, 96.) || level.world.walker_near(door.min, door.max);
            if using && close {
                if let Some(noise) = &door.noise {
                    audio.world_effect_at(noise, center);
                }
                let reach = listener + camera.forward() * 96.;
                let faced = door.collider.translated(door.offset()).touches(listener, reach, Vec3::ZERO);
                if door.used(faced) == super::movers::Used::Shut && door.noise.is_none() {
                    if let Some(sound) = crate::games::active().rules.door_shut_sound {
                        audio.world_effect_at(sound, center);
                    }
                }
            }
            let wanted = door.requested || (door.auto && !door.locked && close);
            if door.requested && door.position >= door.travel {
                door.requested = false;
            }
            let blocked = body.is_some_and(|feet| {
                door.collider
                    .translated(door.offset())
                    .touches(feet + PLAYER_CENTER, feet + PLAYER_CENTER, player_slice(PLAYER_HALF.z))
            });
            let was = door.position;
            if let Some(sound) = door.tick(dt, wanted, blocked).map(str::to_owned) {
                audio.world_effect_at(&sound, center);
            }
            level.world.areas.set_open(index, door.position > 0.);
            changed |= door.position != was;
        }
        if changed || level.world.collision_dirty {
            apply_collision(&mut level);
        }
        // Sounds entities loop keep going at the entity until the script stops them.
        let mut cues = Vec::new();
        // A clip's own loop is a second voice at the entity, beside any loop its script set going.
        let script_loops = level.world.loops.iter().map(|(&id, path)| (1000 + id, id, path));
        let clip_loops = level.world.clip_loops.iter().map(|(&id, path)| (CLIP_LOOP_IDS + id, id, path));
        for (cue_id, id, path) in script_loops.chain(clip_loops) {
            let Some(e) = level.world.ents.get(id).filter(|e| !e.removed) else { continue };
            let name = *loop_names.entry(path.clone()).or_insert_with(|| Box::leak(path.clone().into_boxed_str()));
            // ARENAVM_TRACE_SOUND: print each loop as it starts and ends.
            if trace_sound && !looping.iter().any(|(i, p)| *i == cue_id && *p == name) {
                println!("loop  {:7.2} {path} at {:.0} {:.0} {:.0}", level.world.time, e.origin.x, e.origin.y, e.origin.z);
            }
            cues.push(crate::audio::LoopCue { clock: None, id: cue_id, path: name, origin: e.origin });
        }
        if trace_sound {
            for (_, path) in looping.iter().filter(|(i, p)| !cues.iter().any(|c| c.id == *i && c.path == *p)) {
                println!("loop end {:7.2} {path}", level.world.time);
            }
            looping = cues.iter().map(|c| (c.id, c.path)).collect();
        }
        audio.loops(&mut assets, cues);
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
        if is_key_pressed(KeyCode::F1) {
            developer = !developer;
        }
        if developer {
            if is_key_pressed(KeyCode::GraveAccent) {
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
        }
        if let Some(next) = pending.take() {
            // A level the scripts leave is kept, to be come back to as it was left, unless the
            // change ends the set of joined levels. Any other change of map (the menu, a
            // developer key) starts afresh.
            if std::mem::take(&mut keep_left) && !level.world.no_intermission {
                if !crate::arena::script::savestate::blocked(&level.world) {
                    kept.insert(maps[index].clone(), capture(&level, &maps[index], &camera, flying));
                }
            } else {
                kept.clear();
            }
            index = next;
            let held = carry.take();
            let spot = std::mem::take(&mut arrive_at);
            show_loading(&mut ui, &mut assets, &maps[index]).await;
            level = load_level(&mut assets, &if spot.is_empty() { maps[index].clone() } else { format!("{}${spot}", maps[index]) })?;
            if let Some(save) = kept.remove(&maps[index]) {
                return_to(&mut level, &mut assets, &save, &mut camera);
                println!("Back to {} as it was left", maps[index]);
            }
            if let Some(held) = held {
                held.apply(&mut level.world);
            }
            audio.load(&mut assets, &maps[index], &level.scene.map);
            camera = start(&level);
            flying = level.player.is_none();
            clock = FixedClock::default();
            dead_since = None;
            if write_save(&level, &maps[index], &camera, flying, &kept, "auto").is_ok() {
                last_save = "auto".to_owned();
            }
        }
        // A cued scene camera takes over, unless the tester chose to fly free.
        let scene_view = if flying { None } else { level.world.view() };
        if std::env::var_os("ARENAVM_TRACE_VIEW").is_some() {
            if let Some(v) = &scene_view {
                println!("view {:.2} at {:.1} yaw {:.1} pitch {:.1} roll {:.1} fov {:.1}", level.world.time, v.position, v.yaw.to_degrees(), v.pitch.to_degrees(), v.roll.to_degrees(), v.fov);
            }
        }
        let (eye, facing, fov) = match scene_view {
            Some(v) => {
                // As far as the player's own view would (assumed).
                let shake = if level.world.camera_shakes { shake } else { Vec3::ZERO };
                let shown = Camera { position: v.position, yaw: v.yaw + shake.y, pitch: v.pitch - shake.x };
                (v.position, shown.forward(), v.fov.clamp(10., 150.))
            }
            None => {
                let shaken = Camera { position: camera.position, yaw: camera.yaw + shake.y, pitch: camera.pitch - shake.x };
                (camera.position + lean_offset, shaken.forward(), view_fov)
            }
        };
        // Script field of view is horizontal across the original games' 4:3 screen; macroquad's
        // is vertical. A wider window keeps the 4:3 height and shows more at the sides, so a scene
        // is framed top to bottom as it was made, letterbox included.
        let aspect = (screen_width() / screen_height().max(1.)).min(4. / 3.);
        let horizontal = |fov: f32| 2. * ((fov.to_radians() * 0.5).tan() / aspect).atan();
        // A weapon's zoom narrows the player's view over its `setzoomtime` (0.2 s if it gives
        // none, assumed); its field of view is horizontal across 4:3, as a scene camera's.
        let zoom = level.world.arsenal.zoom_fov();
        let zoom_time = level.world.arsenal.weapon().map_or(0., |w| w.zoom_time);
        let wanted = if zoom > 0. { horizontal(zoom) } else { fov.to_radians() };
        let rate = (view_fov.to_radians() - horizontal(10.)).abs() / if zoom_time > 0. { zoom_time } else { 0.2 };
        player_fovy += (wanted - player_fovy).clamp(-rate * real_dt, rate * real_dt);
        let fovy = if scene_view.is_some() { horizontal(fov) } else { player_fovy };
        let roll = scene_view.map_or(lean_roll + shake.z, |v| if level.world.camera_shakes { v.roll + shake.z } else { v.roll });
        let up = Quat::from_axis_angle(facing, roll) * Vec3::Z;
        let mut view = Camera3D {
            position: eye,
            target: eye + facing,
            up,
            fovy,
            z_near: 2.,
            z_far: 60000.,
            ..Default::default()
        };
        let sim_done = std::time::Instant::now();
        // The level's distance fog; beyond it, its colour.
        let (far, far_color) = level.world.farplane;
        // Alice's comes with the map, so a distance of 0 there only means no script has set one.
        if far > 0. || !crate::games::active().rules.fog_in_map {
            level.scene.atmosphere.distance = far_color.extend(far);
        }
        clear_background(if far > 0. { Color::new(far_color.x, far_color.y, far_color.z, 1.) } else { BLACK });
        set_camera(&view);
        let movers = &level.movers;
        let transforms = level.world.transforms(&|model| movers.slide(model));
        level.scene.fades = level.world.fades();
        level.scene.light_groups(&level.world.lights.levels());
        let beams = level.world.beams();
        for beam in &beams {
            level.scene.prepare_beam(&mut assets, &beam.3);
        }
        level.scene.beams = beams;
        // The script's sky camera; until it names one, the one found when the map loaded.
        if let Some((origin, marker)) = level.world.sky_view() {
            level.scene.set_sky_view(Some(origin), marker);
        }
        // A view mode with `useFullBright` (night vision) draws the world without its lighting.
        let fullbright = fullbright || level.world.full_bright();
        // Viewscreens show what the camera they are linked to sees.
        level.scene.link_camera_portals(&level.world.portal_links());
        level.scene.prepare_camera_portals(&view, time, fullbright, &transforms);
        crate::lighting::select(crate::arena::script::fx::lights(&level.world), eye, &level.scene.world);
        crate::render_fx::begin_view(&view, time, &level.scene.atmosphere, fullbright);
        level.scene.draw(eye, time, fullbright, false, &transforms);
        level.scene.draw(eye, time, fullbright, true, &transforms);
        // Weapon effects, from the definitions' own sprites and beams, sorted with the rest. Shots
        // are drawn as lines only when nothing else shows them: characters' instant shots.
        crate::arena::script::weather::tick(&mut level.world, &mut assets, Some(&level.scene.world), eye);
        let (mut effects, over_hands) = crate::arena::script::fx::draws(&level.world);
        let facing = (view.target - view.position).normalize_or_zero();
        let tall = (fovy * 0.5).tan();
        let lens = crate::arena::script::flare::Lens { eye, forward: facing, up: view.up, half: vec2(tall * screen_width() / screen_height().max(1.), tall) };
        effects.extend(crate::arena::script::fx::flares(&mut level.world, Some(&level.scene.world), &lens, real_dt));
        level.scene.draw_effects(&mut assets, eye, facing, time, &effects);
        // Transparent surfaces queue up during the pass and are drawn, sorted, here.
        crate::render_fx::finish();
        gl_use_default_material();
        // Weapon effects, from the definitions' own sprites and beams. Shots are drawn as lines
        // only when nothing else shows them: characters' instant shots.
        for (from, to, _) in &level.world.tracers {
            draw_line_3d(*from, *to, Color::new(1., 0.8, 0.4, 1.));
        }
        for shot in level.world.flying.iter().filter(|s| !s.shown) {
            draw_sphere(shot.at, 3., None, Color::new(1., 0.7, 0.3, 1.));
        }
        // A view mode (night vision, or the tricorder's) covers the whole view with its `hud/`
        // shader: the longest `hud/<name>` that starts the mode's name (`hud/structural` for
        // structuralintegrity), just beyond the near plane, which the sorted queue clips to.
        let hands = level.world.arsenal.view_ent.is_some() && scene_view.is_none();
        let mut over_hands = if hands { over_hands } else { Vec::new() };
        let mode = level.world.shown_view_mode().to_owned();
        if !mode.is_empty() && scene_view.is_none() {
            let shader = (4..=mode.len()).rev().filter(|n| mode.is_char_boundary(*n)).map(|n| format!("hud/{}", &mode[..n])).find(|s| level.scene.has_shader(s));
            if let Some(shader) = shader {
                let (distance, up) = (3., Vec3::Z);
                let side = facing.cross(up).normalize_or_zero();
                let top = side.cross(facing).normalize_or_zero();
                let half_h = distance * (fovy * 0.5).tan() * 1.02;
                let half_w = half_h * screen_width() / screen_height().max(1.);
                let (r, u, c) = (side * half_w, top * half_h, eye + facing * distance);
                over_hands.push(crate::arena::script::fx::Draw {
                    shader,
                    shape: crate::arena::script::fx::Shape::Quad { corners: [c - r + u, c + r + u, c + r - u, c - r - u] },
                    color: [255; 4],
                });
            }
        }
        // Hands get a nearer near plane and a clean depth buffer, so walls can't cut through them.
        if hands || !over_hands.is_empty() {
            view.z_near = 0.5;
            set_camera(&view);
            if hands {
                level.scene.draw_overlay(eye, time, fullbright, &transforms);
            }
            level.scene.draw_effects(&mut assets, eye, facing, time, &over_hands);
            crate::render_fx::finish();
        }
        let world_done = std::time::Instant::now();
        set_default_camera();
        // Bars and fades go over the world, under the developer text.
        // The free camera sees the level as it is, without a scene's bars and fades.
        let bar = if flying { 0. } else { level.world.letterbox() * screen_height() };
        if bar > 0. {
            draw_rectangle(0., 0., screen_width(), bar, BLACK);
            draw_rectangle(0., screen_height() - bar, screen_width(), bar, BLACK);
        }
        if let Some((amount, colour)) = level.world.fade().filter(|f| f.0 > 0. && !flying) {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(colour.x, colour.y, colour.z, amount));
        }
        if developer {
            draw_text(
                &format!(
                    "{}  ({}/{})  {:.0} {:.0} {:.0}  {} fps  {}   ` maps  [ ] next  V walk/fly  Hold Return hurry  F2 fullbright  T material  F6 export",
                    maps[index], index + 1, maps.len(), camera.position.x, camera.position.y, camera.position.z, get_fps(),
                    if flying { "flying" } else { "walking" },
                ),
                12., 22., 20., WHITE,
            );
        }
        // The interface goes on top, but not over a scene's bars.
        let in_scene = scene_view.is_some() && !level.world.played_through_camera();
        if !in_scene {
            let flash = level.world.arsenal.flash;
            if flash > 0. {
                draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0.7, 0., 0., flash * 0.6));
            }
            if !ui.open() && level.world.arsenal.weapon().is_some() && !level.world.arsenal.holstered {
                let (cx, cy) = (screen_width() * 0.5, screen_height() * 0.5);
                draw_line(cx - 7., cy, cx - 3., cy, 1., WHITE);
                draw_line(cx + 3., cy, cx + 7., cy, 1., WHITE);
                draw_line(cx, cy - 7., cx, cy - 3., 1., WHITE);
                draw_line(cx, cy + 3., cx, cy + 7., 1., WHITE);
            }
            let wanted = level.world.arsenal.weapon().and_then(|w| {
                let ammo = &w.modes[0].ammo;
                (!ammo.is_empty()).then(|| format!("weaphud{ammo}"))
            });
            ui.huds.retain(|h| !h.starts_with("weaphud") && h != "zoomhud");
            ui.huds.extend(wanted);
            // The scope over the view while a weapon's zoom is on.
            if zoom > 0. {
                ui.huds.push("zoomhud".into());
            }
        }
        let arsenal = &level.world.arsenal;
        let (shots, ammo) = (arsenal.loaded() as f32, arsenal.weapon().map_or(0., |w| arsenal.ammo.get(&w.modes[0].ammo).copied().unwrap_or(0) as f32));
        let boss = level.world.boss();
        // The scripts' own screens. The tricorder's puzzles take the pointer, until the player dies.
        let (played, mut wanted): (Vec<_>, Vec<_>) = level.world.huds.clone().into_iter().partition(|h| ui.needs_mouse(&mut assets, h));
        let playing = level.world.plays_puzzles && !lost;
        ui.play(&mut assets, if playing { &played } else { &[] });
        wanted.extend(boss.is_some().then(|| "bosshud".to_owned()));
        if wanted != script_huds {
            ui.huds.retain(|h| !script_huds.contains(h));
            ui.huds.extend(wanted.iter().cloned());
            script_huds = wanted;
        }
        let stats = crate::arena::ui::Stats {
            health: level.world.player_health,
            armor: arsenal.armor,
            shots,
            max_shots: arsenal.weapon().map_or(0., |w| w.modes[0].clip.max(0) as f32),
            ammo,
            max_ammo: crate::arena::script::arsenal::MAX_AMMO as f32,
            secrets_found: level.world.secret_areas as f32,
            secrets_total: level.world.ents.iter().filter(|e| e.class == "trigger_secret").count() as f32,
            boss: boss.as_ref().map_or(0., |b| b.1),
            boss_name: boss.as_ref().map(|b| ui.say(&b.0)).unwrap_or_default(),
            set: level.world.stats.clone(),
        };
        ui.settings.add_secrets(&level.world.secrets);
        if in_scene {
            ui.draw_menus_only(&mut assets, &stats);
        } else {
            ui.draw(&mut assets, &stats);
        }
        menu_sounds(&mut ui, &mut assets, &audio);
        // The save and load screens: the game's frame, listing what's on this computer.
        match ui.stack.last().map(|m| m.name.clone()).as_deref() {
            Some("loadgame") => {
                if let Some(name) = save_rows(&mut ui, &mut assets, &input, false) {
                    ui.commands.push(format!("ui_load {name}"));
                }
            }
            Some("savegame") => {
                if let Some(name) = save_rows(&mut ui, &mut assets, &input, true) {
                    ui.commands.push(format!("ui_save {name}"));
                }
            }
            _ => {}
        }
        if let Some(id) = level.world.scanned {
            // The scanned thing's descriptions from the gameplay database, in the game's words.
            let mut y = 300.;
            for key in level.world.scan_lines(id) {
                for line in ui.say(&format!("$${key}$$")).replace("\\n", "\n").lines() {
                    ui.draw_line(&mut assets, line, 340., y, Color::new(0.6, 0.85, 1., 1.));
                    y += 16.;
                }
                y += 6.;
            }
        }
        if let Some(progress) = level.world.puzzle_progress().filter(|_| level.world.puzzle_shows_timer()) {
            let (w, h) = (screen_width() * 0.3, 10.);
            let (x, y) = ((screen_width() - w) * 0.5, screen_height() * 0.6);
            draw_rectangle(x, y, w, h, Color::new(0., 0., 0., 0.6));
            draw_rectangle(x, y, w * progress, h, Color::new(0.3, 0.7, 1., 0.9));
        }
        // Objectives: told when they change, listed while Tab is down.
        let now = level.world.time;
        if std::mem::take(&mut level.world.objectives.news) {
            notice = Some(("Objectives updated  (Tab)".to_owned(), now + 4.));
        }
        if ui.bindings.held(&input, "+objectives_score") && !paused {
            let mut y = 90.;
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.55));
            ui.draw_line(&mut assets, "Objectives", 60., 60., WHITE);
            for o in level.world.objectives.list.iter().filter(|o| o.shown) {
                let mark = if o.failed { "[failed] " } else if o.complete { "[done] " } else { "" };
                let line = format!("{mark}{}", ui.say(&o.text));
                let colour = if o.complete { Color::new(0.5, 0.9, 0.5, 1.) } else if o.failed { Color::new(1., 0.4, 0.4, 1.) } else { WHITE };
                ui.draw_line(&mut assets, &line, 60., y, colour);
                y += 22.;
            }
        }
        if let Some((text, until)) = &notice {
            if now < *until {
                let text = text.clone();
                ui.draw_line(&mut assets, &text, 20., 20., Color::new(1., 0.85, 0.4, 1.));
            } else {
                notice = None;
            }
        }
        if !status.is_empty() {
            draw_text(&status, 12., 46., 20., YELLOW);
        }
        // A screen a level script opened shows its own words (the prologue's scrolling pages, a
        // conversation's question), so spoken lines aren't captioned over it as well. They keep
        // their time and show again if they outlast it.
        if !ui.stack.iter().any(|m| ui.scripted.contains(&m.name) && !ui.played.contains(&m.name)) {
            subtitles.draw(level.world.time);
        }
        frame += 1;
        if let (Some(every), Some(path)) = (capture_every, &args.capture) {
            if frame % every as u64 == 0 {
                let stem = path.with_extension("");
                crate::render::save_capture(&std::path::PathBuf::from(format!("{}-{frame:06}.png", stem.display())))?;
            }
        }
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
        // A finished drive ends a scripted run a few seconds later, as the frame count would.
        let drive_over = args.frames.is_some() && drive_done_at.is_some_and(|at| time - at > 4.);
        if args.frames.is_some_and(|limit| frame >= limit) || drive_over {
            if std::env::var_os("ARENAVM_TRACE_FX").is_some() {
                for line in crate::arena::script::fx::near(&level.world, camera.position, 600.) {
                    println!("{line}");
                }
            }
            println!("Controller: {}", if input.connected() { "connected" } else { "not found" });
            println!("At the end: {} at {:.1} s of play, {} shots, {} hits, health {:.0}, armour {:.0}, ammunition {:?}, player at {:.0}, objectives {:?}", maps[index], level.world.time, level.world.arsenal.shots, level.world.arsenal.hits, level.world.player_health, level.world.arsenal.armor, level.world.arsenal.ammo, level.player.as_ref().map_or(camera.position, |p| p.feet), level.world.objectives.list.iter().filter(|o| o.shown).map(|o| (o.name.as_str(), o.complete)).collect::<Vec<_>>());
            if let Some(path) = &args.capture {
                crate::render::save_capture(path)?;
            }
            return Ok(());
        }
        // Developer overlay while Caps Lock is on (if Game Options allows it), and a full dump to
        // a text file on the Debug Dump key, for whoever is chasing a problem.
        let overlay = ui.settings.on("arenavm_overlay") && crate::platform::caps_lock_on();
        let dump = !grabbing && ui.bindings.pressed(&input, "arenavm_dump");
        // The dump's text is kept each second for a crash report.
        let keep = (time - kept_at).abs() >= 1.;
        if keep {
            kept_at = time;
            let facts = Facts { map: &maps[index], camera: &camera, crouched, flying, paused, frame_ms };
            crate::arena::crash::keep(state_report(&level, &ui, &facts, true).join("\n"));
        }
        if crash_at.is_some_and(|at| level.world.time >= at) {
            panic!("ARENAVM_CRASH_AT: a crash asked for at {:.1} s of play", level.world.time);
        }
        if overlay || dump {
            let facts = Facts { map: &maps[index], camera: &camera, crouched, flying, paused, frame_ms };
            if overlay {
                draw_report(&state_report(&level, &ui, &facts, false));
            }
            if dump {
                let text = state_report(&level, &ui, &facts, true).join("\n");
                let message = match write_dump(&maps[index], &text) {
                    Ok(path) => format!("Debug dump saved: {}", path.display()),
                    Err(error) => format!("Debug dump failed: {error:#}"),
                };
                println!("{message}");
                notice = Some((message, level.world.time + 4.));
            }
        }
        if trace_frame {
            let ms = |a: std::time::Instant, b: std::time::Instant| (b - a).as_secs_f32() * 1000.;
            let s = level.scene.stats;
            println!(
                "frame {frame} {raw_ms:.1} ms  sim {:.1}  world {:.1}  ui {:.1}  surfaces {} of {}  tris {}  draws {}  cluster {:?}  {}",
                ms(frame_start, sim_done), ms(sim_done, world_done), ms(world_done, std::time::Instant::now()),
                s.batches - s.culled, s.batches, s.triangles, s.draws, s.cluster, level.world.fx.summary(),
            );
        }
        crate::background::pace(&mut paced);
        next_frame().await;
    }
}

/// The player's sounds by alias, from their model's definition, reloaded if the model changes.
#[derive(Default)]
struct PlayerVoice {
    model: String,
    aliases: std::collections::BTreeMap<String, Vec<String>>,
    last_health: f32,
    quiet_until: f32,
}
impl PlayerVoice {
    fn say(&mut self, assets: &mut Assets, world: &mut World, alias: &str, at: Vec3) {
        if self.model != world.player_model {
            self.model = world.player_model.clone();
            let path = self.model.trim_start_matches("models/").to_owned();
            self.aliases = crate::arena::models::expand(assets, &path)
                .or_else(|_| crate::arena::models::expand(assets, &self.model))
                .map(|text| crate::arena::actors::rig::sections(&text).aliases)
                .unwrap_or_default();
        }
        if let Some(path) = self.aliases.get(alias).and_then(|list| list.first()) {
            world.events.push(crate::arena::script::world::Event::Sound(crate::arena::script::world::sound_path(path), at));
        }
    }
}

/// What the viewer knows that the level doesn't, for the state report.
struct Facts<'a> {
    map: &'a str,
    camera: &'a Camera,
    crouched: bool,
    flying: bool,
    paused: bool,
    /// Smoothed frame time in milliseconds.
    frame_ms: f32,
}

/// The state of play as lines of text. Short for the overlay; full, with every thread, trigger,
/// character, setting and binding, for a dump.
fn state_report(level: &Level, ui: &crate::arena::ui::Ui, facts: &Facts, full: bool) -> Vec<String> {
    let s = level.scene.stats;
    let mut out = vec![format!(
        "ArenaVM {}  {}  map {}{}  {:.0} fps  {:.1} ms  surfaces {}  tris {}  draws {}  cluster {}",
        env!("CARGO_PKG_VERSION"), crate::games::active().slug, facts.map, if facts.paused { "  (paused)" } else { "" },
        1000. / facts.frame_ms.max(0.01), facts.frame_ms, s.batches - s.culled, s.triangles, s.draws,
        s.cluster.map_or("none".to_owned(), |c| c.to_string()),
    )];
    if full {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        out.push(format!("written at unix time {stamp}"));
    }
    let c = facts.camera;
    match &level.player {
        Some(p) if !facts.flying => out.push(format!(
            "feet {:.0} {:.0} {:.0}  yaw {:.0}  pitch {:.0}  velocity {:.0} {:.0} {:.0}  {}{}{}",
            p.feet.x, p.feet.y, p.feet.z, c.yaw.to_degrees(), c.pitch.to_degrees(), p.velocity.x, p.velocity.y, p.velocity.z,
            if p.grounded { "grounded" } else { "airborne" },
            if facts.crouched { " crouched" } else { "" },
            p.ladder.map_or(String::new(), |l| format!(" ladder {l:.0}")),
        )),
        _ => out.push(format!("flying at {:.0} {:.0} {:.0}  yaw {:.0}  pitch {:.0}", c.position.x, c.position.y, c.position.z, c.yaw.to_degrees(), c.pitch.to_degrees())),
    }
    let feet = level.player.as_ref().filter(|_| !facts.flying).map_or(c.position, |p| p.feet);
    out.extend(level.world.report(feet, full));
    match &level.vm {
        Some(vm) => {
            out.push(format!("script threads: {}", vm.threads.len()));
            for thread in vm.threads.iter().take(if full { usize::MAX } else { 8 }) {
                out.push(format!("  {}", vm.describe(thread)));
            }
        }
        None => out.push("no level script".to_owned()),
    }
    let menus = ui.stack.iter().map(|m| if ui.scripted.contains(&m.name) { format!("{} (script)", m.name) } else { m.name.clone() }).collect::<Vec<_>>();
    out.push(format!("menus: {}", if menus.is_empty() { "none".to_owned() } else { menus.join(", ") }));
    if full {
        out.push(format!("huds: {}", ui.huds.join(", ")));
        out.push("settings:".to_owned());
        out.extend(ui.settings.lines().into_iter().map(|l| format!("  {l}")));
        out.push("bindings:".to_owned());
        out.extend(ui.bindings.write().lines().map(|l| format!("  {l}")));
    }
    out
}

/// The overlay: the report in a dark box at the top left, under the developer line.
fn draw_report(lines: &[String]) {
    let size = 16.;
    let width = lines.iter().map(|l| measure_text(l, None, size as u16, 1.).width).fold(0., f32::max);
    draw_rectangle(6., 30., width + 12., lines.len() as f32 * size + 10., Color::new(0., 0., 0., 0.65));
    for (n, line) in lines.iter().enumerate() {
        draw_text(line, 12., 30. + size * (n as f32 + 1.), size, Color::new(0.85, 1., 0.85, 1.));
    }
}

/// A dump goes to `<home>/<game>/dumps/<map>-<time>.txt`.
fn write_dump(map: &str, text: &str) -> Result<std::path::PathBuf> {
    let dir = crate::arena::script::savestate::home().join(crate::games::active().slug).join("dumps");
    std::fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("{map}-{stamp}.txt"));
    std::fs::write(&path, format!("{text}\n"))?;
    Ok(path)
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
    let mut maps = super::maps(assets);
    // `ARENAVM_SWEEP_PART=2/4`: every fourth map from the second, to share the work out.
    if let Some((part, of)) = std::env::var("ARENAVM_SWEEP_PART").ok().and_then(|v| {
        let (part, of) = v.split_once('/')?;
        Some((part.parse::<usize>().ok()?.checked_sub(1)?, of.parse::<usize>().ok().filter(|n| *n > 0)?))
    }) {
        maps = maps.into_iter().skip(part).step_by(of).collect();
    }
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
        let camera = start(&level);
        let scene = &mut level.scene;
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
            crate::render_fx::finish();
            set_default_camera();
            next_frame().await;
        }
        clear_background(BLACK);
        set_camera(&view);
        crate::lighting::select(Vec::new(), camera.position, &scene.world);
        crate::render_fx::begin_view(&view, 1., &scene.atmosphere, false);
        scene.draw(camera.position, 1., false, false, &transforms);
        scene.draw(camera.position, 1., false, true, &transforms);
        crate::render_fx::finish();
        set_default_camera();
        crate::render::save_capture(&folder.join(format!("{}.png", name.replace('/', "-"))))?;
        next_frame().await;
        println!("OK {name}");
    }
    println!("{} maps drawn, {} failed", maps.len() - failed.len(), failed.len());
    anyhow::ensure!(failed.is_empty(), "{} maps failed: {}", failed.len(), failed.join(", "));
    Ok(())
}

/// A plain list: arrows or wheel move, Enter or click opens. Typing narrows it by name.
/// What travels with the player from one level to the next.
struct Carry {
    health: f32,
    armor: f32,
    weapons: Vec<std::rc::Rc<crate::arena::script::arsenal::PlayerWeapon>>,
    current: Option<usize>,
    ammo: std::collections::BTreeMap<String, i32>,
    clips: std::collections::BTreeMap<String, i32>,
    game_vars: std::collections::BTreeMap<String, crate::arena::script::lang::Value>,
    secrets: std::collections::BTreeSet<String>,
}
impl Carry {
    fn from(world: &World) -> Self {
        let a = &world.arsenal;
        Self { health: world.player_health, armor: a.armor, weapons: a.weapons.clone(), current: a.current, ammo: a.ammo.clone(), clips: a.clips.clone(), game_vars: world.game_vars.clone(), secrets: world.secrets.clone() }
    }
    fn apply(self, world: &mut World) {
        world.player_health = self.health.max(1.);
        world.arsenal.armor = self.armor;
        // What the new level's script already gave stays, on top of what's carried.
        let given = std::mem::replace(&mut world.arsenal.weapons, self.weapons);
        for weapon in given {
            world.arsenal.give(weapon);
        }
        world.arsenal.current = self.current;
        for (name, amount) in self.ammo {
            *world.arsenal.ammo.entry(name).or_default() += amount;
        }
        world.arsenal.clips.extend(self.clips);
        world.game_vars = self.game_vars;
        world.secrets = self.secrets;
    }
}

fn write_save(level: &Level, map: &str, camera: &Camera, flying: bool, kept: &std::collections::BTreeMap<String, crate::arena::script::savestate::Save>, name: &str) -> Result<()> {
    let mut save = capture(level, map, camera, flying);
    save.kept.clone_from(kept);
    crate::arena::script::savestate::write(&save, name)?;
    Ok(())
}

fn capture(level: &Level, map: &str, camera: &Camera, flying: bool) -> crate::arena::script::savestate::Save {
    let feet = level.player.as_ref().filter(|_| !flying).map_or(camera.position, |p| p.feet);
    let doors = level.movers.doors.iter().map(|d| (d.position, d.state_code(), d.state_remaining(), d.locked, d.requested)).collect();
    let mut save = crate::arena::script::savestate::capture(&level.world, level.vm.as_ref(), map, feet, camera.yaw, camera.pitch, doors);
    save.door_settings = level.movers.doors.iter().map(|d| (d.wait, d.noise.clone())).collect();
    save
}

fn load_save(maps: &[String], name: &str) -> Option<(usize, crate::arena::script::savestate::Save)> {
    let save = match crate::arena::script::savestate::read(name) {
        Ok(save) => save,
        Err(error) => {
            println!("Save {name}: {error:#}");
            return None;
        }
    };
    let index = maps.iter().position(|m| *m == save.map)?;
    Some((index, save))
}

/// Coming back to a kept level: it is as it was left, with the player at the arrival spot and
/// the spot's thread run, carrying what the player carries now (applied after this). Whether
/// the original keeps a level this way isn't documented; the scripts expect it (EF2's Enterprise
/// decks set themselves up from scratch in `main` and handle a return in their arrival thread,
/// and call `dontSaveOrientation` before leaving), so it is assumed. So is when kept levels are
/// dropped: at a change after `noIntermission`. EF2's scripts call that at every change from the
/// Enterprise to a mission and at none within a visit, so each visit sets its decks up afresh, and
/// one deck is come back to even though the mission number has moved on (visit 4's bridge).
fn return_to(level: &mut Level, assets: &mut Assets, save: &crate::arena::script::savestate::Save, camera: &mut Camera) {
    let arrival_threads = level.world.take_threads();
    let feet = level.player.as_ref().map(|p| p.feet);
    restore(level, assets, save, camera);
    for (thread, current) in arrival_threads {
        level.world.start_thread_public(&thread, current);
    }
    let a = &mut level.world.arsenal;
    a.weapons.clear();
    a.current = None;
    a.ammo.clear();
    a.clips.clear();
    *camera = start(level);
    if let (Some(player), Some(feet)) = (&mut level.player, feet) {
        player.feet = feet;
        player.velocity = Vec3::ZERO;
    }
}

fn restore(level: &mut Level, assets: &mut Assets, save: &crate::arena::script::savestate::Save, camera: &mut Camera) {
    crate::arena::script::savestate::apply(save, &mut level.world, level.vm.as_mut(), assets);
    seed_random(level);
    for (door, state) in level.movers.doors.iter_mut().zip(&save.doors) {
        door.position = state.0;
        door.set_state(state.1, state.2);
        door.locked = state.3;
        door.requested = state.4;
    }
    for (door, (wait, noise)) in level.movers.doors.iter_mut().zip(&save.door_settings) {
        door.wait = *wait;
        door.noise.clone_from(noise);
    }
    dress_new_bodies(level, assets);
    apply_collision(level);
    camera.yaw = save.yaw;
    camera.pitch = save.pitch;
    camera.position = save.feet + Vec3::Z * crate::games::active().eye;
    if let Some(player) = &mut level.player {
        player.feet = save.feet + Vec3::Z * 0.5;
        player.velocity = Vec3::ZERO;
    }
}

/// The saved games as a list on the page. Returns the one clicked; when saving, a new one is offered.
fn save_rows(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, input: &crate::input::Input, saving: bool) -> Option<String> {
    let mut rows = crate::arena::script::savestate::list();
    if saving {
        let next = (1..).map(|n| format!("save{n:03}")).find(|n| !rows.contains(n)).unwrap_or_default();
        rows.insert(0, next);
    }
    let (sx, sy) = (screen_width() / 640., screen_height() / 480.);
    let (mx, my) = mouse_position();
    let mut clicked = None;
    let mut y = 110.;
    let count = rows.len().min(12);
    if count > 0 {
        if input.ui(KeyCode::Down) {
            ui.row = (ui.row + 1) % count;
        }
        if input.ui(KeyCode::Up) {
            ui.row = (ui.row + count - 1) % count;
        }
        if input.pad_pressed("A") {
            clicked = rows.get(ui.row.min(count - 1)).cloned();
        }
    }
    for (at, name) in rows.iter().take(12).enumerate() {
        let on_mouse = mx > 60. * sx && mx < 500. * sx && my > y * sy && my < (y + 20.) * sy;
        let inside = on_mouse || (input.using_pad && at == ui.row);
        let label = if saving && at == 0 { format!("New save: {name}") } else { name.clone() };
        ui.draw_line(assets, &label, 60., y, if inside { YELLOW } else { WHITE });
        if on_mouse && is_mouse_button_pressed(MouseButton::Left) {
            clicked = Some(name.clone());
        }
        y += 22.;
    }
    clicked
}

/// Units a second up a ladder.
/// Loop voices for clips' own loops are numbered from here, apart from scripts' (1000 + entity).
const CLIP_LOOP_IDS: usize = 1_000_000;
const LADDER_SPEED: f32 = 150.;
/// How far the eye moves and the view rolls at full lean, and how long it takes to get there.
/// The data names lean commands but gives none of these (assumed).
const LEAN_DISTANCE: f32 = 24.;
const LEAN_ANGLE: f32 = 12.;
const LEAN_TIME: f32 = 0.2;

/// Commands pressed by `ARENAVM_PRESS` at set times of the run, for checks with no hands on the
/// keys: `"2 +aim 3, 6 pause"` holds aim from 2 s for 3 s, and presses pause at 6 s.
#[derive(Default)]
struct Presses {
    clock: f32,
    list: Vec<(f32, String, f32)>,
    pressed: Vec<String>,
}
impl Presses {
    fn from_env() -> Self {
        let list = std::env::var("ARENAVM_PRESS").ok().map_or_else(Vec::new, |v| {
            v.split(',')
                .filter_map(|item| {
                    let mut words = item.split_whitespace();
                    let at = words.next()?.parse::<f32>().ok()?;
                    let command = words.next()?.to_owned();
                    let hold = words.next().and_then(|h| h.parse::<f32>().ok()).unwrap_or(0.);
                    Some((at, command, hold))
                })
                .collect()
        });
        Presses { list, ..Default::default() }
    }
    fn advance(&mut self, dt: f32) {
        let before = self.clock;
        self.clock += dt;
        let now = self.clock;
        self.pressed = self.list.iter().filter(|(at, _, _)| *at > before && *at <= now).map(|(_, c, _)| c.clone()).collect();
    }
    fn pressed(&self, command: &str) -> bool {
        self.pressed.iter().any(|c| c == command)
    }
    fn held(&self, command: &str) -> bool {
        self.list.iter().any(|(at, c, hold)| c == command && self.clock >= *at && self.clock < at + hold.max(0.001))
    }
}
/// Full stick turns this many radians a second.
const PAD_YAW: f32 = 3.2;
const PAD_PITCH: f32 = 2.2;

/// A controller on the top menu. The lists of saves take their own moves.
fn menu_pad(ui: &mut crate::arena::ui::Ui, input: &crate::input::Input) {
    let on_list = ui.stack.last().is_some_and(|m| m.name == "loadgame" || m.name == "savegame");
    if on_list {
        return;
    }
    let moves = [(KeyCode::Up, 0., -1.), (KeyCode::Down, 0., 1.), (KeyCode::Left, -1., 0.), (KeyCode::Right, 1., 0.)];
    for (key, dx, dy) in moves {
        // Arrow keys are the same moves, as the keyboard has them too.
        if input.ui(key) {
            ui.navigate(dx, dy);
        }
    }
    if input.pad_pressed("A") {
        ui.press();
    }
}

enum MenuChoice {
    Quit,
    Map(usize),
    Load(String),
}

/// The game's main menu, with no level behind it.
/// Clicks and hovers on the game's screens. They play while the game is paused.
fn menu_sounds(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, audio: &crate::audio::Audio) {
    for sound in std::mem::take(&mut ui.sounds) {
        let path = crate::arena::script::world::sound_path(&sound);
        match assets.read(&path).map(std::sync::Arc::<[u8]>::from).and_then(|bytes| audio.menu_sound(bytes)) {
            Ok(Some(sink)) => sink.detach(),
            Ok(None) => {}
            Err(error) => eprintln!("Menu sound {path}: {error:#}"),
        }
    }
}

async fn main_menu(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, audio: &crate::audio::Audio, maps: &[String]) -> MenuChoice {
    macroquad::input::show_mouse(true);
    ui.stack.clear();
    ui.clear_focus();
    if !ui.push(assets, "main") {
        return MenuChoice::Map(choose_map(maps, 0).await);
    }
    let prefs = crate::preferences::Preferences::default();
    let mut input = crate::input::Input::default();
    loop {
        clear_background(BLACK);
        input.update(&prefs, crate::platform::window_focused());
        let grabbing = ui.capture(&input);
        if !grabbing {
            menu_pad(ui, &input);
        }
        ui.draw_menus_only(assets, &crate::arena::ui::Stats::default());
        menu_sounds(ui, assets, audio);
        if ui.stack.last().is_some_and(|m| m.name == "loadgame") {
            }
        let mut asked = Vec::new();
        for command in std::mem::take(&mut ui.commands) {
            ui.run(assets, &command, &mut asked);
        }
        for words in asked {
            match words[0].to_ascii_lowercase().as_str() {
                "map" => {
                    if let Some(found) = words.get(1).and_then(|m| maps.iter().position(|n| n.eq_ignore_ascii_case(m))) {
                        ui.stack.clear();
                        return MenuChoice::Map(found);
                    }
                }
                "quit" => return MenuChoice::Quit,
                _ => {}
            }
        }
        if ui.stack.is_empty() {
            ui.push(assets, "main");
        }
        if !grabbing && (is_key_pressed(KeyCode::Escape) || input.pad_pressed("B")) && ui.stack.len() > 1 {
            ui.stack.pop();
            ui.clear_focus();
        }
        next_frame().await;
    }
}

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
        colliders.extend(movers.colliders(|_| true));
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
