//! The menus: the main menu, the list of maps, a controller on a screen, and what screens ask for.
use super::checks::Presses;
use super::saves::{load_save, save_rows};
use super::Game;
use crate::arena::script::savestate::Save;
use crate::assets::Assets;
use anyhow::Result;
use macroquad::prelude::*;

/// What the screens and scripts asked for this frame that the loop acts on.
pub(super) struct Asked {
    pub(super) quit: bool,
    /// Back to the main menu.
    pub(super) leave: bool,
    pub(super) load_named: Option<String>,
    pub(super) save_named: Option<String>,
}

/// A controller on the top menu. The lists of saves take their own moves.
pub(super) fn menu_pad(ui: &mut crate::arena::ui::Ui, input: &crate::input::Input) {
    let on_list = ui.stack.last().is_some_and(|m| m.name == "loadgame" || crate::games::active().rules.screens.save == Some(m.name.as_str()));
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

pub(super) enum MenuChoice {
    Quit,
    Map(usize),
    /// A saved game that has been read, and which map it is on.
    Load(usize, Box<Save>),
}

/// Clicks and hovers on the game's screens. They play while the game is paused.
pub(super) fn menu_sounds(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, audio: &crate::audio::Audio) {
    for sound in std::mem::take(&mut ui.sounds) {
        let path = crate::arena::script::world::sound_path(&sound);
        match assets.read(&path).map(std::sync::Arc::<[u8]>::from).and_then(|bytes| audio.menu_sound(bytes)) {
            Ok(Some(sink)) => sink.detach(),
            Ok(None) => {}
            Err(error) => eprintln!("Menu sound {path}: {error:#}"),
        }
    }
}

/// The game's main menu, with no level behind it. A save that can't be read is said so on the list,
/// which stays.
pub(super) async fn main_menu(
    ui: &mut crate::arena::ui::Ui, assets: &mut Assets, audio: &crate::audio::Audio, maps: &[String], hooks: &mut Presses, capture: Option<&std::path::Path>,
) -> MenuChoice {
    macroquad::input::show_mouse(true);
    ui.stack.clear();
    ui.clear_focus();
    if !ui.push(assets, "main") {
        return MenuChoice::Map(choose_map(maps, 0).await);
    }
    let prefs = crate::preferences::Preferences::default();
    let mut input = crate::input::Input::default();
    let mut paced = None;
    loop {
        clear_background(BLACK);
        input.update(&prefs, crate::platform::window_focused());
        hooks.advance(get_frame_time().clamp(0., 0.1));
        input.script(hooks.now());
        let grabbing = ui.capture(&input);
        if !grabbing {
            menu_pad(ui, &input);
        }
        ui.draw_menus_only(assets, &crate::arena::ui::Stats::default());
        menu_sounds(ui, assets, audio);
        if ui.stack.last().is_some_and(|m| m.name == "loadgame") {
            if let Some(name) = save_rows(ui, assets, &input, false) {
                match load_save(maps, &name) {
                    Ok((found, save)) => {
                        ui.stack.clear();
                        return MenuChoice::Load(found, Box::new(save));
                    }
                    Err(why) => ui.rows.said = Some(why),
                }
            }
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
        if !grabbing && (input.escape() || input.pad_pressed("B")) && ui.stack.len() > 1 {
            ui.stack.pop();
            ui.clear_focus();
        }
        if let Some(path) = capture.filter(|_| hooks.pressed("capture")) {
            let path = format!("{}-menu-{:05.1}.png", path.with_extension("").display(), hooks.clock());
            if let Err(error) = crate::render::save_capture(path.as_ref()) {
                eprintln!("Capture {path}: {error:#}");
            }
        }
        crate::background::pace(&mut paced);
        next_frame().await;
    }
}

/// A plain list: arrows or wheel move, Enter or click opens. Typing narrows it by name.
pub(super) async fn choose_map(maps: &[String], start: usize) -> usize {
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

impl Game {
    /// Run the commands the scripts and the interface gave.
    pub(super) fn interface_words(&mut self) -> Asked {
        // Words from the scripts and the interface.
        let mut asked = Vec::new();
        let before = self.ui.stack.iter().map(|m| std::rc::Rc::as_ptr(m)).collect::<Vec<_>>();
        for command in std::mem::take(&mut self.level.world.ui_commands) {
            self.ui.run(&mut self.assets, &command, &mut asked);
        }
        let shown = self.ui.stack.iter().filter(|m| !before.contains(&std::rc::Rc::as_ptr(m))).map(|m| m.name.clone()).collect::<Vec<_>>();
        self.ui.scripted.extend(shown);
        for command in std::mem::take(&mut self.ui.commands) {
            self.ui.run(&mut self.assets, &command, &mut asked);
        }
        let mut quit = false;
        let mut load_named: Option<String> = None;
        let mut leave = false;
        let mut save_named: Option<String> = self.travel.drive_save.take();
        for words in asked {
            match words[0].to_ascii_lowercase().as_str() {
                "map" => {
                    if let Some(found) = words.get(1).and_then(|m| self.maps.iter().position(|n| n.eq_ignore_ascii_case(m))) {
                        self.ui.stack.clear();
                        self.travel.pending = Some(found);
                    }
                }
                "quit" => quit = true,
                "disconnect" => leave = true,
                "ui_loadlastsave" => load_named = Some(self.travel.last_save.clone()),
                "ui_load" => load_named = words.get(1).cloned(),
                "ui_save" => {
                    save_named = words.get(1).cloned();
                    self.ui.stack.clear();
                }
                "ui_savegame" | "ui_autosavegame" => save_named = Some("auto".to_owned()),
                // A button that starts a level thread, as the credits' way back to the menu.
                "serverthreadtorun" => {
                    if let Some(thread) = words.get(1) {
                        self.level.world.run_thread(thread);
                    }
                }
                // `script thread name`, which a widget runs as the pointer comes and goes.
                "script" if words.get(1).is_some_and(|w| w.eq_ignore_ascii_case("thread")) => {
                    if let Some(thread) = words.get(2) {
                        self.level.world.run_thread(thread);
                    }
                }
                _ => {}
            }
        }
        Asked { quit, leave, load_named, save_named }
    }

    /// Leave the level for the main menu. Returns whether the program should end.
    pub(super) async fn leave_to_menu(&mut self) -> Result<bool> {
        if self.args.frames.is_some() {
            // A scripted run has no one to use the menu: say where it ended and stop.
            println!("At the end: {} at {:.1} s of play, disconnected to the menu", self.maps[self.index], self.level.world.time);
            return Ok(true);
        }
        self.ui.stack.clear();
        self.hands.look.release();
        self.audio.silence();
        self.audio.stop_over();
        match main_menu(&mut self.ui, &mut self.assets, &self.audio, &self.maps, &mut self.checks.hooks, self.args.capture.as_deref()).await {
            MenuChoice::Quit => return Ok(true),
            MenuChoice::Map(found) => self.travel.pending = Some(found),
            MenuChoice::Load(found, save) => self.enter_save(found, &save).await?,
        }
        Ok(false)
    }
}
