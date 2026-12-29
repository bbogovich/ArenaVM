//! The menus: the main menu, the list of maps, a controller on a screen, and what screens ask for.
use super::checks::Presses;
use super::newgame::choose_start;
use super::saves::{load_save, save_screen};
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

/// The keys and a controller on the top menu. A list of saves takes Up, Down and Enter itself until
/// Right goes to the screen's buttons; Left comes back.
pub(super) fn menu_pad(ui: &mut crate::arena::ui::Ui, input: &crate::input::Input) {
    let listing = ui.save_list().is_some();
    ui.rows.keys = listing && !ui.on_button();
    if ui.rows.keys {
        if input.ui(KeyCode::Right) {
            ui.to_buttons();
        }
        return;
    }
    if listing && input.ui(KeyCode::Left) {
        ui.clear_focus();
        return;
    }
    let moves = [(KeyCode::Up, 0., -1.), (KeyCode::Down, 0., 1.), (KeyCode::Left, -1., 0.), (KeyCode::Right, 1., 0.)];
    for (key, dx, dy) in moves {
        // Arrow keys are the same moves, as the keyboard has them too.
        if input.ui(key) {
            ui.navigate(dx, dy);
        }
    }
    // Enter, or the controller's A.
    if input.ui(KeyCode::Enter) {
        ui.press();
    }
}

/// The screen a game opens on, where it has one.
pub(super) const MAIN_MENU: &str = "main";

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
    ui: &mut crate::arena::ui::Ui, assets: &mut Assets, audio: &mut crate::audio::Audio, maps: &[String], hooks: &mut Presses, capture: Option<&std::path::Path>,
) -> MenuChoice {
    crate::background::show_pointer(true);
    ui.stack.clear();
    ui.clear_focus();
    if !ui.push(assets, MAIN_MENU) {
        return choose_start(assets, ui, maps, None, false, None).await.map_or(MenuChoice::Quit, MenuChoice::Map);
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
        crate::arena::options::sync(ui, &mut audio.settings);
        if let Some((name, false)) = save_screen(ui, assets, &input) {
            match load_save(maps, &name) {
                Ok((found, save)) => {
                    ui.stack.clear();
                    return MenuChoice::Load(found, Box::new(save));
                }
                Err(why) => ui.rows.said = Some(why),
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
                // A screen's way to the list of maps; `Escape` on it comes back.
                "maps" => {
                    // The key or click that asked for it is still down in this frame.
                    next_frame().await;
                    if let Some(found) = choose_start(assets, ui, maps, None, true, Some((&mut *hooks, capture))).await {
                        ui.stack.clear();
                        return MenuChoice::Map(found);
                    }
                    ui.clear_focus();
                }
                _ => {}
            }
        }
        if ui.stack.is_empty() {
            ui.push(assets, MAIN_MENU);
        }
        if !grabbing && (input.escape() || input.pad_pressed("B")) && ui.stack.len() > 1 {
            ui.stack.pop();
            ui.clear_focus();
        }
        save_pressed(hooks, capture);
        crate::background::pace(&mut paced);
        next_frame().await;
    }
}

/// A plain list: arrows or wheel move, Enter or click opens. Typing narrows it by name. A counted run
/// ends it after that many frames with nothing chosen, on the frame `look` saves a picture of. The
/// first `heads` rows are not maps. The rows are in the game's letters where it has some for lists.
pub(super) async fn choose_map(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, maps: &[String], heads: usize, start: usize, look: Option<(u64, Option<&std::path::Path>)>, back: bool, mut script: Script<'_>) -> Option<usize> {
    let mut frames = 0;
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
        // `ARENAVM_PRESS`'s clock runs on here, for `Escape` and `capture`.
        let mut escape = is_key_pressed(KeyCode::Escape);
        if let Some((hooks, _)) = script.as_mut() {
            hooks.advance(get_frame_time().clamp(0., 0.1));
            escape |= hooks.pressed("Escape");
        }
        if back && escape {
            return None;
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
        let pitch = ui.list_pitch(assets).max(24.);
        let rows = ((screen_height() - 110.) / pitch).max(1.) as i32;
        let first = (at - rows / 2).clamp(0, (shown.len() as i32 - rows).max(0));
        for (row, &i) in shown.iter().skip(first as usize).take(rows as usize).enumerate() {
            let y = 104. + row as f32 * pitch;
            let hit = mouse_position().1 > y - pitch * 0.75 && mouse_position().1 <= y + pitch * 0.25;
            if hit && is_mouse_button_pressed(MouseButton::Left) {
                return Some(i);
            }
            let colour = if i == selected { YELLOW } else { LIGHTGRAY };
            ui.draw_row(assets, &maps[i], 42., y, colour);
        }
        if is_key_pressed(KeyCode::Enter) && !shown.is_empty() {
            return Some(selected);
        }
        frames += 1;
        if let Some((_, capture)) = look.filter(|(limit, _)| frames >= *limit) {
            if let Some(Err(error)) = capture.map(crate::render::save_capture) {
                eprintln!("Capture: {error:#}");
            }
            println!("At the end: the list of {} maps, no level loaded", maps.len() - heads);
            return None;
        }
        if let Some((hooks, capture)) = script.as_ref() {
            save_pressed(hooks, *capture);
        }
        next_frame().await;
    }
}

