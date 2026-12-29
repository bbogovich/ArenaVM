//! The game's own screens for what has happened: what was taken, new objectives, who is speaking.
use super::Game;
use crate::arena::script::notices::{Screens, Speech, same_level, speech};
use crate::arena::script::targeted::targeted;

impl Game {
    pub(super) fn notice_screens(&self) -> Option<&'static Screens> {
        self.level.world.rules.display.and_then(|d| d.notices)
    }

    /// The screen for going from one map to another of the same level, if these two are.
    pub(super) fn within_level(&mut self, from: usize, to: usize) -> Option<&'static str> {
        let screens = self.notice_screens()?;
        let list = String::from_utf8_lossy(&self.assets.read(screens.levels).ok()?).into_owned();
        same_level(&list, self.maps.get(from)?, self.maps.get(to)?).then_some(screens.within_level)
    }

    /// Where the words of a line spoken by `speaker` go.
    pub(super) fn speech_of(&self, speaker: Option<usize>) -> Speech {
        match self.notice_screens() {
            Some(screens) => speech(self.ui.settings.number(screens.speech_setting) as i32, speaker, self.level.world.player),
            None => Speech::Captions,
        }
    }

    /// Put up the screens for what has happened, and take down those that are over.
    pub(super) fn show_notices(&mut self) {
        let Some(screens) = self.notice_screens() else { return };
        let names = [screens.item, screens.objective_sign, screens.objective_words, screens.head, screens.head_words, screens.targeted];
        self.ui.huds.retain(|h| !names.contains(&h.as_str()));
        self.ui.words.clear();
        self.ui.pictures.clear();
        self.ui.head = None;
        let now = self.level.world.time;
        let looking = self.ui.bindings.held(&self.hands.input, "+objectives_score");
        let world = &mut self.level.world;
        if std::mem::take(&mut world.objectives.fresh) {
            world.notices.objectives_changed();
        }
        if looking {
            world.notices.objectives_seen();
        }
        if let Some(item) = world.notices.item.as_ref().filter(|i| now < i.until) {
            let [picture, words] = screens.item_stats;
            self.ui.pictures.insert(picture.to_owned(), item.picture.clone());
            self.ui.words.insert(words.to_owned(), item.words.clone());
            self.ui.huds.push(screens.item.to_owned());
        }
        if targeted(world) {
            self.ui.start_moves(screens.targeted);
            self.ui.huds.push(screens.targeted.to_owned());
        }
        if world.notices.objective_sign {
            self.ui.huds.push(screens.objective_sign.to_owned());
        }
        if world.notices.objective_words_up(now, screens.objective_seconds) {
            self.ui.huds.push(screens.objective_words.to_owned());
        }
        // The line said last has the screens.
        let Some((text, speaker, through)) = self.screen.subtitles.latest(now) else { return };
        self.ui.said = through;
        let Speech::Screens(id) = self.speech_of(speaker) else { return };
        self.ui.words.insert(screens.words_widget.to_owned(), text);
        self.ui.huds.push(screens.head_words.to_owned());
        if let Some(model) = self.level.world.ents.get(id).and_then(|e| e.keys.get("model")) {
            self.ui.head = Some(model.clone());
            self.ui.huds.push(screens.head.to_owned());
        }
    }
}
