//! Screens a game puts up when something happens: an item taken, objectives changed, someone
//! speaking. Which screens, and their words, are the game's (`Rules`, through its `Display`).
use super::arsenal::{self, Pickup};
use super::world::World;
use crate::assets::Assets;
use glam::Vec3;

#[derive(Debug)]
pub struct Screens {
    /// The screen naming what was just taken, the stats its picture and words read, and how long
    /// it stays.
    pub item: &'static str,
    pub item_stats: [&'static str; 2],
    pub item_seconds: f32,
    /// The words for what was taken, by the name in its definition.
    pub item_words: fn(&Pickup, &str) -> String,
    /// The start of an ammunition's picture, where its definition names none.
    pub ammo_picture: &'static str,
    /// New objectives: the sign that stays until they are looked at, and the words that go.
    pub objective_sign: &'static str,
    pub objective_words: &'static str,
    pub objective_seconds: f32,
    /// A speaker's face, their words, and the widget the words are written in.
    pub head: &'static str,
    pub head_words: &'static str,
    pub words_widget: &'static str,
    /// The setting that says whose lines are shown: 0 none, 1 others', 2 the player's too.
    pub speech_setting: &'static str,
    /// The file that lists the maps of each level, and the screen for going from one of them to
    /// another of the same level.
    pub levels: &'static str,
    pub within_level: &'static str,
    /// The warning that someone is taking aim at the player.
    pub targeted: &'static str,
}

/// Whether two maps are of one level, in a list of `level <name>` lines, each with its
/// `sublevel <map>` lines below it.
pub fn same_level(list: &str, from: &str, to: &str) -> bool {
    let mut level = 0;
    let (mut of_from, mut of_to) = (None, None);
    for line in list.lines() {
        let mut words = line.split_whitespace();
        match (words.next(), words.next()) {
            (Some("level"), Some(_)) => level += 1,
            (Some("sublevel"), Some(map)) => {
                if map.eq_ignore_ascii_case(from) {
                    of_from = Some(level);
                }
                if map.eq_ignore_ascii_case(to) {
                    of_to = Some(level);
                }
            }
            _ => {}
        }
    }
    of_from.is_some() && of_from == of_to
}

/// What was last taken: its words, its picture and when they go.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub words: String,
    pub picture: String,
    pub until: f32,
}

#[derive(Debug, Default)]
pub struct State {
    pub item: Option<Item>,
    /// The sign of new objectives is up.
    pub objective_sign: bool,
    /// Their words are wanted: from when they are first seen, `None` until then.
    pub objective_words: Option<Option<f32>>,
    /// When the player last changed weapon, while the selection bar shows it, and whether the
    /// change is still to be heard; and the bar's list of weapons, once read.
    pub bar: Option<(f32, bool)>,
    pub bar_list: Option<std::rc::Rc<Vec<super::weapon_bar::Group>>>,
}

impl State {
    /// An objective has been newly shown.
    pub fn objectives_changed(&mut self) {
        self.objective_sign = true;
        self.objective_words = Some(None);
    }
    /// The player has looked at the objectives.
    pub fn objectives_seen(&mut self) {
        self.objective_sign = false;
        self.objective_words = None;
    }
    /// Whether the words are up, on a frame that draws them.
    pub fn objective_words_up(&mut self, now: f32, seconds: f32) -> bool {
        let Some(since) = self.objective_words.as_mut() else { return false };
        let up = now - *since.get_or_insert(now) < seconds;
        if !up {
            self.objective_words = None;
        }
        up
    }
}

/// Note what was taken from an entity, for the game's screen.
pub fn taken(world: &mut World, assets: &mut Assets, id: usize, pickup: &Pickup) {
    let Some(screens) = world.rules.display.and_then(|d| d.notices) else { return };
    let (name, picture) = world.ents[id].keys.get("model").map(|m| arsenal::label_of(assets, m)).unwrap_or_default();
    let name = match pickup {
        Pickup::Ammo(pool, _) if name.is_empty() => pool.clone(),
        Pickup::Secret => return,
        _ => name,
    };
    let picture = match pickup {
        Pickup::Ammo(pool, _) if picture.is_empty() => format!("{}{pool}", screens.ammo_picture),
        _ => picture,
    };
    world.notices.item = Some(Item { words: (screens.item_words)(pickup, &name), picture, until: world.time + screens.item_seconds });
}

/// Who is saying a line that starts at this place.
pub fn speaker_at(world: &World, origin: Vec3) -> Option<usize> {
    world.ents.iter().position(|e| !e.removed && e.origin == origin && e.speaking_until > world.time)
}

/// Where a spoken line's words go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Speech {
    Hidden,
    /// ArenaVM's own captions, for a line with no speaker it knows.
    Captions,
    /// The game's screens, with the speaker's face.
    Screens(usize),
}

pub fn speech(setting: i32, speaker: Option<usize>, player: usize) -> Speech {
    match speaker {
        _ if setting <= 0 => Speech::Hidden,
        None => Speech::Captions,
        Some(id) if id == player && setting == 1 => Speech::Hidden,
        Some(id) => Speech::Screens(id),
    }
}

#[cfg(test)]
mod tests {
    use super::super::world::Ent;
    use super::*;

    #[test]
    fn objective_words_go_after_being_seen_for_a_time_and_the_sign_stays() {
        let mut s = State::default();
        assert!(!s.objective_words_up(1., 2.));
        s.objectives_changed();
        // Nothing drawn for a while, as through a scene: the two seconds start when first seen.
        assert!(s.objective_words_up(10., 2.));
        assert!(s.objective_words_up(11.9, 2.));
        assert!(!s.objective_words_up(12., 2.));
        assert!(s.objective_sign);
        s.objectives_seen();
        assert!(!s.objective_sign);
    }

    #[test]
    fn whose_lines_are_shown_follows_the_setting() {
        assert_eq!(speech(0, Some(3), 1), Speech::Hidden);
        assert_eq!(speech(0, None, 1), Speech::Hidden);
        assert_eq!(speech(1, Some(3), 1), Speech::Screens(3));
        assert_eq!(speech(1, Some(1), 1), Speech::Hidden);
        assert_eq!(speech(2, Some(1), 1), Speech::Screens(1));
        assert_eq!(speech(1, None, 1), Speech::Captions);
    }

    #[test]
    fn maps_of_one_level_are_told_from_those_of_two() {
        let list = "env a x\n level one\n  sublevel a1 \"t\"\n  sublevel a2 \"t\"\n level two\n  sublevel b1 \"t\"\n";
        assert!(same_level(list, "a1", "A2"));
        assert!(!same_level(list, "a2", "b1"));
        assert!(!same_level(list, "c", "c"));
    }

    #[test]
    fn a_line_is_of_whoever_is_speaking_where_it_starts() {
        let mut w = World::default();
        w.ents.push(Ent { origin: Vec3::X, ..Default::default() });
        w.ents.push(Ent { origin: Vec3::X, speaking_until: 2., ..Default::default() });
        assert_eq!(speaker_at(&w, Vec3::X), Some(1));
        assert_eq!(speaker_at(&w, Vec3::Y), None);
    }
}
