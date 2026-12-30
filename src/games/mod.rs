//! Game profiles: the differences between Quake 3 family games that the engine has to know.
//! A profile says what a game *is*, never what happens in it. Levels, story and characters
//! come only from the player's data.
pub mod alice;
pub mod ef1;
pub mod ef2;
use crate::arena::actors::Actor;
use crate::arena::script::world::World;
use crate::arena::ui::Menu;
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::movement::EYE_HEIGHT;
use macroquad::prelude::Vec3;
use anyhow::{bail, Result};
use std::sync::OnceLock;

/// What each package says about its game in the set-up window, in the order it lists them.
pub const LISTINGS: &[&crate::setup::Listing] = &[&ef2::LISTING, &ef1::LISTING, &alice::LISTING];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    /// Alice runs on the game code Looking Glass already has.
    Alice,
    /// Its maps can be explored; not yet playable.
    EliteForce,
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
    /// Screens built from the data for a game whose own have no files, by name.
    pub built_menus: Option<fn(&str, &mut Assets) -> Option<Menu>>,
    /// Letters of the game's own, by the font name a widget gives.
    pub letters: Option<fn(&str, &mut Assets) -> Option<Letters>>,
    /// The effect that dissolves whoever a harm of this kind kills.
    pub dissolving: Option<fn(&str) -> Option<&'static str>>,
    pub bleeding: Option<&'static Bleeding>,
    /// What is left of a hit on one behind armour of the game's own.
    pub guard: Option<Guard>,
    /// Armour that learns what it is hit with.
    pub adaptive: Option<&'static Adaptive>,
    /// What comes from the eye of a character that a script gives a beam.
    pub eye_beam: Option<&'static crate::arena::script::fx::beaming::EyeBeam>,
    /// The frame round what the player looks at, and the radar.
    pub display: Option<&'static crate::arena::script::display::Display>,
    /// What a breaking brush throws, by its keys and the box it filled.
    pub debris: Option<fn(&std::collections::BTreeMap<String, String>, (macroquad::math::Vec3, macroquad::math::Vec3)) -> Option<crate::arena::script::fx::debris::Debris>>,
    /// What the mixer is told about the game's sounds.
    pub sounds: &'static crate::audio::Sounds,
    /// What the game does differently when its world is drawn.
    pub drawing: &'static crate::render::Drawing,
    /// What its solids do differently.
    pub collision: &'static crate::collision::Rules,
    /// What starting a game asks, in a game with no screens of its own for it. With it, the maps'
    /// spawn flags leave entities out by skill.
    pub new_game: Option<&'static NewGame>,
    /// The film the game shows as it starts, before anything else.
    pub start_film: Option<&'static str>,
    /// The data files and objects the shared code reads by name.
    pub files: &'static Files,
    /// The menus and HUD screens it shows by name.
    pub screens: &'static Screens,
    /// The entity and item classes that mean something of its own.
    pub classes: &'static Classes,
    /// What it calls the animations of bodies, weapons and faces, and its display effects.
    pub clips: &'static Clips,
    /// The set-up commands on the command line. True when the run was one of them.
    pub setup_command: Option<fn() -> Result<bool>>,
    /// Whether a configured data folder can be played; without it, any folder can.
    pub data_ready: Option<fn(&std::path::Path) -> bool>,
    /// The places a map opened from the list may put the player, the best first, each an eye
    /// position and a facing. Without it the player is at the map's default start.
    pub starts: Option<fn(&mut Assets, &Bsp) -> Vec<(Vec3, f32)>>,
    /// Its weapons, items and display, where they aren't in definitions the shared code reads.
    pub arms: Option<&'static crate::arena::script::arms::Arms>,
    /// A machine of its own that runs the level's scripts and answers for what is set off.
    pub level_scripts: Option<&'static LevelScripts>,
    /// Whether a map entity, by its keys, is a placed model with a box, and what becomes of it.
    pub fixtures: Option<fn(&std::collections::BTreeMap<String, String>) -> Option<crate::arena::script::fixtures::Fixture>>,
}

impl Rules {
    pub const NONE: Self = Self { plays_elsewhere: false, fog_in_map: false, keys: &[], commands: &[], door_shut_sound: None, stand_in_model: None, check_weapon: None, effect_kind: None, rain_splashes: None, fonts: None, click_sound: None, add_to_menu: None, built_menus: None, letters: None, dissolving: None, bleeding: None, guard: None, adaptive: None, debris: None, eye_beam: None, display: None, sounds: &crate::audio::Sounds::NONE, setup_command: None, data_ready: None, starts: None, arms: None, level_scripts: None, fixtures: None, new_game: None, start_film: None, drawing: &crate::render::Drawing::NONE, collision: &crate::collision::Rules::NONE, files: &Files::NONE, screens: &Screens::NONE, classes: &Classes::NONE, clips: &Clips::NONE };
}

