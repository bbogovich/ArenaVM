//! Star Trek: Voyager – Elite Force: what is this game's own and not in its data. Its maps can be
//! explored with the game's weapons in hand; its level scripts and characters are not run yet. It
//! declares its keys, where its maps begin, the models that stand in them, and its weapons, items
//! and display.
pub mod controls;
pub mod display;
pub mod hand;
pub mod items;
pub mod placed;
pub mod start;
pub mod weapons;
use super::{GameId, Profile, Rules, QUAKE3_LANDING};
use crate::{arena::script::arms::Arms, assets::Assets, render::Drawing};
use crate::setup::{Listing, Sale};

/// What the engine has to know about it. The figures are the single-player game's own, read from
/// its program without running it (`docs/games/ef/README.md` says where each is), except falling
/// damage, which is assumed to be the stock format's.
pub const PROFILE: Profile = Profile { id: GameId::EliteForce, slug: "ef", label: "EF data", walk_speed: 126., run_speed: 250., crouch_speed: 125., jump_speed: 225., crouch_jump: 0., steps: &[18.], body: 56., crouched_body: 40., half_width: 12., round_body: false, eye: 52., crouched_eye: 36., grabs_ledges: false, one_sided: false, hard_landing: QUAKE3_LANDING, rules: &RULES };

/// Its row in the set-up window.
pub const LISTING: Listing = Listing { slug: PROFILE.slug, name: "Star Trek: Voyager \u{2013} Elite Force", playable: "maps only so far", sale: Sale::Shop("https://www.gog.com/en/game/star_trek_voyager_elite_force"), download: false, check: None };

/// Its keys, where a map opened from the list begins, its placed models and its weapons: what
/// the shared code does without a rule is what this game gets for the rest.
pub const RULES: Rules = Rules { keys: controls::DEFAULTS, starts: Some(start::places), arms: Some(&ARMS), drawing: &DRAWING, ..Rules::NONE };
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

    /// TC-1 (R-EF-005.C1, C2): the player's figures are the game's own.
    #[test]
    fn the_player_has_the_games_own_figures() {
        let p = PROFILE;
        assert_eq!((p.run_speed, p.walk_speed, p.crouch_speed), (250., 126., 125.));
        assert_eq!((p.jump_speed, p.crouch_jump), (225., 0.));
        assert_eq!((p.body, p.crouched_body, p.half_width, p.round_body), (56., 40., 12., false));
        assert_eq!((p.eye, p.crouched_eye), (52., 36.));
        assert_eq!(p.steps, &[18.]);
    }
}
