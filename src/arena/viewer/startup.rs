//! Start-up: the map or saved game asked for, or the main menu's choice, and its level loaded.
use super::checks::{Checks, Presses};
use super::level::{arrival_camera, load_level, show_loading};
use super::menus::{main_menu, MenuChoice, MAIN_MENU};
use super::newgame::{choose_start, keep_skill, HANDICAP, SKILL};
use super::saves::{load_save, restore};
use super::{Camera, Game, Hands, Screen, Sounds, Stance, Travel};
use crate::arena::Args;
use crate::assets::Assets;
use crate::movement::FixedClock;
use anyhow::{Context, Result};
use macroquad::prelude::*;

/// What a start with no map named opens on.
#[derive(Debug, PartialEq)]
enum Opening {
    /// The main menu, or the list of maps where the game has none.
    Menu,
    /// That list, for so many frames.
    ListFor(u64),
    FirstMap,
}

/// A counted run has no one to use a main menu, so it goes to the first map; a game with no main menu
/// opens on its list of maps as it would for a player.
fn opening(frames: Option<u64>, main_menu: bool) -> Opening {
    match frames {
        None => Opening::Menu,
        Some(_) if main_menu => Opening::FirstMap,
        Some(frames) => Opening::ListFor(frames),
    }
}

impl Game {
    /// Everything up to the first frame. `None` when the player quits at the main menu.
    pub(super) async fn start(mut assets: Assets, args: Args) -> Result<Option<Game>> {
        crate::arena::crash::install();
        // `ARENAVM_CRASH_AT=<seconds>` panics then, to check the crash report.
        let crash_at = std::env::var("ARENAVM_CRASH_AT").ok().and_then(|s| s.trim().parse::<f32>().ok());
        let maps = crate::arena::maps(&assets);
        anyhow::ensure!(!maps.is_empty(), "No maps in the game data");
        let chosen = args
            .map
            .as_ref()
            .map(|m| m.split('$').next().unwrap_or(m))
            .map(|m| maps.iter().position(|n| n == m).with_context(|| format!("No map named {m}")))
            .transpose()?;
        // `--map name$spot` arrives at a named player start, as a level change can.
        let arrive_at = args.map.as_ref().and_then(|m| m.split_once('$')).map(|(_, s)| s.to_owned()).unwrap_or_default();
        let mut ui = crate::arena::ui::Ui::load(&mut assets);
        let mut audio = crate::audio::Audio::new(args.no_audio || args.frames.is_some(), None);
        crate::arena::options::at_start();
        crate::arena::options::sync(&mut ui, &mut audio.settings);
        let mut start_save = None;
        // `ARENAVM_LOAD=<save>` starts from a saved game (`auto`, `quick`, a slot), for checks.
        let loaded = std::env::var("ARENAVM_LOAD").ok().and_then(|name| load_save(&maps, name.trim()).ok());
        let mut hooks = Presses::from_env();
        let Some(film_frames) = super::startfilm::show(&mut assets, &mut audio, &mut hooks, &args, loaded.is_some()).await? else { return Ok(None) };
        let index = match chosen {
            _ if loaded.is_some() => {
                let (index, save) = loaded.expect("checked");
                start_save = Some(save);
                index
            }
            Some(index) => index,
            None => match opening(args.frames, ui.menu(&mut assets, MAIN_MENU).is_some()) {
                Opening::FirstMap => 0,
                Opening::ListFor(frames) => match choose_start(&mut assets, &mut ui.settings, &maps, Some((frames, args.capture.as_deref())), false).await {
                    Some(index) => index,
                    None => return Ok(None),
                },
                Opening::Menu => match main_menu(&mut ui, &mut assets, &mut audio, &maps, &mut hooks, args.capture.as_deref()).await {
                    MenuChoice::Quit => return Ok(None),
                    MenuChoice::Map(index) => index,
                    MenuChoice::Load(index, save) => {
                        start_save = Some(*save);
                        index
                    }
                },
            },
        };
        show_loading(&mut ui, &mut assets, &maps[index]).await;
        let name = if arrive_at.is_empty() { maps[index].clone() } else { format!("{}${arrive_at}", maps[index]) };
        // `ARENAVM_SKILL=0` to `2` plays this run on that skill and keeps nothing, for checks.
        for (name, variable) in [(SKILL, "ARENAVM_SKILL"), (HANDICAP, "ARENAVM_HANDICAP")] {
            if let Ok(value) = std::env::var(variable) {
                ui.settings.passing.insert(name.into(), value.trim().to_owned());
            }
        }
        if let Some(save) = &start_save {
            keep_skill(&mut ui.settings, save);
        }
        let mut level = load_level(&mut assets, &name, ui.settings.number(SKILL), ui.settings.number(HANDICAP))?;
        audio.load(&mut assets, &maps[index], &level.scene.map);
        let mut camera = arrival_camera(&level);
        let mut flying = level.player.is_none() || args.fly;
        if let Some([x, y, z, yaw, pitch]) = args.at {
            camera = Camera { position: vec3(x, y, z), yaw: yaw.to_radians(), pitch: pitch.to_radians() };
            flying = true;
        }
        let captured = args.capture.is_none() && args.frames.is_none();
        ui.huds.extend(crate::games::active().rules.screens.health.map(str::to_owned));
        // For checks with no hands on the controls: start with a weapon, hold the trigger, open a
        // menu. ARENAVM_GIVE takes several weapons separated by commas.
        if let Ok(paths) = std::env::var("ARENAVM_GIVE") {
            for path in paths.split(',') {
                crate::arena::script::arsenal::give_weapon(&mut level.world, &mut assets, path.trim());
            }
            level.world.arsenal.current = Some(0);
        }
        let checks = Checks::from_env(crash_at, hooks);
        let view_fov = std::env::var("ARENAVM_FOV").ok().and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(75.);
        if let Ok(menu) = std::env::var("ARENAVM_MENU") {
            ui.push(&mut assets, &menu);
        }
        let mut travel = Travel::default();
        if let Some(save) = start_save.take() {
            restore(&mut level, &mut assets, &save, &mut camera);
            travel.kept.clone_from(&save.kept);
        }
        Ok(Some(Game {
            assets,
            args,
            ui,
            audio,
            maps,
            index,
            level,
            camera,
            flying,
            time: 0.,
            frames_drawn: film_frames,
            status: String::new(),
            notice: None,
            developer: false,
            hands: Hands {
                input: Default::default(),
                prefs: Default::default(),
                look: Default::default(),
                captured,
                had_pad: false,
                // As if from a menu: what was pressed there, if still held, shouldn't act in the level.
                was_open: true,
                game_paused: false,
            },
            stance: Stance {
                clock: FixedClock::default(),
                crouched: false,
                eye_drop: 0.,
                ladder_release: 0.,
                lean: 0.,
                voice: Default::default(),
            },
            travel,
            sounds: Sounds { last_voice: (String::new(), -1.), loop_names: Default::default(), looping: Vec::new() },
            screen: Screen {
                subtitles: Default::default(),
                script_huds: Vec::new(),
                view_fov,
                player_fovy: view_fov.to_radians(),
                fullbright: false,
                frame_ms: 0.,
                kept_at: f32::NEG_INFINITY,
            },
            checks,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R-EF-001 TC-2: with no map named, a game with no main menu opens on its list of maps, a
    /// counted run too; no level is loaded unasked.
    #[test]
    fn a_game_with_no_main_menu_opens_on_its_list_of_maps() {
        assert_eq!(opening(None, false), Opening::Menu);
        assert_eq!(opening(Some(60), false), Opening::ListFor(60));
        assert_eq!(opening(None, true), Opening::Menu);
        assert_eq!(opening(Some(60), true), Opening::FirstMap);
    }
}