/// A sheet of letters: its picture, the line's height, which glyph each byte has (less than nothing
/// for none) and where each is on the sheet (left, top, width, height).
pub struct Letters {
    pub picture: String,
    pub height: f32,
    pub index: Vec<i32>,
    pub glyphs: Vec<[f32; 4]>,
}

/// A game's New Game choices, offered above and after the list of its maps.
#[derive(Debug)]
pub struct NewGame {
    /// The campaign's first level.
    pub first_map: &'static str,
    /// The choices of skill, easiest first, as the game names them.
    pub skills: fn(&mut crate::assets::Assets) -> Vec<Skill>,
}

pub struct Skill {
    pub name: String,
    /// Who it is meant for.
    pub note: String,
    /// The skill it plays on, and the health the player may have on it.
    pub skill: usize,
    pub health: f32,
}

/// What a game's own level scripts are reached through. While a level has them, whatever is set off
/// in it is put in `World::stage` for them, rather than fired by the shared code.
#[derive(Debug)]
pub struct LevelScripts {
    /// What the game sets on the shared doors as a level is read.
    pub movers: fn(&Bsp, &mut crate::arena::movers::Movers, &mut Assets),
    /// A level has been read: before anything in it moves.
    pub start: fn(&mut World, &mut Assets),
    /// Once a tick, before the level itself moves on.
    pub tick: fn(&mut World, &mut Assets, Option<&crate::collision::World>, f32),
    /// What a saved game has to keep of them, and that put back into the level just read again.
    pub save: fn(&World) -> Option<serde_json::Value>,
    pub restore: fn(&mut World, &serde_json::Value),
    /// Read every script in the data and say what is in them.
    pub check: fn(&mut Assets) -> anyhow::Result<()>,
    /// A scene is skipped by running it fast till it gives the camera back: the scripts have no
    /// thread of their own for that.
    pub hurries_scenes: bool,
    /// Whether a volume (the first) answers someone in it: the player or a living character.
    pub answers: fn(&World, usize, usize) -> bool,
}

/// Of a game's places for the player, the first with room for a body there or a little above, and
/// failing that the first. `clear` says whether a body with its feet at a point is in nothing.
pub fn with_room(places: &[(Vec3, f32)], clear: impl Fn(Vec3) -> bool) -> Option<(Vec3, f32)> {
    // No higher than four such lifts: further up is as likely to be another room.
    let room = |eye: Vec3| (0..=4).any(|i| clear(eye + Vec3::Z * (i as f32 * 8. - EYE_HEIGHT)));
    places.iter().find(|(eye, _)| room(*eye)).or(places.first()).copied()
}

/// The data files a game has that the shared code reads, each left out by a game without it.
#[derive(Debug)]
pub struct Files {
    /// The folder of localised files and, under it, the language played: each file there also
    /// answers to its plain name.
    pub language: Option<(&'static str, &'static str)>,
    /// Where the pictures of the menus' letters are.
    pub font_pictures: Option<&'static str>,
    /// The behaviour packages characters are given.
    pub packages: Option<&'static str>,
    pub flares: Option<&'static str>,
    /// The visors a tool can look through.
    pub view_modes: Option<&'static str>,
    pub objectives: Option<&'static str>,
    /// The folder of the scenes' casts.
    pub scenes: Option<&'static str>,
    /// Objects of the gameplay database: the player's harm by skill, the start of a reflection's
    /// name and the start of the name of how a character holds a weapon.
    pub skill_damage: Option<&'static str>,
    pub reflection: Option<&'static str>,
    pub holding: Option<&'static str>,
}

impl Files {
    pub const NONE: Self = Self { language: None, font_pictures: None, packages: None, flares: None, view_modes: None, objectives: None, scenes: None, skill_damage: None, reflection: None, holding: None };
}

