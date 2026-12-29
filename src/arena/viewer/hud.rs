//! What is drawn over the world: bars and fades, the HUD and screens, notices and spoken lines.
use super::menus::menu_sounds;
use super::saves::save_screen;
use super::{Frame, Game};
use crate::arena::script::notices::Speech;
use crate::assets::Assets;
use macroquad::prelude::*;

/// Text of spoken lines, from the `.dlg` files, shown while they play.
#[derive(Default)]
pub(super) struct Subtitles {
    lines: Option<std::collections::BTreeMap<String, String>>,
    /// Each line's words, when they go and who says them, if a game's screens want to know.
    shown: Vec<(String, f32, Option<usize>, f32)>,
}
impl Subtitles {
    pub(super) fn show(&mut self, assets: &mut Assets, path: &str, now: f32, speaker: Option<usize>) {
        let lines = self.lines.get_or_insert_with(|| {
            let mut all = std::collections::BTreeMap::new();
            let files = assets.names().filter(|n| n.ends_with(".dlg")).map(str::to_owned).collect::<Vec<_>>();
            for file in files {
                if let Ok(bytes) = assets.read(&file) {
                    all.extend(crate::arena::actors::parse_dialogue(&crate::arena::ui::game_text(&bytes)));
                }
            }
            all
        });
        if let Some(text) = lines.get(path) {
            let length = assets.read(path).ok().and_then(|b| crate::arena::script::world::sound_length(&b)).unwrap_or(3.);
            self.shown.retain(|(t, ..)| t != text);
            self.shown.push((text.clone(), now + length.max(1.5), speaker, now));
        }
    }
    pub(super) fn clear(&mut self) {
        self.shown.clear();
    }
    /// The line said last, of those still on, its speaker and how far through it is.
    pub(super) fn latest(&self, now: f32) -> Option<(String, Option<usize>, f32)> {
        self.shown.iter().rev().find(|s| s.1 > now).map(|s| (s.0.clone(), s.2, (now - s.3) / (s.1 - s.3).max(0.01)))
    }
    /// Caption the lines whose speakers `wanted` says are to be captioned.
    pub(super) fn draw(&mut self, now: f32, wanted: impl Fn(Option<usize>) -> bool) {
        self.shown.retain(|s| s.1 > now);
        let limit = screen_width() * 0.8;
        let mut rows = Vec::new();
        for (text, ..) in self.shown.iter().filter(|s| wanted(s.2)) {
            rows.extend(wrap(text, limit, |line| measure_text(line, None, 24, 1.).width));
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

/// Break a line of speech into rows no wider than `limit`, a word longer than that alone on its own.
fn wrap(text: &str, limit: f32, width_of: impl Fn(&str) -> f32) -> Vec<String> {
    let mut rows = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        let longer = if row.is_empty() { word.to_owned() } else { format!("{row} {word}") };
        if width_of(&longer) > limit && !row.is_empty() {
            rows.push(std::mem::take(&mut row));
            row = word.to_owned();
        } else {
            row = longer;
        }
    }
    rows.push(row);
    rows
}

impl Game {
    /// The frame round what the player looks at, under the screens, and what the radar is to show.
    fn show_display(&mut self, view: &Camera3D) {
        use crate::arena::script::display;
        let Some(rules) = self.level.world.rules.display else { return };
        let world = &self.level.world;
        let full = world.arsenal.weapon().is_some_and(|w| w.radar) && !world.arsenal.holstered;
        self.ui.radar.blips = display::blips(world);
        self.ui.radar.look = world.player_look;
        self.ui.radar.full = full;
        self.ui.radar.turning = self.ui.settings.number(rules.radar_view) as i32;
        self.ui.settings.passing.insert(rules.radar_on.to_owned(), if full { "1" } else { "0" }.to_owned());
        if !self.ui.huds.iter().any(|h| h == rules.radar) {
            self.ui.huds.push(rules.radar.to_owned());
        }
        if self.ui.open() {
            return;
        }
        if let Some((bounds, colour, keys)) = display::framed(world) {
            let words = keys.iter().map(|k| self.ui.say(&format!("$${k}$$"))).collect::<Vec<_>>().join("\n");
            self.ui.draw_frame(&mut self.assets, view, bounds, (rules.frame, colour), &words, (world.looked.shown, world.looked.written));
        }
    }

    /// Draw everything that goes over the world. `scripted` says a script's camera has it.
    pub(super) fn draw_interface(&mut self, frame: &Frame, scripted: bool, zoom: f32, lost: bool, view: &Camera3D) {
        let Frame { paused, .. } = *frame;
        set_default_camera();
        // Bars and fades go over the world, under the developer text.
        // The free camera sees the level as it is, without a scene's bars and fades.
        let bar = if self.flying { 0. } else { self.level.world.letterbox() * screen_height() };
        if bar > 0. {
            draw_rectangle(0., 0., screen_width(), bar, BLACK);
            draw_rectangle(0., screen_height() - bar, screen_width(), bar, BLACK);
        }
        if let Some((amount, colour)) = self.level.world.fade().filter(|f| f.0 > 0. && !self.flying) {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(colour.x, colour.y, colour.z, amount));
        }
        if self.developer {
            draw_text(
                &format!(
                    "{}  ({}/{})  {:.0} {:.0} {:.0}  {} fps  {}   ` maps  [ ] next  V walk/fly  Hold Return hurry  F2 fullbright  T material  F6 export",
                    self.maps[self.index], self.index + 1, self.maps.len(), self.camera.position.x, self.camera.position.y, self.camera.position.z, get_fps(),
                    if self.flying { "flying" } else { "walking" },
                ),
                12., 22., 20., WHITE,
            );
        }
        // The interface goes on top, but not over a scene's bars.
        let in_scene = scripted && !self.level.world.played_through_camera();
        if !in_scene {
            let flash = self.level.world.arsenal.flash;
            if flash > 0. {
                draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0.7, 0., 0., flash * 0.6));
            }
            if !self.ui.open() && self.level.world.arsenal.weapon().is_some() && !self.level.world.arsenal.holstered {
                let (cx, cy) = (screen_width() * 0.5, screen_height() * 0.5);
                draw_line(cx - 7., cy, cx - 3., cy, 1., WHITE);
                draw_line(cx + 3., cy, cx + 7., cy, 1., WHITE);
                draw_line(cx, cy - 7., cx, cy - 3., 1., WHITE);
                draw_line(cx, cy + 3., cx, cy + 7., 1., WHITE);
            }
            if let Some(arms) = self.level.world.rules.arms.filter(|_| !self.ui.open()) {
                let pictures = (arms.display)(&self.level.world);
                self.ui.draw_pictures(&mut self.assets, &pictures);
            }
            let screens = self.level.world.rules.screens;
            let wanted = screens.weapons.and_then(|start| {
                let ammo = &self.level.world.arsenal.weapon()?.modes[0].ammo;
                (!ammo.is_empty()).then(|| format!("{start}{ammo}"))
            });
            self.ui.huds.retain(|h| !screens.weapons.is_some_and(|start| h.starts_with(start)) && screens.zoom != Some(h.as_str()));
            self.ui.huds.extend(wanted);
            // The scope over the view while a weapon's zoom is on.
            if zoom > 0. {
                self.ui.huds.extend(screens.zoom.map(str::to_owned));
            }
            self.show_display(view);
            self.show_notices();
        }
        let arsenal = &self.level.world.arsenal;
        let (shots, ammo) = (arsenal.loaded() as f32, arsenal.weapon().map_or(0., |w| arsenal.ammo.get(&w.modes[0].ammo).copied().unwrap_or(0) as f32));
        let boss = self.level.world.boss();
        // The scripts' own screens. The tricorder's puzzles take the pointer, until the player dies.
        let (played, mut wanted): (Vec<_>, Vec<_>) = self.level.world.huds.clone().into_iter().partition(|h| self.ui.needs_mouse(&mut self.assets, h));
        let playing = self.level.world.plays_puzzles && !lost;
        self.ui.play(&mut self.assets, if playing { &played } else { &[] });
        wanted.extend(boss.as_ref().and(self.level.world.rules.screens.boss).map(str::to_owned));
        if wanted != self.screen.script_huds {
            self.ui.huds.retain(|h| !self.screen.script_huds.contains(h));
            self.ui.huds.extend(wanted.iter().cloned());
            self.screen.script_huds = wanted;
        }
        let stats = crate::arena::ui::Stats {
            health: self.level.world.player_health,
            armor: arsenal.armor,
            shots,
            max_shots: arsenal.weapon().map_or(0., |w| w.modes[0].clip.max(0) as f32),
            ammo,
            max_ammo: crate::arena::script::arsenal::MAX_AMMO as f32,
            secrets_found: self.level.world.secret_areas as f32,
            secrets_total: self.level.world.ents.iter().filter(|e| self.level.world.rules.classes.secrets.contains(&e.class.as_str())).count() as f32,
            boss: boss.as_ref().map_or(0., |b| b.1),
            boss_name: boss.as_ref().map(|b| self.ui.say(&b.0)).unwrap_or_default(),
            set: self.level.world.stats.clone(),
        };
        self.ui.settings.add_secrets(&self.level.world.secrets);
        if in_scene {
            self.ui.draw_menus_only(&mut self.assets, &stats);
        } else {
            self.ui.draw(&mut self.assets, &stats);
        }
        if !in_scene && !self.ui.open() && !self.flying {
            self.show_weapon_bar();
        }
        menu_sounds(&mut self.ui, &mut self.assets, &self.audio);
        crate::arena::options::sync(&mut self.ui, &mut self.audio.settings);
        // The save and load screens: the game's frame, listing what's on this computer.
        if let Some((name, saving)) = save_screen(&mut self.ui, &mut self.assets, &self.hands.input) {
            self.ui.commands.push(format!("{} \"{name}\"", if saving { "ui_save" } else { "ui_load" }));
        }
        if let Some(progress) = self.level.world.puzzle_progress().filter(|_| self.level.world.puzzle_shows_timer()) {
            let (w, h) = (screen_width() * 0.3, 10.);
            let (x, y) = ((screen_width() - w) * 0.5, screen_height() * 0.6);
            draw_rectangle(x, y, w, h, Color::new(0., 0., 0., 0.6));
            draw_rectangle(x, y, w * progress, h, Color::new(0.3, 0.7, 1., 0.9));
        }
        // Objectives: told when they change, listed while Tab is down.
        let now = self.level.world.time;
        if std::mem::take(&mut self.level.world.objectives.news) && self.notice_screens().is_none() {
            self.notice = Some(("Objectives updated  (Tab)".to_owned(), now + 4.));
        }
        if (self.ui.bindings.held(&self.hands.input, "+objectives_score") || self.checks.hooks.held("+objectives_score")) && !paused {
            let mut y = 90.;
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.55));
            self.ui.draw_line(&mut self.assets, "Objectives", 60., 60., WHITE);
            for o in self.level.world.objectives.list.iter().filter(|o| o.shown) {
                let mark = if o.failed { "[failed] " } else if o.complete { "[done] " } else { "" };
                let line = format!("{mark}{}", self.ui.say(&o.text));
                let colour = if o.complete { Color::new(0.5, 0.9, 0.5, 1.) } else if o.failed { Color::new(1., 0.4, 0.4, 1.) } else { WHITE };
                let room = screen_width() * (1. - 120. / 640.);
                for row in self.ui.wrap(&mut self.assets, "", &line, room) {
                    self.ui.draw_line(&mut self.assets, &row, 60., y, colour);
                    y += 18.;
                }
                y += 4.;
            }
        }
        if let Some((text, _)) = self.level.world.centerprint.as_ref().filter(|m| now < m.1) {
            self.ui.centre_print(&mut self.assets, text);
        }
        if let Some((text, until)) = &self.notice {
            if now < *until {
                let text = text.clone();
                self.ui.draw_line(&mut self.assets, &text, 20., 20., Color::new(1., 0.85, 0.4, 1.));
            } else {
                self.notice = None;
            }
        }
        if !self.status.is_empty() {
            draw_text(&self.status, 12., 46., 20., YELLOW);
        }
        // A screen a level script opened shows its own words (the prologue's scrolling pages, a
        // conversation's question), so spoken lines aren't captioned over it as well. They keep
        // their time and show again if they outlast it.
        if !self.ui.stack.iter().any(|m| self.ui.scripted.contains(&m.name) && !self.ui.played.contains(&m.name)) {
            // A scene hides the game's screens, so its lines are captioned unless all are off.
            let mut lines = std::mem::take(&mut self.screen.subtitles);
            lines.draw(self.level.world.time, |speaker| match self.speech_of(speaker) {
                Speech::Captions => true,
                Speech::Screens(_) => in_scene,
                Speech::Hidden => in_scene && self.speech_of(None) != Speech::Hidden,
            });
            self.screen.subtitles = lines;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_wraps_between_words() {
        let by_letters = |line: &str| line.len() as f32;
        assert_eq!(wrap("make it so number one", 9., by_letters), ["make it", "so number", "one"]);
        assert_eq!(wrap("a transwarp conduit", 5., by_letters), ["a", "transwarp", "conduit"]);
        assert_eq!(wrap("", 5., by_letters), [""]);
    }
}
