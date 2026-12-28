//! Game profiles: the differences between Quake 3 family games that the engine has to know.
//! A profile says what a game *is*, never what happens in it. Levels, story and characters
//! come only from the player's data.
pub mod alice;
pub mod ef2;
use crate::arena::actors::Actor;
use crate::arena::script::world::World;
use crate::arena::ui::Menu;
use crate::assets::Assets;
use macroquad::prelude::Vec3;
use anyhow::{bail, Result};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    /// Alice runs on the game code Looking Glass already has.
    Alice,
    EliteForce2,
    /// Any other stock-format map set: viewable, not yet playable.
    Quake3Family,
}

/// What a game does that neither its data nor the shared code says: plain data and functions, each
/// left out by a game that doesn't do it. Shared code asks `active().rules` and names no game.
#[derive(Clone, Copy, Debug)]
pub struct Rules {
    /// The game is run by code of its own, not by `src/arena/`, which only extracts from it.
    pub plays_elsewhere: bool,
    /// The map carries the level's fog, so a far plane of 0 only means that no script has set one.
    pub fog_in_map: bool,
    /// Keys and controller buttons before the player sets their own: each command with its primary
    /// key, alternate key and button.
    pub keys: &'static [(&'static str, [&'static str; 3])],
    /// The commands the player can bind, with their first keys and buttons, where the game's
    /// menus keep them in the preferences. `keys` are those of a game `src/arena/` runs.
    pub commands: &'static [crate::preferences::Command],
    /// The sound of a door that is used and stays shut, where the map gives it none.
    pub door_shut_sound: Option<&'static str>,
    /// The model of a stand-in for the player whom no script has given one.
    pub stand_in_model: Option<&'static str>,
    /// What `--arena-fight-check` fires at a level's enemies.
    pub check_weapon: Option<&'static str>,
    /// The kind of `displayeffect` meant when none is named.
    pub effect_kind: Option<&'static str>,
    /// The small and the large splash of a raindrop.
    pub rain_splashes: Option<[&'static str; 2]>,
    /// The menus' letters where a widget names none: the usual ones and the small ones.
    pub fonts: Option<(&'static str, &'static str)>,
    /// The sound of a click on a list of keys.
    pub click_sound: Option<&'static str>,
    /// What ArenaVM adds to one of the game's screens, where that screen has room for it.
    pub add_to_menu: Option<fn(&mut Menu)>,
    /// The effect that dissolves whoever a harm of this kind kills.
    pub dissolving: Option<fn(&str) -> Option<&'static str>>,
    pub bleeding: Option<&'static Bleeding>,
    /// What is left of a hit on one behind armour of the game's own.
    pub guard: Option<Guard>,
    /// Armour that learns what it is hit with.
    pub adaptive: Option<&'static Adaptive>,
    /// What the mixer is told about the game's sounds.
    pub sounds: &'static crate::audio::Sounds,
    /// What the game does differently when its world is drawn.
    pub drawing: &'static crate::render::Drawing,
    /// What its solids do differently.
    pub collision: &'static crate::collision::Rules,
    /// The set-up commands on the command line. True when the run was one of them.
    pub setup_command: Option<fn() -> Result<bool>>,
    /// Whether a configured data folder can be played; without it, any folder can.
    pub data_ready: Option<fn(&std::path::Path) -> bool>,
}

impl Rules {
    pub const NONE: Self = Self { plays_elsewhere: false, fog_in_map: false, keys: &[], commands: &[], door_shut_sound: None, stand_in_model: None, check_weapon: None, effect_kind: None, rain_splashes: None, fonts: None, click_sound: None, add_to_menu: None, dissolving: None, bleeding: None, guard: None, adaptive: None, sounds: &crate::audio::Sounds::NONE, setup_command: None, data_ready: None, drawing: &crate::render::Drawing::NONE, collision: &crate::collision::Rules::NONE };
}

/// The running game's, for whatever keeps them by it, as a world does.
impl Default for &'static Rules {
    fn default() -> Self {
        active().rules
    }
}

/// When a hit draws blood from a character, and how much.
#[derive(Debug)]
pub struct Bleeding {
    /// Harm that draws none.
    pub never: &'static [&'static str],
    /// Harm that draws it only once the wait since the last is over.
    pub at_times: &'static [&'static str],
    /// A harm that gets through the wait by chance, and the chance.
    pub lucky: Option<(&'static str, f32)>,
    /// How long after blood the harm of `at_times` draws none, in seconds.
    pub wait: f32,
    /// How large the spurt is, from the health left before the hit.
    pub size: fn(f32) -> f32,
}