/// The menus and HUD screens a game has that the engine shows of itself.
#[derive(Debug)]
pub struct Screens {
    pub health: Option<&'static str>,
    /// The start of a weapon's screen, named after its ammunition.
    pub weapons: Option<&'static str>,
    /// The scope over the view while a weapon zooms.
    pub zoom: Option<&'static str>,
    pub boss: Option<&'static str>,
    /// The sign of a paused game.
    pub pause: Option<&'static str>,
    /// The screen at a level's end, under which the game goes on.
    pub level_exit: Option<&'static str>,
    /// The name a puzzle gives for no timer of its own.
    pub no_timer: Option<&'static str>,
    pub pause_menu: Option<&'static str>,
    pub failure: Option<&'static str>,
    /// A conversation's choice: the screen, its question and the start of each option's button.
    pub choice: Option<[&'static str; 3]>,
    /// The loading screen; one for part of a map's name adds `-<part>`.
    pub loading: Option<&'static str>,
    pub saves: Option<&'static SaveScreens>,
    /// Its screens have video and sound pages, which change ArenaVM's own settings.
    pub options: bool,
    /// The letters its lists of saves and maps are drawn in, where they have the signs.
    pub list_letters: Option<&'static str>,
}

/// The screens that list the saved games, and the words their own buttons send.
#[derive(Debug)]
pub struct SaveScreens {
    pub load: &'static str,
    pub save: &'static str,
    /// The screen that asks before a save is deleted.
    pub delete: &'static str,
    /// The word its button sends to go ahead.
    pub erase: &'static str,
    /// What the button for the chosen save sends: a list to activate, or a word of its own.
    pub lists: &'static [&'static str],
    pub pick: &'static str,
}

impl Screens {
    pub const NONE: Self = Self { health: None, weapons: None, zoom: None, boss: None, pause: None, level_exit: None, no_timer: None, pause_menu: None, failure: None, choice: None, loading: None, saves: None, options: false, list_letters: None };
}

/// Classes of map entities and items that a game has beyond the family's common ones.
#[derive(Debug)]
pub struct Classes {
    /// Path nodes passed through but not stopped at.
    pub helper_nodes: &'static [&'static str],
    /// Triggers the player works with the use key.
    pub used: &'static [&'static str],
    /// Triggers that mark a secret found.
    pub secrets: &'static [&'static str],
    /// Triggers that fire once, beside `trigger_once`.
    pub once: &'static [&'static str],
    /// Triggers that push whatever touches them, beside `trigger_push`.
    pub push_any: &'static [&'static str],
    /// Volumes that run a script while something is inside.
    pub call_volumes: &'static [&'static str],
    pub ladders: &'static [&'static str],
    pub entry_and_exit: &'static [&'static str],
    /// Brush things that are there or not, and that each use turns over
    /// (`arena::script::usables`).
    pub toggled: &'static [&'static str],
    /// Things that break when fired.
    pub breaking: &'static [&'static str],
    /// Spawners that wait to be unseen.
    pub spawn_unseen: &'static [&'static str],
    /// Things an item is used on.
    pub puzzles: &'static [&'static str],
    /// Items that give armour, beside `armor`.
    pub armor: &'static [&'static str],
    /// Items that are a secret found when picked up.
    pub secret_items: &'static [&'static str],
    /// The armour that makes its wearer guard himself.
    pub shield_armor: Option<&'static str>,
    /// Where a teleporter's destination says where a body's origin goes and which way it faces:
    /// how far that is above the feet.
    pub teleport_origin: Option<f32>,
}

impl Classes {
    pub const NONE: Self = Self { helper_nodes: &[], used: &[], secrets: &[], once: &[], push_any: &[], call_volumes: &[], ladders: &[], entry_and_exit: &[], toggled: &[], breaking: &[], spawn_unseen: &[], puzzles: &[], armor: &[], secret_items: &[], shield_armor: None, teleport_origin: None };
}

/// Animation names. Where several are listed, the first a body has is played. Pairs are for a
/// weapon's primary and alternate fire.
#[derive(Debug)]
pub struct Clips {
    pub raise: &'static [&'static str],
    pub lower: &'static [&'static str],
    pub charge: &'static [&'static str],
    pub charge_idle: &'static [&'static str],
    pub reload: &'static [&'static str],
    pub empty: [&'static [&'static str]; 2],
    pub broken: [&'static [&'static str]; 2],
    pub fire: [&'static [&'static str]; 2],
    /// What a charged shot plays when let go.
    pub release: [&'static [&'static str]; 2],
    /// Whose events say where a shot leaves a weapon.
    pub muzzle: &'static [&'static str],
    /// A thing lying on the ground.
    pub on_ground: &'static [&'static str],
    /// Down, asleep and up again in an alcove.
    pub alcove: Option<[&'static str; 3]>,
    /// The sound aliases of the player's pain and landing.
    pub pain: &'static [&'static str],
    pub land: Option<&'static str>,
    /// The bone a weapon is held on.
    pub hand: Option<&'static str>,
    /// Face shapes: those that move the lips, and the lids that blink.
    pub mouth: &'static [&'static str],
    pub blink: &'static [&'static str],
    /// Display effects beyond fading in and out, the one that brings a thing in, and the shader
    /// of an effect that names none.
    pub effects: &'static [&'static str],
    pub arriving: Option<&'static str>,
    pub effect_shader: Option<&'static str>,
    /// The view mode the player switches on for the dark: the mode's name, and the name of
    /// the key action that switches it.
    pub night_vision: Option<&'static str>,
}

