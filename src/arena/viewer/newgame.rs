//! Starting a game where the game asks for the skill (`Rules::new_game`): "New Game" above the list
//! of maps, where the data has the campaign's first one, and the choice of skill before the level.
//! A game that doesn't ask gets the list of maps alone.
use super::menus::{choose_map, Script};
use crate::arena::script::savestate::Save;
use crate::arena::ui::{Settings, Ui};
use crate::assets::Assets;
use crate::games::{NewGame, Skill};
use macroquad::prelude::*;
use std::path::Path;

/// How long a counted run shows a screen for, and where its picture goes.
type Look<'a> = Option<(u64, Option<&'a Path>)>;

/// The setting that holds the skill of the game being played.
pub(super) const SKILL: &str = "skill";
/// The setting that holds the health limit that came with it.
pub(super) const HANDICAP: &str = "handicap";
/// The skill of a save that has none: medium, what every level was played on before.
const MEDIUM: f32 = 1.;
const NEW_GAME: &str = "New Game";

/// The rows above the maps, and what the one picked stands for.
fn rows(maps: &[String], new: Option<&NewGame>) -> (Vec<String>, Option<usize>) {
    let first = new.and_then(|new| maps.iter().position(|m| m.eq_ignore_ascii_case(new.first_map)));
    let head = first.map(|_| NEW_GAME.to_owned());
    (head.into_iter().chain(maps.iter().cloned()).collect(), first)
}

/// The map a row of [`rows`] stands for.
fn map_of(row: usize, first: Option<usize>) -> usize {
    match first {
        Some(first) if row == 0 => first,
        Some(_) => row - 1,
        None => row,
    }
}

/// The list of maps and, where the game asks, the skill to play the chosen one on. `None` ends a
/// counted run or the program.
///
/// `ARENAVM_CHOOSE=<map>` or `=new` picks that row without the list, so that a counted run can show
/// the choice of skill.
pub(super) async fn choose_start(assets: &mut Assets, ui: &mut Ui, maps: &[String], look: Look<'_>, back: bool, mut script: Script<'_>) -> Option<usize> {
    let Some(new) = crate::games::active().rules.new_game else { return choose_map(ui, assets, maps, 0, 0, look, back, script).await };
    let skills = (new.skills)(assets);
    let (rows, first) = rows(maps, Some(new));
    let heads = usize::from(first.is_some());
    let mut named = std::env::var("ARENAVM_CHOOSE").ok().and_then(|name| match name.trim() {
        "new" => first.map(|_| 0),
        name => maps.iter().position(|m| m.eq_ignore_ascii_case(name)).map(|i| i + heads),
    });
    let mut row = 0;
    loop {
        row = match named.take() {
            Some(row) => row,
            None => choose_map(ui, assets, &rows, heads, row, look, back, script.as_mut().map(|(hooks, capture)| (&mut **hooks, *capture))).await?,
        };
        let map = map_of(row, first);
        match ask_skill(&skills, marked(&skills, ui.settings.number(SKILL), ui.settings.number(HANDICAP)), &maps[map], look).await {
            Asked::Chosen(at) => {
                if let Some(chosen) = skills.get(at) {
                    ui.settings.set(SKILL, &chosen.skill.to_string());
                    ui.settings.set(HANDICAP, &chosen.health.to_string());
                }
                return Some(map);
            }
            Asked::Back => {}
            Asked::Done => return None,
        }
    }
}

/// The choice the settings stand for, or else the first on their skill.
fn marked(skills: &[Skill], skill: f32, health: f32) -> usize {
    let on = |s: &&Skill| s.skill as f32 == skill.round();
    let exact = skills.iter().position(|s| on(&s) && s.health == health);
    exact.or_else(|| skills.iter().position(|s| on(&s))).unwrap_or(0)
}

enum Asked {
    Chosen(usize),
    Back,
    /// The counted run is over.
    Done,
}

