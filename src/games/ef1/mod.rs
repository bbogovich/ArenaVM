//! Star Trek: Voyager – Elite Force: what is this game's own and not in its data. Its maps can be
//! explored with the game's weapons in hand; its level scripts run (`level`); the models its maps name
//! stand in them (`placed`), and so do its characters (`people`), who fight (`fighting`).
pub mod arriving;
pub mod asked;
mod by_skill;
mod leaders;
mod medics;
pub mod characters;
pub mod controls;
pub mod credits;
pub mod display;
pub mod doors;
pub mod fighting;
pub mod fixtures;
pub mod hand;
pub mod ibi;
pub mod icarus;
pub mod items;
pub mod letters;
pub mod level;
pub mod menus;
pub mod people;
pub mod placed;
pub mod posing;
pub mod script_arms;
pub mod skill;
pub mod sounds;
pub mod start;
pub mod breakable;
mod turrets;
pub mod usable;
pub mod weapons;
mod whereabouts;
mod wreck;
pub mod zoom;
use super::{Classes, GameId, Profile, Rules, Screens, QUAKE3_LANDING};
use crate::{arena::script::arms::Arms, assets::Assets, render::Drawing};
use crate::setup::{Listing, Sale};

/// What the engine has to know about it. The figures are the single-player game's own, read from
/// its program without running it (`docs/games/ef/README.md` says where each is), except falling
/// damage, which is assumed to be the stock format's.
pub const PROFILE: Profile = Profile { id: GameId::EliteForce, slug: "ef", label: "EF data", walk_speed: 126., run_speed: 250., crouch_speed: 125., jump_speed: 225., crouch_jump: 0., steps: &[18.], steps_in_air: true, body: 56., crouched_body: 40., half_width: 12., round_body: false, eye: 52., crouched_eye: 36., grabs_ledges: false, one_sided: true, hard_landing: QUAKE3_LANDING, rules: &RULES };

/// Its row in the set-up window.
pub const LISTING: Listing = Listing { slug: PROFILE.slug, name: "Star Trek: Voyager \u{2013} Elite Force", playable: "maps only so far", sale: Sale::Shop("https://www.gog.com/en/game/star_trek_voyager_elite_force"), download: false, check: None };

/// Its keys, its level scripts, its placed models, its weapons, items and display, and where a map
/// opened from the list begins: what the shared code does without a rule is what this game gets for
/// the rest.
pub const RULES: Rules = Rules { keys: controls::DEFAULTS, starts: Some(start::places), arms: Some(&ARMS), level_scripts: Some(&level::SCRIPTS), fixtures: Some(fixtures::fixture), classes: &CLASSES, drawing: &DRAWING, new_game: Some(&skill::NEW_GAME), collision: &COLLISION, start_film: Some("video/eflogo.bik"), built_menus: Some(menus::menu), letters: Some(letters::letters), screens: &SCREENS, eye_beam: Some(&arriving::EYE), ..Rules::NONE };

/// Its menu in play, and its screens of saved games.
const SCREENS: Screens = Screens { pause_menu: Some(menus::IN_PLAY), saves: Some(&menus::SAVES), options: true, list_letters: Some("medium"), ..Screens::NONE };

/// Its ladders are brushes of the map with these contents, not entities (read from the maps:
/// the shader `common/ladder` and no other has the bit).
/// The middle of the body has to be in the ladder's brush, at the feet and half the eye's height
/// (efgamex86.dll `0x20013100`).
const COLLISION: crate::collision::Rules = crate::collision::Rules { ladder_contents: 0x80, ladders_by_middle: true, ..crate::collision::Rules::NONE };

/// A `func_usable` and a `func_wall` are brushes that are there or not (`efgamex86.dll`
/// `0x200825a0`, `0x2006ff70`: flag 1 starts one away and a use turns it over), and some triggers wait to be used.
const CLASSES: Classes = Classes { toggled: &["func_usable", "func_wall"], used: &[level::USED_TRIGGER], teleport_origin: Some(level::ORIGIN_ABOVE_FEET), ..Classes::NONE };

/// The models that stand in its maps.
const DRAWING: Drawing = Drawing { placements: Some(placed::load), ..Drawing::NONE };

/// Its weapons, items and display.
pub const ARMS: Arms = Arms {
    trigger: ["+attack", "+altattack"],
    commands: controls::WEAPONS,
    weapon: weapons::weapon,
    start: weapons::start,
    fire: weapons::fire,
    tick: weapons::tick,
    command: weapons::command,
    fired: items::fired,
    refill: items::refill,
    hand: hand::assemble,
    hold: hand::hold,
    display: display::pictures,
};

/// Whether stock-format data is this game's: it holds compiled level scripts in a folder of its own.
pub fn is_data(assets: &Assets) -> bool {
    assets.names().any(|name| name.starts_with("real_scripts/") && name.ends_with(".ibi"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC-16 (R-EF-004.C25): the film shown as the game starts is its own.
    #[test]
    fn the_start_film_is_the_games_own() {
        assert_eq!(RULES.start_film, Some("video/eflogo.bik"));
    }

    /// TC-1 (R-EF-005.C1, C2): the player's figures are the game's own.
    #[test]
    fn the_player_has_the_games_own_figures() {
        let p = PROFILE;
        assert_eq!((p.run_speed, p.walk_speed, p.crouch_speed), (250., 126., 125.));
        assert_eq!((p.jump_speed, p.crouch_jump, p.steps_in_air), (225., 0., true));
        assert_eq!((p.body, p.crouched_body, p.half_width, p.round_body), (56., 40., 12., false));
        assert_eq!((p.eye, p.crouched_eye), (52., 36.));
        assert_eq!(p.steps, &[18.]);
    }
}
