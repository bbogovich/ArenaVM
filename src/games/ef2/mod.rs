//! Star Trek: Elite Force II: what is this game's own and not in its data. Everything its data does say
//! (scripts, characters, weapons, menus) is run by `src/arena/`, which names no level or character.
pub mod adapt;
mod breaks;
mod debris;
pub mod controls;
pub mod display;
mod inventory;
mod menus;
pub mod names;
use super::{Bleeding, GameId, Profile, Rules, QUAKE3_LANDING};
use crate::setup::{Listing, Sale};

/// gamex86.dll's step code (`0x101879d0`) tries 33 units, then 16.5, and keeps what gets farther.
pub const STEPS: &[f32] = &[33., 16.5];
/// What the engine has to know about it.
pub const PROFILE: Profile = Profile { id: GameId::EliteForce2, slug: "ef2", label: "EF2 data", walk_speed: 160., run_speed: 300., crouch_speed: 160., jump_speed: 325., crouch_jump: 45., steps: STEPS, steps_in_air: false, body: 96., crouched_body: 49., half_width: 22., round_body: true, eye: 85., crouched_eye: 43., grabs_ledges: false, one_sided: true, hard_landing: QUAKE3_LANDING, rules: &RULES };

/// Its row in the set-up window.
pub const LISTING: Listing = Listing { slug: PROFILE.slug, name: "Star Trek: Elite Force II", playable: "single player, still experimental", sale: Sale::Shop("https://www.gog.com/en/game/star_trek_elite_force_ii"), download: false, check: None };

/// Its rules, and the names and numbers that are its own, for the shared code to use.
pub const RULES: Rules = Rules {
    plays_elsewhere: false,
    fog_in_map: false,
    keys: controls::DEFAULTS,
    commands: &[],
    door_shut_sound: Some(DOOR_SHUT_SOUND),
    stand_in_model: Some(PLAYER_STAND_IN_MODEL),
    check_weapon: Some(CHECK_WEAPON),
    effect_kind: Some("federation"),
    rain_splashes: Some(["fx_rainsplash.tik", "fx_largerainsplash.tik"]),
    fonts: Some((menus::FONT, menus::SMALL_FONT)),
    click_sound: Some(menus::CLICK_SOUND),
    add_to_menu: Some(menus::add),
    built_menus: None,
    letters: None,
    eye_beam: None,
    dissolving: Some(dissolving),
    bleeding: Some(&BLEEDING),
    guard: Some(adapt::through_guard),
    adaptive: Some(&adapt::ADAPTIVE), breaks: Some(breaks::breaks), display: Some(&display::DISPLAY), sounds: &crate::audio::Sounds::NONE, setup_command: None, data_ready: None, starts: None, arms: None, level_scripts: None, fixtures: None, new_game: None, start_film: None, drawing: &crate::render::Drawing::NONE, collision: &crate::collision::Rules::NONE,
    files: &names::FILES,
    screens: &names::SCREENS,
    classes: &names::CLASSES,
    clips: &names::CLIPS,
};

/// Which harm draws blood, how often and how much (gamex86.dll `0x102f29a4` and `0x102f2134`).
pub const BLEEDING: Bleeding = Bleeding {
    never: &["drown", "lava", "slime", "falling", "gas", "gas_blockable", "sling", "fire", "fire_blockable", "lifedrain", "flashbang", "on_fire", "radiation", "deathquad"],
    at_times: &["crush_every_frame", "electricwater", "plasmabeam", "sting", "sting2", "bullet", "vortex", "chainsword", "circleofprotection", "poison", "eat", "plasmashotgun"],
    // Of a spread of pellets, one in ten gets through the wait.
    lucky: Some(("plasmashotgun", 0.1)),
    wait: 0.5,
    size: spurt_size,
};

fn spurt_size(health: f32) -> f32 {
    match health {
        h if h < 50. => 0.5,
        h if h < 200. => 0.5 + (h - 50.) / 300.,
        h if h <= 300. => h * 0.005,
        _ => 1.5,
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{collision::World, movement::step_up};
    use macroquad::prelude::vec3;

    #[test]
    fn elite_force_2_steps_up_33_units_and_no_more() {
        let climbs = |height: f32| {
            let world = World::fixture(&[
                (vec3(-1000., -1000., -100.), vec3(1000., 1000., 0.)),
                (vec3(50., -100., 0.), vec3(500., 100., height)),
            ]);
            let against = world.body_trace(vec3(0., 0., 0.1), vec3(100., 0., 0.1));
            let start = vec3(100. * against.fraction, 0., 0.1);
            STEPS.iter().any(|&step| {
                step_up(&world, start, vec3(300., 0., 0.), step)
                    .is_some_and(|(end, _)| end.x > start.x + 1. && (end.z - height).abs() < 0.2)
            })
        };
        assert!(climbs(16.) && climbs(20.) && climbs(32.));
        assert!(!climbs(35.));
    }

    #[test]
    fn its_kinds_of_harm_dissolve_and_draw_blood_as_the_original_has_them() {
        let dissolves = RULES.dissolving.expect("a rule");
        assert_eq!(["vaporize", "Vaporize_Comp", "vaporize_disruptor", "vaporize_photon", "sniper"].map(dissolves), ["FadeOutPhaser", "FadeOutPhaser", "FadeOutDisruptor", "FadeOutPhoton", "FadeOutSniper"].map(Some));
        assert_eq!(dissolves("phaser"), None);
        let blood = RULES.bleeding.expect("a rule");
        assert_eq!([10., 100., 200., 300., 400.].map(blood.size), [0.5, 0.5 + 50. / 300., 1., 1.5, 1.5]);
        assert!(blood.never.contains(&"falling") && blood.at_times.contains(&"bullet"));
        assert_eq!((blood.lucky, blood.wait), (Some(("plasmashotgun", 0.1)), 0.5));
    }
}