/// The skills, the present one marked: arrows or wheel move, Enter or click starts, Escape or
/// Backspace goes back to the list.
async fn ask_skill(skills: &[Skill], present: usize, map: &str, look: Look<'_>) -> Asked {
    let last = skills.len().saturating_sub(1) as i32;
    let mut at = (present as i32).clamp(0, last);
    let mut frames = 0;
    loop {
        clear_background(Color::new(0.03, 0.04, 0.06, 1.));
        draw_text("Choose the skill", 30., 44., 34., WHITE);
        draw_text(&format!("For {map}. Up/Down or wheel, Enter to start, Escape to go back"), 30., 72., 20., GRAY);
        // The key that opened this screen is still down on its first frame.
        let listening = frames > 0;
        let wheel = mouse_wheel().1;
        if listening && (is_key_pressed(KeyCode::Down) || wheel < 0.) {
            at = (at + 1).min(last);
        }
        if listening && (is_key_pressed(KeyCode::Up) || wheel > 0.) {
            at = (at - 1).max(0);
        }
        for (i, skill) in skills.iter().enumerate() {
            let y = 120. + i as f32 * 56.;
            let hit = mouse_position().1 > y - 22. && mouse_position().1 <= y + 30.;
            if listening && hit && is_mouse_button_pressed(MouseButton::Left) {
                return Asked::Chosen(i);
            }
            let colour = if i as i32 == at { YELLOW } else { LIGHTGRAY };
            draw_text(&skill.name, 42., y, 28., colour);
            draw_text(&skill.note, 42., y + 22., 18., GRAY);
        }
        if listening && is_key_pressed(KeyCode::Enter) {
            return Asked::Chosen(at as usize);
        }
        if listening && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Backspace)) {
            return Asked::Back;
        }
        frames += 1;
        if let Some((_, capture)) = look.filter(|(limit, _)| frames >= *limit) {
            if let Some(Err(error)) = capture.map(crate::render::save_capture) {
                eprintln!("Capture: {error:#}");
            }
            println!("At the end: the choice of {} skills for {map}, no level loaded", skills.len());
            return Asked::Done;
        }
        next_frame().await;
    }
}

/// A saved game brings its own skill with it, in a game that asks for one.
pub(super) fn keep_skill(settings: &mut Settings, save: &Save) {
    if crate::games::active().rules.new_game.is_some() {
        settings.set(SKILL, &saved_skill(save).to_string());
        settings.set(HANDICAP, &save.handicap.unwrap_or(100.).to_string());
    }
}

fn saved_skill(save: &Save) -> f32 {
    save.skill.unwrap_or(MEDIUM)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEW: NewGame = NewGame { first_map: "Two", skills: |_| Vec::new() };

    fn maps() -> Vec<String> {
        ["one", "two"].map(str::to_owned).to_vec()
    }

    /// TC (R-EF-004): "New Game" is above the maps and starts the campaign's first one.
    #[test]
    fn new_game_is_listed_above_the_maps_and_starts_the_first() {
        let (rows_, first) = rows(&maps(), Some(&NEW));
        assert_eq!(rows_, ["New Game", "one", "two"]);
        assert_eq!([map_of(0, first), map_of(1, first), map_of(2, first)], [1, 0, 1]);
        let (rows_, first) = rows(&["one".to_owned()], Some(&NEW));
        assert_eq!((rows_, map_of(0, first)), (vec!["one".to_owned()], 0), "data without that map");
        assert_eq!(rows(&maps(), None), (maps(), None));
    }

    /// TC-19 (R-EF-004.C34): the choice made last is the one marked.
    #[test]
    fn the_choice_made_last_is_marked() {
        let skills = [(0, 200.), (0, 100.), (1, 100.), (2, 100.)].map(|(skill, health)| Skill { name: String::new(), note: String::new(), skill, health });
        let at = [(0., 200.), (0., 100.), (1., 100.), (1., 200.), (2., 100.)].map(|(s, h)| marked(&skills, s, h));
        assert_eq!(at, [0, 1, 2, 2, 3]);
    }

    /// TC (R-EF-004): a save made before the skill was kept is a medium one.
    #[test]
    fn an_old_save_is_a_medium_one() {
        assert_eq!(saved_skill(&Save::default()), 1.);
        assert_eq!(saved_skill(&Save { skill: Some(2.), ..Default::default() }), 2.);
    }
}
