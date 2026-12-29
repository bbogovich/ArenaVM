//! Saved games: writing and reading them, and putting a level back as it was.
use super::level::{apply_collision, arrival_camera, dress_new_bodies, load_level, seed_random, show_loading, Level};
use super::{Camera, Game};
use crate::arena::rows::{self, Moves};
use crate::arena::script::savestate::Save;
use crate::assets::Assets;
use crate::movement::FixedClock;
use anyhow::Result;
use macroquad::prelude::*;

/// Where the question about deleting a save has its name, on the 640x480 page.
const ASKED: (f32, f32) = (210., 240.);

pub(super) fn write_save(level: &Level, map: &str, camera: &Camera, flying: bool, kept: &std::collections::BTreeMap<String, crate::arena::script::savestate::Save>, name: &str) -> Result<()> {
    let mut save = capture(level, map, camera, flying);
    save.kept.clone_from(kept);
    crate::arena::script::savestate::write(&save, name)?;
    Ok(())
}

pub(super) fn capture(level: &Level, map: &str, camera: &Camera, flying: bool) -> crate::arena::script::savestate::Save {
    let feet = level.player.as_ref().filter(|_| !flying).map_or(camera.position, |p| p.feet);
    let doors = level.movers.doors.iter().map(|d| (d.position, d.state_code(), d.state_remaining(), d.locked, d.requested)).collect();
    let mut save = crate::arena::script::savestate::capture(&level.world, level.vm.as_ref(), map, feet, camera.yaw, camera.pitch, doors);
    save.door_settings = level.movers.doors.iter().map(|d| (d.wait, d.noise.clone())).collect();
    save.door_moves = level.movers.doors.iter().map(|d| d.glide.map_or(d.moved, |g| g.to).to_array()).collect();
    save
}

/// Read a saved game and find its map. When that can't be done the log says why in full, and what is
/// returned is short enough for the screen.
pub(super) fn load_save(maps: &[String], name: &str) -> Result<(usize, Save), String> {
    let short = |why: &str| format!("Can't load {name}: {why}");
    let save = crate::arena::script::savestate::read(name).map_err(|error| {
        println!("Save {name}: {error:#}");
        let missing = error.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound);
        if missing { "No saved game to load".to_owned() } else { short("it can't be read") }
    })?;
    let Some(index) = maps.iter().position(|m| *m == save.map) else {
        println!("Save {name}: no map named {}", save.map);
        return Err(short("its level isn't in the game"));
    };
    Ok((index, save))
}

/// Coming back to a kept level: it is as it was left, with the player at the arrival spot and
/// the spot's thread run, carrying what the player carries now (applied after this). Whether
/// the original keeps a level this way isn't documented; the scripts expect it (EF2's Enterprise
/// decks set themselves up from scratch in `main` and handle a return in their arrival thread,
/// and call `dontSaveOrientation` before leaving), so it is assumed. So is when kept levels are
/// dropped: at a change after `noIntermission`. EF2's scripts call that at every change from the
/// Enterprise to a mission and at none within a visit, so each visit sets its decks up afresh, and
/// one deck is come back to even though the mission number has moved on (visit 4's bridge).
pub(super) fn return_to(level: &mut Level, assets: &mut Assets, save: &crate::arena::script::savestate::Save, camera: &mut Camera) {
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
    *camera = arrival_camera(level);
    if let (Some(player), Some(feet)) = (&mut level.player, feet) {
        player.feet = feet;
        player.velocity = Vec3::ZERO;
    }
}

