//! Free-flight map viewer: Phase 1's test tool, and later the game's fly mode.
//!
//! [`run`] is the game's loop. A frame is taken in the order it reads; recorded routes depend on
//! that order, the draws of random numbers included. What each step does is in the files of
//! `viewer/`: `startup`, `level`, `input`, `player`, `step`, `events`, `menus`, `saves`, `draw`,
//! `hud` and `report`, with `checks` for the `ARENAVM_*` hooks and `sweep` for the walking checks.
mod checks;
mod draw;
mod events;
mod figures;
mod films;
mod hand;
mod hud;
mod hurry;
mod input;
mod level;
mod menus;
mod newgame;
mod notices;
mod player;
mod report;
mod saves;
mod startfilm;
mod startup;
mod step;
mod weapon_bar;
mod sweep;

pub use sweep::walk_check;

use self::checks::Checks;
use self::draw::Shot;
use self::hud::Subtitles;
use self::level::{Carry, Level};
use self::player::{Lean, PlayerVoice};
use super::script::savestate::Save;
use super::Args;
use crate::assets::Assets;
use crate::movement::FixedClock;
use anyhow::Result;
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

/// The program as it plays: what lasts from one frame to the next.
struct Game {
    assets: Assets,
    args: Args,
    ui: super::ui::Ui,
    audio: crate::audio::Audio,
    maps: Vec<String>,
    /// Which of `maps` is being played.
    index: usize,
    level: Level,
    camera: Camera,
    flying: bool,
    /// Seconds of play since the program started.
    time: f32,
    frames_drawn: u64,
    /// A line about the last developer action, or what went wrong.
    status: String,
    /// A passing message and the time of play it goes away.
    notice: Option<(String, f32)>,
    developer: bool,
    hands: Hands,
    stance: Stance,
    travel: Travel,
    sounds: Sounds,
    screen: Screen,
    checks: Checks,
}

/// The mouse, keys and controller, and who has them.
struct Hands {
    input: crate::input::Input,
    prefs: crate::preferences::Preferences,
    look: crate::look::MouseLook,
    captured: bool,
    had_pad: bool,
    /// A screen was open last frame.
    was_open: bool,
    /// Paused by the pause command.
    game_paused: bool,
}

/// How the player's body is, beyond what its movement knows.
struct Stance {
    clock: FixedClock,
    crouched: bool,
    eye_drop: f32,
    ladder_release: f32,
    /// How far the player leans: -1 left to 1 right.
    lean: f32,
    /// Sounds the player's own body makes, from the definition of the model the script gave them.
    voice: PlayerVoice,
}

/// Changes of level, saved games and death.
#[derive(Default)]
struct Travel {
    /// The map to change to at the end of this frame's step.
    pending: Option<usize>,
    /// Levels left by a level change, kept to come back to (see `keep_level`).
    kept: std::collections::BTreeMap<String, Save>,
    /// Whether the change pending is a level change that keeps the level left.
    keep_left: bool,
    /// The player start to arrive at.
    arrive_at: String,
    carry: Option<Carry>,
    dead_since: Option<f32>,
    /// The player has asked to begin again after losing, in a game with no screen for that.
    again: bool,
    last_save: String,
    /// A drive's `save` step, taken where saves are made.
    drive_save: Option<String>,
}

/// What the sound has to remember between frames.
struct Sounds {
    /// The last spoken line and when.
    last_voice: (String, f32),
    /// Looping sounds' names, kept for the life of the program as the audio's loops want them.
    loop_names: std::collections::HashMap<String, &'static str>,
    /// The loops playing last frame, for ARENAVM_TRACE_SOUND.
    looping: Vec<(usize, &'static str)>,
}

/// What the picture has to remember between frames.
struct Screen {
    subtitles: Subtitles,
    script_huds: Vec<String>,
    /// The player's field of view as set, horizontal across 4:3, in degrees.
    view_fov: f32,
    /// The player's field of view, narrowed by a weapon's zoom, vertical in radians.
    player_fovy: f32,
    fullbright: bool,
    /// Frame time in milliseconds, smoothed, for the overlay and the dump.
    frame_ms: f32,
    /// When the dump's text was last kept for a crash report.
    kept_at: f32,
}

/// The clock of the frame being made, and what is pausing it.
#[derive(Clone, Copy)]
struct Frame {
    start: std::time::Instant,
    raw_ms: f32,
    /// Seconds of this frame by the clock.
    real_dt: f32,
    /// Seconds of play: none when paused, fewer in slow motion.
    dt: f32,
    paused: bool,
    /// A screen wants the pointer.
    pointer: bool,
    /// The controls screen is taking the next key.
    grabbing: bool,
}

pub async fn run(mut assets: Assets, args: Args) -> Result<()> {
    if let Some(folder) = &args.sweep {
        return sweep::sweep(&mut assets, folder).await;
    }
    let Some(mut game) = Game::start(assets, args).await? else { return Ok(()) };
    let mut paced = None;
    loop {
        let frame = game.begin_frame();
        game.menu_keys(&frame);
        game.turn_view(&frame);
        let driven = game.drive_step(&frame);
        game.move_player(&frame, &driven);
        let lean = game.lean(&frame);
        let (world_dt, feet, using) = game.use_and_traces(&frame, &driven);
        game.use_held(&frame, &driven, world_dt, feet, using);
        let (view_position, in_sights, shake) = game.aim_view(&driven, feet, lean);
        game.work_weapons(&frame, &driven, view_position, in_sights, world_dt);
        game.tick_world(&frame, feet, using, world_dt);
        game.handle_events();
        let lost = game.follow_scripts();
        let asked = game.interface_words();
        if asked.quit {
            return Ok(());
        }
        game.save_and_load(frame.paused, asked.save_named, asked.load_named).await?;
        if asked.leave && game.leave_to_menu().await? {
            return Ok(());
        }
        let (body, listener) = game.work_doors(&frame, using);
        game.loop_sounds(&frame, listener);
        game.touch_triggers(body);
        game.hurry_scene(&frame, &driven, lean);
        game.developer_keys().await;
        game.show_film().await;
        game.change_level().await?;
        let shot: Shot = game.shot(&frame, lean, shake);
        let (scripted, zoom) = (shot.scene_view.is_some(), shot.zoom);
        let view = Camera3D { position: shot.view.position, target: shot.view.target, up: shot.view.up, fovy: shot.view.fovy, ..Default::default() };
        let (sim_done, world_done) = game.draw_world(&frame, shot);
        game.draw_interface(&frame, scripted, zoom, lost, &view);
        if game.end_frame(&frame, sim_done, world_done)? {
            return Ok(());
        }
        crate::background::pace(&mut paced);
        next_frame().await;
    }
}
