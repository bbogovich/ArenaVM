//! The video and sound settings a game's own menu pages change. They are ArenaVM's own, kept where
//! they always were (`preferences.json`, `audio-settings.txt`); the screens see them as shared
//! settings, and what a screen changes is put back and saved in the same frame.

use std::collections::BTreeMap;

use crate::audio;
use crate::preferences::{Preferences, SIZES};

pub const FULLSCREEN: &str = "arenavm_fullscreen";
pub const WINDOW_SIZE: &str = "arenavm_windowsize";
pub const MUSIC: &str = "arenavm_music";
pub const EFFECTS: &str = "arenavm_effects";
pub const MUTE: &str = "arenavm_mute";

/// What this keeps between frames: the window's settings, and what the screens were last shown.
pub struct Kept {
    pub window: Preferences,
    shown: BTreeMap<String, String>,
}

impl Kept {
    pub fn new(window: Preferences) -> Self {
        Self { window, shown: BTreeMap::new() }
    }

    /// Put the settings as they stand where the screens read them.
    pub fn publish(&mut self, shared: &mut BTreeMap<String, String>, sound: &audio::Settings) {
        let on = |yes: bool| u8::from(yes).to_string();
        self.shown = [
            (FULLSCREEN, on(self.window.fullscreen)),
            (WINDOW_SIZE, self.window.resolution.to_string()),
            (MUSIC, format!("{:.2}", sound.music)),
            (EFFECTS, format!("{:.2}", sound.effects)),
            (MUTE, on(sound.muted)),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect();
        shared.clone_from(&self.shown);
    }

    /// Take what a screen has changed since it was shown. Says whether the sound's settings changed,
    /// and whether the window's did.
    pub fn take(&mut self, shared: &BTreeMap<String, String>, sound: &mut audio::Settings) -> (bool, bool) {
        let changed = |name: &str| shared.get(name).filter(|value| self.shown.get(name) != Some(value)).and_then(|v| v.trim().parse::<f32>().ok()).filter(|v| v.is_finite());
        let (mut heard, mut seen) = (false, false);
        if let Some(value) = changed(MUSIC) {
            (sound.music, heard) = (value.clamp(0., 1.), true);
        }
        if let Some(value) = changed(EFFECTS) {
            (sound.effects, heard) = (value.clamp(0., 1.), true);
        }
        if let Some(value) = changed(MUTE) {
            (sound.muted, heard) = (value != 0., true);
        }
        if let Some(value) = changed(FULLSCREEN) {
            (self.window.fullscreen, seen) = (value != 0., true);
        }
        if let Some(value) = changed(WINDOW_SIZE) {
            (self.window.resolution, seen) = ((value as usize).min(SIZES.len() - 1), true);
        }
        (heard, seen)
    }
}

/// Once a frame, where the running game's screens have these pages.
pub fn sync(ui: &mut crate::arena::ui::Ui, sound: &mut audio::Settings) {
    if !crate::games::active().rules.screens.options {
        return;
    }
    let kept = ui.kept.get_or_insert_with(|| Kept::new(Preferences::load()));
    let full = kept.window.fullscreen;
    let (heard, seen) = kept.take(&ui.settings.shared, sound);
    if heard {
        if let Err(error) = sound.save() {
            eprintln!("Sound settings: {error:#}");
        }
    }
    if seen {
        if let Err(error) = kept.window.save() {
            eprintln!("Window settings: {error:#}");
        }
        show(&kept.window, full != kept.window.fullscreen);
    }
    // Cmd+Return or the green button.
    crate::platform::sync_fullscreen(&mut kept.window);
    kept.publish(&mut ui.settings.shared, sound);
}

/// The window as it was left, once the player has set it.
pub fn at_start() {
    if !crate::games::active().rules.screens.options || !crate::preferences::path("preferences.json").exists() {
        return;
    }
    let window = Preferences::load();
    show(&window, window.fullscreen);
}

/// A run that must stay out of the way never takes the screen.
fn show(window: &Preferences, switch: bool) {
    if switch && crate::background::may_take_screen() {
        macroquad::prelude::set_fullscreen(window.fullscreen);
    }
    if !window.fullscreen {
        let (width, height) = SIZES[window.resolution];
        crate::platform::set_window_size(width, height);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC-6 (R-EF-009.C10): a change on a screen reaches the stores the engine reads.
    #[test]
    fn what_a_screen_changes_is_taken_into_the_engines_own_settings() {
        let (mut kept, mut sound, mut shared) = (Kept::new(Preferences::default()), audio::Settings::default(), BTreeMap::new());
        kept.publish(&mut shared, &sound);
        assert_eq!((shared[MUSIC].as_str(), shared[EFFECTS].as_str(), shared[WINDOW_SIZE].as_str()), ("0.50", "0.70", "2"));
        assert_eq!(kept.take(&shared, &mut sound), (false, false));
        for (name, value) in [(MUSIC, "0.20"), (EFFECTS, "1.50"), (MUTE, "1"), (FULLSCREEN, "1"), (WINDOW_SIZE, "4")] {
            shared.insert(name.into(), value.into());
        }
        assert_eq!(kept.take(&shared, &mut sound), (true, true));
        assert_eq!((sound.music, sound.effects, sound.muted), (0.2, 1., true));
        assert_eq!((kept.window.fullscreen, kept.window.resolution), (true, 4));
    }

    /// TC-6 (R-EF-009.C10): a setting changed outside the screens is shown, not undone.
    #[test]
    fn a_change_from_outside_is_not_undone() {
        let (mut kept, mut sound, mut shared) = (Kept::new(Preferences::default()), audio::Settings::default(), BTreeMap::new());
        kept.publish(&mut shared, &sound);
        sound.muted = true;
        assert_eq!(kept.take(&shared, &mut sound), (false, false));
        assert!(sound.muted);
        kept.publish(&mut shared, &sound);
        assert_eq!(shared[MUTE], "1");
    }
}