pub(super) fn restore(level: &mut Level, assets: &mut Assets, save: &crate::arena::script::savestate::Save, camera: &mut Camera) {
    crate::arena::script::savestate::apply(save, &mut level.world, level.vm.as_mut(), assets);
    seed_random(level);
    for (door, state) in level.movers.doors.iter_mut().zip(&save.doors) {
        door.position = state.0;
        door.set_state(state.1, state.2);
        door.locked = state.3;
        door.requested = state.4;
    }
    for (door, moved) in level.movers.doors.iter_mut().zip(&save.door_moves) {
        (door.moved, door.glide) = (Vec3::from_array(*moved), None);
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

/// Delete the save the player agreed to. When it can't be done the log says why in full, and what is
/// returned is short enough for the screen.
fn delete_save(name: &str) -> Option<String> {
    let error = crate::arena::script::savestate::delete(name).err()?;
    println!("Save {name} not deleted: {error:#}");
    let kind = error.downcast_ref::<std::io::Error>().map(std::io::Error::kind);
    let why = match kind {
        Some(std::io::ErrorKind::NotFound) => "it isn't there any more",
        Some(std::io::ErrorKind::PermissionDenied) => "it isn't allowed",
        _ => "its file can't be removed",
    };
    Some(format!("Can't delete {name}: {why}"))
}

/// What ArenaVM adds to the game's screens of saved games, in a level and in the main menu alike:
/// the list, and on the question about deleting one, its name. Returns the save picked, and whether
/// to save rather than load.
pub(super) fn save_screen(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, input: &crate::input::Input) -> Option<(String, bool)> {
    if let Some(name) = ui.asked_about().map(str::to_owned) {
        ui.draw_listed(assets, &name, ASKED.0, ASKED.1, YELLOW);
    }
    let saving = ui.save_list()?;
    if let Some(name) = ui.rows.doomed() {
        ui.rows.said = delete_save(&name);
    }
    save_rows(ui, assets, input, saving).map(|name| (name, saving))
}

/// The saved games as a list on the page. Returns the one picked; when saving, a new one is offered.
fn save_rows(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, input: &crate::input::Input, saving: bool) -> Option<String> {
    let mut names = crate::arena::script::savestate::list();
    if saving {
        let next = (1..).map(|n| format!("save{n:03}")).find(|n| !names.contains(n)).unwrap_or_default();
        names.insert(0, next);
    }
    let (mx, my) = mouse_position();
    let keys = ui.rows.keys;
    let picked = ui.rows.update(
        names.len(),
        &Moves {
            up: keys && input.ui(KeyCode::Up),
            down: keys && input.ui(KeyCode::Down),
            pick: keys && input.ui(KeyCode::Enter),
            wheel: mouse_wheel().1,
            pointer: (mx * 640. / screen_width(), my * 480. / screen_height()),
            click: is_mouse_button_pressed(MouseButton::Left),
            time: get_time(),
        },
    );
    let at = ui.rows.at();
    ui.rows.listed(names.len(), names.get(at).filter(|_| !(saving && at == 0)).cloned());
    if names.is_empty() {
        ui.draw_listed(assets, "No saved games", rows::LEFT, rows::TOP, WHITE);
    }
    let showing = ui.rows.showing(names.len());
    if showing.len() < names.len() {
        let places = format!("{} to {} of {}", showing.start + 1, showing.end, names.len());
        ui.draw_listed(assets, &places, rows::LEFT, rows::TOP - rows::PITCH, LIGHTGRAY);
    }
    for (line, at) in showing.enumerate() {
        let name = &names[at];
        let label = if saving && at == 0 { format!("New save: {name}") } else { name.clone() };
        let colour = if at == ui.rows.at() { YELLOW } else { WHITE };
        ui.draw_listed(assets, &label, rows::LEFT, rows::TOP + line as f32 * rows::PITCH, colour);
    }
    if let Some(said) = ui.rows.said.clone() {
        ui.draw_listed(assets, &said, rows::LEFT, rows::TOP + rows::SHOWN as f32 * rows::PITCH + 8., ORANGE);
    }
    picked.map(|at| names[at].clone())
}

impl Game {
    /// Whether the player has lost, a moment ago, in a game that has no screen of its own for it.
    pub(super) fn may_begin_again(&self) -> bool {
        let world = &self.level.world;
        world.rules.level_scripts.is_some() && world.rules.screens.failure.is_none() && self.travel.dead_since.is_some_and(|since| world.time - since > 2.)
    }

    /// The quick keys, then the save and the load asked for.
    pub(super) async fn save_and_load(&mut self, paused: bool, mut save_named: Option<String>, mut load_named: Option<String>) -> Result<()> {
        if self.ui.bindings.pressed(&self.hands.input, "ui_quicksave") && !paused {
            save_named = Some("quick".to_owned());
        }
        if self.ui.bindings.pressed(&self.hands.input, "ui_quickload") && !paused {
            load_named = Some("quick".to_owned());
        }
        if std::mem::take(&mut self.travel.again) {
            // The last save of this run, or the level from its beginning when there is none.
            if crate::arena::script::savestate::list().contains(&self.travel.last_save) {
                load_named = Some(self.travel.last_save.clone());
            } else {
                self.travel.pending = Some(self.index);
            }
        }
        if let Some(name) = save_named {
            if crate::arena::script::savestate::blocked(&self.level.world) {
                self.notice = Some(("Can't save during a scene or a puzzle".to_owned(), self.level.world.time + 2.));
            } else {
                match write_save(&self.level, &self.maps[self.index], &self.camera, self.flying, &self.travel.kept, &name) {
                    Ok(()) => {
                        self.travel.last_save = name;
                        self.notice = Some(("Game saved".to_owned(), self.level.world.time + 2.));
                    }
                    Err(error) => self.notice = Some((format!("Save failed: {error:#}"), self.level.world.time + 4.)),
                }
            }
        }
        if let Some(name) = load_named {
            let name = if name.is_empty() { crate::arena::script::savestate::list().first().cloned().unwrap_or_default() } else { name };
            match load_save(&self.maps, &name) {
                Ok((found, save)) => {
                    self.ui.stack.clear();
                    self.enter_save(found, &save).await?;
                    self.stance.clock = FixedClock::default();
                    self.travel.pending = None;
                }
                Err(why) if self.ui.save_list() == Some(false) => self.ui.rows.said = Some(why),
                Err(why) => self.notice = Some((why, self.level.world.time + 3.)),
            }
        }
        Ok(())
    }

    /// Load a saved game's level and put it as saved.
    pub(super) async fn enter_save(&mut self, found: usize, save: &Save) -> Result<()> {
        self.index = found;
        show_loading(&mut self.ui, &mut self.assets, &self.maps[self.index]).await;
        super::newgame::keep_skill(&mut self.ui.settings, save);
        self.level = load_level(&mut self.assets, &self.maps[self.index], self.ui.settings.number(super::newgame::SKILL), self.ui.settings.number(super::newgame::HANDICAP))?;
        self.audio.load(&mut self.assets, &self.maps[self.index], &self.level.scene.map);
        restore(&mut self.level, &mut self.assets, save, &mut self.camera);
        self.travel.kept.clone_from(&save.kept);
        self.flying = self.level.player.is_none();
        self.travel.dead_since = None;
        Ok(())
    }
}