impl Clips {
    pub const NONE: Self = Self { raise: &[], lower: &[], charge: &[], charge_idle: &[], reload: &[], empty: [&[], &[]], broken: [&[], &[]], fire: [&[], &[]], release: [&[], &[]], muzzle: &[], on_ground: &[], alcove: None, pain: &[], land: None, hand: None, mouth: &[], blink: &[], effects: &[], arriving: None, effect_shader: None, night_vision: None };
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
    /// Speed on the ground while crouched.
    pub crouch_speed: f32,
    pub jump_speed: f32,
    /// Extra lift when jumping from a crouch.
    pub crouch_jump: f32,
    /// How high the player steps up onto something in the way, each height tried in turn.
    pub steps: &'static [f32],
    /// Whether a player in the air, no longer rising or with ground a step below, steps up too.
    pub steps_in_air: bool,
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
    /// m8l1a's scene films Korban from behind a wall console, stasis3's last one the Etherian from
    /// behind a curved trim. Not tried with Alice's data.
    pub one_sided: bool,
    /// Falling damage: landing speeds and what each costs, hardest first. Empty means none here.
    pub hard_landing: &'static [(f32, f32)],
    pub rules: &'static Rules,
}

static ACTIVE: OnceLock<Profile> = OnceLock::new();

/// Quake 3 hurts a landing whose speed squared over 10,000 passes 60 or 40. Elite Force II's
/// data has no setting for it, so it is assumed to keep these; so is Elite Force.
const QUAKE3_LANDING: &[(f32, f32)] = &[(775., 10.), (633., 5.)];
/// Stock-format data of no game known here has no rules of its own. It is given Elite Force II's keys, the only
/// defaults there are to walk with.
const Q3_RULES: Rules = Rules { keys: ef2::controls::DEFAULTS, ..Rules::NONE };
const Q3: Profile = Profile { id: GameId::Quake3Family, slug: "q3", label: "Quake 3 family data", walk_speed: 160., run_speed: 320., crouch_speed: 160., jump_speed: 270., crouch_jump: 0., steps: &[18.], steps_in_air: false, body: 56., crouched_body: 56., half_width: 15., round_body: false, eye: 56., crouched_eye: 56., grabs_ledges: false, one_sided: false, hard_landing: QUAKE3_LANDING, rules: &Q3_RULES };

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
        Some(b"IBSP") if ef1::is_data(assets) => ef1::PROFILE,
        Some(b"IBSP") => Q3,
        _ => bail!("{name} is not a map format this engine knows"),
    })
}

pub fn activate(profile: Profile) {
    let _ = ACTIVE.set(profile);
}

/// The running game. Alice unless a command said otherwise, so the Alice paths are untouched.
pub fn active() -> Profile {
    ACTIVE.get().copied().unwrap_or(UNSET)
}