/// (world, the one hit, its id, the harm, who struck, its means, where) to what gets through.
pub type Guard = fn(&mut World, &mut Actor, usize, f32, Option<usize>, &str, Option<Vec3>) -> f32;

/// Armour that learns. What it learns and the patches it shows are kept by the world
/// (`src/arena/script/adaption.rs`).
#[derive(Debug)]
pub struct Adaptive {
    pub wears: fn(&Actor) -> bool,
    /// One wearing it has appeared.
    pub appeared: fn(&mut World),
    /// (world, the wearer, its id, the harm, who struck, its means, where) to what gets through.
    pub through: fn(&mut World, &Actor, usize, f32, Option<usize>, &str, Option<Vec3>) -> f32,
    /// `cleararmoradaptions`.
    pub forget: fn(&mut World),
    /// The shader of a patch of shield about to show.
    pub shield_shader: fn() -> String,
}

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub id: GameId,
    /// Short name for folders and bundle names.
    pub slug: &'static str,
    /// Generic label shown to the player. Not a game's trademark.
    pub label: &'static str,
    /// Walking speed in units per second.
    pub walk_speed: f32,
    pub run_speed: f32,
    pub jump_speed: f32,
    /// Extra lift when jumping from a crouch.
    pub crouch_jump: f32,
    /// How high the player steps up onto something in the way, each height tried in turn.
    pub steps: &'static [f32],
    /// Height of the player's body standing and crouched. Equal means no crouching.
    pub body: f32,
    pub crouched_body: f32,
    /// Half the width of the player's body.
    pub half_width: f32,
    /// Whether that body is round, as Quake 3's capsule is, or a box.
    pub round_body: bool,
    /// Height of the eye above the feet when walking in first person.
    pub eye: f32,
    /// The same, crouched.
    pub crouched_eye: f32,
    /// Whether the player catches a ledge in the air and hangs from it, as Alice does. EF2's player
    /// has no such states or clips.
    pub grabs_ledges: bool,
    /// Whether a surface shows only the side its material's `cull` says, as the original draws it:
    /// m8l1a's scene films Korban from behind a wall console. Not tried with Alice's data.
    pub one_sided: bool,
    /// Falling damage: landing speeds and what each costs, hardest first. Empty means none here.
    pub hard_landing: &'static [(f32, f32)],
    pub rules: &'static Rules,
}

static ACTIVE: OnceLock<Profile> = OnceLock::new();

/// Quake 3 hurts a landing whose speed squared over 10,000 passes 60 or 40. Elite Force II's
/// data has no setting for it, so it is assumed to keep these.
const QUAKE3_LANDING: &[(f32, f32)] = &[(775., 10.), (633., 5.)];
/// Stock-format data has no rules of its own. It is given Elite Force II's keys, the only
/// defaults there are to walk with.
const Q3_RULES: Rules = Rules { keys: ef2::controls::DEFAULTS, ..Rules::NONE };
const Q3: Profile = Profile { id: GameId::Quake3Family, slug: "q3", label: "Quake 3 family data", walk_speed: 160., run_speed: 320., jump_speed: 270., crouch_jump: 0., steps: &[18.], body: 56., crouched_body: 56., half_width: 15., round_body: false, eye: 56., crouched_eye: 56., grabs_ledges: false, one_sided: false, hard_landing: QUAKE3_LANDING, rules: &Q3_RULES };

/// The first map in the data decides the profile, from the map format alone.
pub fn detect(assets: &mut Assets) -> Result<Profile> {
    let Some(name) = assets
        .names()
        .find(|n| n.starts_with("maps/") && n.ends_with(".bsp"))
        .map(str::to_owned)
    else {
        bail!("The game data contains no maps");
    };
    let bytes = assets.read(&name)?;
    Ok(match bytes.get(..4) {
        Some(b"FAKK") => alice::PROFILE,
        Some(b"EF2!") => ef2::PROFILE,
        Some(b"IBSP") => Q3,
        _ => bail!("{name} is not a map format this engine knows"),
    })
}

pub fn activate(profile: Profile) {
    let _ = ACTIVE.set(profile);
}

/// The running game. Alice unless a command said otherwise, so the Alice paths are untouched.
pub fn active() -> Profile {
    ACTIVE.get().copied().unwrap_or(alice::PROFILE)
}