/// `ARENAVM_PRESS` and `--capture`'s file, for a screen the main menu opens.
pub(super) type Script<'a> = Option<(&'a mut Presses, Option<&'a std::path::Path>)>;

/// The picture a `capture` press asks for in the main menu, with its time in its name.
fn save_pressed(hooks: &Presses, capture: Option<&std::path::Path>) {
    let Some(path) = capture.filter(|_| hooks.pressed("capture")) else { return };
    let path = format!("{}-menu-{:05.1}.png", path.with_extension("").display(), hooks.clock());
    if let Err(error) = crate::render::save_capture(path.as_ref()) {
        eprintln!("Capture {path}: {error:#}");
    }
}

/// This run's latest save, or no name, which loads the newest, when there is none or it was deleted.
fn last_save(latest: &str, saves: &[String]) -> String {
    saves.iter().find(|name| *name == latest).cloned().unwrap_or_default()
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
                "ui_loadlastsave" => load_named = Some(last_save(&self.travel.last_save, &crate::arena::script::savestate::list())),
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
        match main_menu(&mut self.ui, &mut self.assets, &mut self.audio, &self.maps, &mut self.checks.hooks, self.args.capture.as_deref()).await {
            MenuChoice::Quit => return Ok(true),
            MenuChoice::Map(found) => self.travel.pending = Some(found),
            MenuChoice::Load(found, save) => self.enter_save(found, &save).await?,
        }
        // What was pressed in the menu, if it is still held, shouldn't also act in the level.
        self.hands.was_open = true;
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::ui::{parse, Ui};

    /// A page with a list of saves: Back, then the buttons for the current row.
    const LIST: &str = "menu \"loadgame\" 640 480 NONE 0
resource
Button
{
name \"back\"
rect 435 428 96 32
stuffcommand \"popmenu 1\"
}
resource
Button
{
name \"erase\"
rect 423 381 123 16
stuffcommand \"showmenu deletesavegame\"
}
resource
Button
{
name \"pick\"
rect 423 401 123 26
stuffcommand \"globalwidgetcommand loadgamelist activate\\n\"
}
end.
";
    const ASK: &str = "menu \"deletesavegame\" 640 480 NONE 0
resource
Button
{
name \"yes\"
rect 258 288 123 26
stuffcommand \"ui_deletesavegame;popmenu 0\\n\"
}
resource
Button
{
name \"no\"
rect 258 317 123 26
stuffcommand \"popmenu 0\"
}
end.
";
    const PLAIN: &str = "menu \"plain\" 640 480 NONE 0
resource
Button
{
name \"first\"
rect 10 10 50 20
stuffcommand \"pushmenu loadgame\"
}
resource
Button
{
name \"second\"
rect 10 40 50 20
stuffcommand \"map somewhere\"
}
end.
";

    fn screens(first: &str) -> (Ui, Assets) {
        let (mut ui, mut assets) = (Ui::default(), Assets::fixture());
        for text in [LIST, ASK, PLAIN] {
            ui.put(parse(text, &mut |_| None));
        }
        assert!(ui.push(&mut assets, first));
        (ui, assets)
    }

    /// One frame of a menu, as both loops have it: the keys, then drawing, which works what was
    /// pressed, then the commands. Returns what the interface handed back.
    fn frame(ui: &mut Ui, assets: &mut Assets, key: &str) -> Vec<Vec<String>> {
        let mut input = crate::input::Input::default();
        input.script(&[key.to_owned()]);
        menu_pad(ui, &input);
        ui.work_pressed();
        let mut out = Vec::new();
        for command in std::mem::take(&mut ui.commands) {
            ui.run(assets, &command, &mut out);
        }
        out
    }

    fn top(ui: &Ui) -> &str {
        ui.stack.last().map_or("", |m| m.name.as_str())
    }

    #[test]
    fn enter_presses_the_current_button_of_a_menu() {
        for key in ["Enter", "PadA"] {
            let (mut ui, mut assets) = screens("plain");
            frame(&mut ui, &mut assets, "Down");
            frame(&mut ui, &mut assets, "Down");
            assert_eq!(frame(&mut ui, &mut assets, key), [["map", "somewhere"]], "{key}");
        }
        let (mut ui, mut assets) = screens("plain");
        assert!(frame(&mut ui, &mut assets, "Enter").is_empty() && ui.on_button(), "with none current it goes to the first");
    }

    #[test]
    fn a_press_does_nothing_on_the_menu_it_opens() {
        let (mut ui, mut assets) = screens("plain");
        frame(&mut ui, &mut assets, "Down");
        frame(&mut ui, &mut assets, "Enter");
        assert_eq!(top(&ui), "loadgame");
        assert!(!ui.on_button());
        assert!(frame(&mut ui, &mut assets, "").is_empty());
        assert_eq!((top(&ui), ui.rows.pressed), ("loadgame", false));
    }

    #[test]
    fn the_lists_buttons_are_reached_with_right_and_act_on_the_current_row() {
        let (mut ui, mut assets) = screens("loadgame");
        ui.rows.listed(3, Some("two".into()));
        frame(&mut ui, &mut assets, "Enter");
        assert!(ui.rows.keys && !ui.rows.pressed && !ui.on_button(), "the list takes Enter itself");
        frame(&mut ui, &mut assets, "Right");
        assert!(ui.on_button());
        frame(&mut ui, &mut assets, "Enter");
        assert!(ui.rows.pressed && !ui.rows.keys, "the button, and not the row as well");
        frame(&mut ui, &mut assets, "Right");
        frame(&mut ui, &mut assets, "Left");
        assert!(!ui.on_button());
        frame(&mut ui, &mut assets, "Down");
        assert!(ui.rows.keys, "back on the list");
    }

    #[test]
    fn delete_asks_first_and_only_yes_deletes() {
        let ask = |answer: &[&str]| {
            let (mut ui, mut assets) = screens("loadgame");
            ui.rows.listed(3, Some("two".into()));
            for key in ["Right", "Up", "Enter"] {
                frame(&mut ui, &mut assets, key);
            }
            assert_eq!((top(&ui), ui.asked_about()), ("deletesavegame", Some("two")));
            assert_eq!(ui.rows.doomed(), None);
            for key in answer {
                frame(&mut ui, &mut assets, key);
            }
            assert_eq!(top(&ui), "loadgame", "either way the list is back");
            ui.rows.doomed()
        };
        assert_eq!(ask(&["Down", "Enter"]).as_deref(), Some("two"));
        assert_eq!(ask(&["Down", "Down", "Enter"]), None);
        // The word alone, with no question asked, does nothing.
        let (mut ui, mut assets) = screens("loadgame");
        ui.rows.listed(3, Some("two".into()));
        ui.run(&mut assets, "ui_deletesavegame", &mut Vec::new());
        assert_eq!(ui.rows.doomed(), None);
    }

    #[test]
    fn with_nothing_chosen_the_buttons_do_nothing() {
        let (mut ui, mut assets) = screens("loadgame");
        ui.rows.listed(0, None);
        for key in ["Right", "Up", "Up", "Enter"] {
            frame(&mut ui, &mut assets, key);
        }
        assert_eq!((top(&ui), ui.rows.pressed), ("", false), "Back is the only button left");
        let (mut ui, mut assets) = screens("loadgame");
        ui.rows.listed(1, None);
        ui.run(&mut assets, "showmenu deletesavegame", &mut Vec::new());
        assert_eq!(top(&ui), "loadgame", "a new save can't be deleted");
    }

    #[test]
    fn the_last_save_is_the_newest_once_it_is_deleted() {
        let saves = ["b".to_owned(), "a".to_owned()];
        assert_eq!(last_save("a", &saves), "a");
        assert_eq!(last_save("c", &saves), "");
        assert_eq!(last_save("", &saves), "");
    }
}