#[cfg(not(test))]
const UNSET: Profile = alice::PROFILE;
/// Unit tests of shared code write their data with Elite Force II's names.
#[cfg(test)]
const UNSET: Profile = Profile { rules: &Rules { files: &ef2::names::FILES, screens: &ef2::names::SCREENS, classes: &ef2::names::CLASSES, clips: &ef2::names::CLIPS, ..*alice::PROFILE.rules }, ..alice::PROFILE };

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::world::Ent;

    fn ent(class: &str) -> Ent {
        let mut e = Ent::default();
        e.class = class.into();
        e
    }

    /// R-EF-002 TC-2: a place without room for the body passes to the next one.
    #[test]
    fn a_start_without_room_passes_to_the_next() {
        let places = [(Vec3::new(1., 0., 48.), 0.), (Vec3::new(2., 0., 48.), 1.)];
        let found = |clear: &dyn Fn(Vec3) -> bool| with_room(&places, clear).map(|(eye, _)| eye.x as i32);
        assert_eq!(found(&|_| true), Some(1));
        assert_eq!(found(&|feet| feet.x > 1.5), Some(2));
        // Room a little above counts, far above does not.
        assert_eq!(found(&|feet| feet.x > 1.5 || feet.z == 32.), Some(1));
        assert_eq!(found(&|feet| feet.x > 1.5 || feet.z > 32.), Some(2));
        assert_eq!(found(&|_| false), Some(1));
        assert_eq!(with_room(&[], |_| true), None);
    }

    #[test]
    fn a_game_that_declares_no_names_has_none_of_another_games() {
        let none = &Rules::NONE;
        assert!(none.files.language.is_none() && none.files.packages.is_none() && none.files.view_modes.is_none());
        assert!(none.screens.health.is_none() && none.screens.pause_menu.is_none() && none.screens.choice.is_none());
        assert!(!ent("func_explodingwall").breaks_when_fired(none.classes));
        assert!(!ent("trigger_volume_callvolume").is_call_volume(none.classes));
        assert!(none.clips.raise.is_empty() && none.clips.alcove.is_none() && none.clips.mouth.is_empty());
    }

    #[test]
    fn elite_force_2_declares_its_own() {
        let ef2 = &ef2::RULES;
        assert_eq!(ef2.files.language, Some(("loc/", "eng/")));
        assert_eq!(ef2.files.view_modes, Some("global/viewmodes.txt"));
        assert_eq!(ef2.screens.health, Some("healthhud"));
        assert!(ent("func_explodingwall").breaks_when_fired(ef2.classes));
        assert!(ent("trigger_volume_callvolume").is_call_volume(ef2.classes));
        assert_eq!(ef2.clips.alcove, Some(["alcove_deactivate", "alcove_idle", "alcove_activate"]));
    }

    /// The profile of data made of these files.
    fn detected(name: &str, files: &[(&str, &[u8])]) -> Profile {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("arenavm-detect-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut pack = zip::ZipWriter::new(std::fs::File::create(dir.join("pak0.pk3")).unwrap());
        for (path, bytes) in files {
            pack.start_file(*path, zip::write::FileOptions::default()).unwrap();
            pack.write_all(bytes).unwrap();
        }
        pack.finish().unwrap();
        let found = detect(&mut Assets::open(&dir).unwrap()).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        found
    }

    /// R-EF-001 TC-1: Elite Force is told from other data with the same map format.
    #[test]
    fn elite_force_is_told_from_other_stock_format_data() {
        let map: (&str, &[u8]) = ("maps/a.bsp", b"IBSP");
        let ours = detected("ef", &[map, ("real_scripts/a/b.IBI", b"")]);
        assert_eq!((ours.id, ours.slug), (GameId::EliteForce, "ef"));
        for (name, other) in [("none", "scripts/a.shader"), ("text", "real_scripts/readme.txt"), ("elsewhere", "scripts/a.ibi")] {
            assert_eq!(detected(name, &[map, (other, b"")]).slug, "q3", "{other}");
        }
        assert_eq!(detected("ef2", &[("maps/a.bsp", b"EF2!"), ("real_scripts/a.ibi", b"")]).slug, "ef2");
    }

    /// R-EF-001 C3: nothing of another game's is in its profile, and no two games share a folder.
    #[test]
    fn elite_force_declares_only_its_own() {
        assert_eq!(ef1::RULES.classes.toggled, ["func_usable", "func_wall"]);
        assert_eq!(ef1::RULES.collision.ladder_contents, 0x80);
        let ours = Rules { keys: &[], eye_beam: None, starts: None, arms: None, level_scripts: None, fixtures: None, new_game: None, start_film: None, built_menus: None, letters: None, screens: Rules::NONE.screens, classes: Rules::NONE.classes, drawing: Rules::NONE.drawing, collision: Rules::NONE.collision, ..ef1::RULES };
        assert_eq!(format!("{ours:?}"), format!("{:?}", Rules::NONE));
        // Its menu is its own, built from its data; of the screens others name it has a menu in play and saves.
        let screens = Screens { pause_menu: None, saves: None, options: false, list_letters: None, ..*ef1::RULES.screens };
        assert_eq!(format!("{screens:?}"), format!("{:?}", Screens::NONE));
        assert_ne!(ef1::RULES.keys, ef2::RULES.keys);
        let slugs = [alice::PROFILE.slug, ef1::PROFILE.slug, ef2::PROFILE.slug, Q3.slug];
        assert!(slugs.iter().enumerate().all(|(i, slug)| !slugs[..i].contains(slug)));
    }
}
