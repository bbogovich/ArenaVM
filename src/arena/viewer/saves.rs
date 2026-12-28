//! Saved games: writing and reading them, and putting a level back as it was.
use super::level::{apply_collision, arrival_camera, dress_new_bodies, load_level, seed_random, show_loading, Level};
use super::{Camera, Game};
use crate::arena::script::savestate::Save;
use crate::assets::Assets;
use crate::movement::FixedClock;
use anyhow::Result;
use macroquad::prelude::*;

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
    save
}

pub(super) fn load_save(maps: &[String], name: &str) -> Option<(usize, crate::arena::script::savestate::Save)> {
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
pub(super) fn save_rows(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, input: &crate::input::Input, saving: bool) -> Option<String> {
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

impl Game {
    /// The quick keys, then the save and the load asked for.
    pub(super) async fn save_and_load(&mut self, paused: bool, mut save_named: Option<String>, mut load_named: Option<String>) -> Result<()> {
        if self.ui.bindings.pressed(&self.hands.input, "ui_quicksave") && !paused {
            save_named = Some("quick".to_owned());
        }
        if self.ui.bindings.pressed(&self.hands.input, "ui_quickload") && !paused {
            load_named = Some("quick".to_owned());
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
            if let Some((found, save)) = load_save(&self.maps, &name) {
                self.ui.stack.clear();
                self.enter_save(found, &save).await?;
                self.stance.clock = FixedClock::default();
                self.travel.pending = None;
            } else {
                self.notice = Some(("No saved game to load".to_owned(), self.level.world.time + 3.));
            }
        }
        Ok(())
    }

    /// Load a saved game's level and put it as saved.
    pub(super) async fn enter_save(&mut self, found: usize, save: &Save) -> Result<()> {
        self.index = found;
        show_loading(&mut self.ui, &mut self.assets, &self.maps[self.index]).await;
        self.level = load_level(&mut self.assets, &self.maps[self.index])?;
        self.audio.load(&mut self.assets, &self.maps[self.index], &self.level.scene.map);
        restore(&mut self.level, &mut self.assets, save, &mut self.camera);
        self.travel.kept.clone_from(&save.kept);
        self.flying = self.level.player.is_none();
        self.travel.dead_since = None;
        Ok(())
    }
}
