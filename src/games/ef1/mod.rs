//! Star Trek: Voyager – Elite Force: what is this game's own and not in its data. Its maps can be
//! explored; its models, level scripts and rules are not run yet, so it declares only its keys.
pub mod controls;
use super::{GameId, Profile, Rules, QUAKE3_LANDING};
use crate::assets::Assets;

/// What the engine has to know about it. Its data gives no size or speed of the player that is
/// read yet, so these are the stock format's own, all assumed.
pub const PROFILE: Profile = Profile { id: GameId::EliteForce, slug: "ef", label: "EF data", walk_speed: 160., run_speed: 320., jump_speed: 270., crouch_jump: 0., steps: &[18.], body: 56., crouched_body: 56., half_width: 15., round_body: false, eye: 56., crouched_eye: 56., grabs_ledges: false, one_sided: false, hard_landing: QUAKE3_LANDING, rules: &RULES };

/// None but its keys: what the shared code does without a rule is what this game gets.
pub const RULES: Rules = Rules { keys: controls::DEFAULTS, ..Rules::NONE };

/// Whether stock-format data is this game's: it holds compiled level scripts in a folder of its own.
pub fn is_data(assets: &Assets) -> bool {
    assets.names().any(|name| name.starts_with("real_scripts/") && name.ends_with(".ibi"))
}
