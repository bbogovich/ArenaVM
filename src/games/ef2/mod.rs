//! Star Trek: Elite Force II: what is this game's own and not in its data. Everything its data does say
//! (scripts, characters, weapons, menus) is run by `src/arena/`, which names no level or character.
pub mod adapt;
pub mod controls;
use super::{GameId, Profile, QUAKE3_LANDING};

/// gamex86.dll's step code (`0x101879d0`) tries 33 units, then 16.5, and keeps what gets farther.
pub const STEPS: &[f32] = &[33., 16.5];
/// What the engine has to know about it.
pub const PROFILE: Profile = Profile { id: GameId::EliteForce2, slug: "ef2", label: "EF2 data", walk_speed: 160., run_speed: 300., jump_speed: 325., crouch_jump: 45., steps: STEPS, body: 96., crouched_body: 49., half_width: 22., round_body: true, eye: 85., crouched_eye: 43., grabs_ledges: false, one_sided: true, hard_landing: QUAKE3_LANDING };

/// `door_triggered` in the game's `global0.scr`: used, but opened from elsewhere.
pub const DOOR_SHUT_SOUND: &str = "sound/environment/switch/locked2.wav";
/// The model a stand-in for the player starts in when the script hasn't given the player one
/// (assumed; the scripts set the stand-in's model straight after making it).
pub const PLAYER_STAND_IN_MODEL: &str = "models/char/munro.tik";
/// What `--arena-fight-check` fires at a level's enemies.
pub const CHECK_WEAPON: &str = "models/weapons/worldmodel-compressionrifle.tik";

/// The effect that dissolves whoever a harm of this kind kills (gamex86.dll `0x102f0522` and
/// `0x102f197c`).
pub fn dissolving(means: &str) -> Option<&'static str> {
    Some(match means.to_ascii_lowercase().as_str() {
        "vaporize" | "vaporize_comp" => "FadeOutPhaser",
        "vaporize_disruptor" => "FadeOutDisruptor",
        "vaporize_photon" => "FadeOutPhoton",
        "sniper" => "FadeOutSniper",
        _ => return None,
    })
}

/// The shader of one of the three patches of shield (1 to 3) that show a hit on adaptive armour. The
/// spelling is the game's.
pub fn shield_patch(which: u32) -> String {
    format!("textures/borg/sheild-0{which}")
}
