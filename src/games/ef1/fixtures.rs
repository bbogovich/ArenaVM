//! What Elite Force's maps place that is more than scenery: the models that stop the player, break
//! or are used (`misc_model_breakable`), two of the stations, and the cargo barrels; and the models
//! of what names none. What the keys and flags mean was read from the game's program without running
//! it; what that left open is marked assumed.
use crate::arena::script::arms::Moment;
use crate::arena::script::fixtures::{Fixture, Use, Version};
use crate::arena::script::world::World;
use crate::bsp::vector;
use macroquad::prelude::{vec3, Vec3};
use std::collections::BTreeMap;

type Keys = BTreeMap<String, String>;

use super::level::mines;

pub(super) const BREAKABLE: &str = "misc_model_breakable";
const BARREL: &str = "object_cargo_barrel1";
/// The Etherians' switch (its spawn at 0x2006c730, its use at 0x2006b480).
const STASIS_SWITCH: &str = "misc_model_stasis_control_switch";
pub(super) const TURRET: &str = "misc_turret";

/// A `misc_model_breakable`'s spawn flags.
const SOLID: u32 = 1;
const STAYS_SOLID: u32 = 4;
/// It has no broken version, and goes.
const GOES: u32 = 8;
/// It has a version for when it has been used. No map has one of these.
const HAS_USED: u32 = 32;
/// Using it doesn't break it.
const USE_KEEPS: u32 = 64;
const BY_HAND: u32 = 128;
const QUIET: u32 = 2048;

/// How far the player reaches to use one.
const REACH: f32 = 64.;
const BREAKS: &str = "sound/weapons/explosions/cargoexplode.wav";

/// A key, in whatever case the map has it.
pub(super) fn key<'a>(e: &'a Keys, name: &str) -> Option<&'a str> {
    e.get(name).or_else(|| e.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)).map(String::as_str)
}
pub(super) fn number(e: &Keys, name: &str) -> f32 {
    key(e, name).and_then(|v| v.trim().parse().ok()).unwrap_or(0.)
}
fn flags(e: &Keys) -> u32 {
    number(e, "spawnflags") as u32
}
/// Its box, which is this far each way where the map doesn't say.
fn sized(e: &Keys, or: f32) -> (Vec3, Vec3) {
    let corner = |name| key(e, name).and_then(vector).filter(|v| *v != Vec3::ZERO);
    (corner("mins").unwrap_or(Vec3::splat(-or)), corner("maxs").unwrap_or(Vec3::splat(or)))
}
fn some(n: f32) -> Option<f32> {
    (n > 0.).then_some(n)
}

/// What stands in the player's way or can break, of what a map places.
pub fn fixture(e: &Keys) -> Option<Fixture> {
    let class = e.get("classname")?.to_ascii_lowercase();
    let flags = flags(e);
    match class.as_str() {
        TURRET => Some(super::turrets::fixture(e)),
        super::level::fliers::CLASS => Some(super::level::fliers::fixture(e)),
        mines::CLASS => Some(mines::fixture(e)),
        super::level::fixits::CLASS => Some(super::level::fixits::fixture(e)),
        BREAKABLE => {
            let (min, max) = sized(e, 16.);
            let by_hand = flags & BY_HAND != 0;
            let health = some(number(e, "health"));
            let used = match () {
                // Nothing can set it off.
                () if !by_hand && !e.contains_key("targetname") => Use::Nothing,
                () if flags & USE_KEEPS == 0 => Use::Breaks,
                () if flags & HAS_USED != 0 => Use::Swaps,
                () => Use::Nothing,
            };
            let blast = some(number(e, "splashdamage")).zip(some(number(e, "splashradius"))).filter(|_| flags & QUIET == 0);
            let fixture = Fixture {
                min,
                max,
                solid: flags & SOLID != 0,
                health,
                used,
                by_hand,
                stays_solid: flags & STAYS_SOLID != 0,
                goes: flags & GOES != 0,
                empties: false,
                blast,
                sound: (flags & QUIET == 0).then_some(BREAKS),
                turret: None,
                sets_off: None,
                mended: (flags & GOES == 0).then(|| key(e, "target2").unwrap_or_default().to_owned()),
                lights: None,
                answers: None,
                wreck: Some(super::wreck::broken(e, (max - min).max_element() * 0.5, flags & QUIET != 0)),
            };
            (fixture.solid || by_hand || fixture.changes()).then_some(fixture)
        }
        STASIS_SWITCH => {
            let (min, max) = sized(e, 15.);
            // One with the first flag answers to anything but the player's hand; the second says
            // which way it is thrown. That it stops moving once used isn't shown.
            let answers = if flags & 2 != 0 { "sound/movers/switches/stasisopen.wav" } else { "sound/movers/switches/stasispos.wav" };
            Some(Fixture { min, max, solid: true, used: Use::Once, by_hand: flags & 1 == 0, answers: Some(answers), ..Default::default() })
        }
        BARREL => {
            let (min, max) = if flags & 1 != 0 { (vec3(-8., -8., -16.), Vec3::splat(8.)) } else { (Vec3::splat(-16.), vec3(16., 16., 29.)) };
            let or = |name, or| some(number(e, name)).unwrap_or(or);
            Some(Fixture {
                min,
                max,
                solid: true,
                health: Some(or("health", 20.)),
                // Being set off breaks it (assumed).
                used: Use::Breaks,
                goes: true,
                blast: Some((or("splashdamage", 100.), or("splashradius", 200.))),
                sound: Some(match flags {
                    f if f & 8 != 0 => "sound/weapons/explosions/explode3.wav",
                    f if f & 2 != 0 => "sound/weapons/explosions/explode4.wav",
                    _ => "sound/weapons/explosions/explode1.wav",
                }),
                wreck: Some(super::wreck::barrel()),
                ..Default::default()
            })
        }
        _ => {
            // The stations stand in the way whatever becomes of them. Of two, harm makes an end;
            // the tanks have no broken version.
            class.strip_prefix("misc_model_")?;
            let (min, max) = sized(e, 15.);
            let or = |or| Some(some(number(e, "health")).unwrap_or(or));
            let (health, goes) = match class.as_str() {
                "misc_model_borg_disnode" => (or(40.), false),
                "misc_model_plasma_filter" => (or(1.), true),
                _ => (None, false),
            };
            let quiet = flags & QUIET != 0;
            let wreck = health.map(|_| super::wreck::broken(e, (max - min).max_element() * 0.5, quiet));
            let sound = health.filter(|_| !quiet).map(|_| BREAKS);
            Some(Fixture { min, max, solid: true, health, goes, stays_solid: true, empties: used_up(&class).is_some(), sound, wreck, ..Default::default() })
        }
    }
}

/// The model a station shows once it has nothing left, which the game's program names by its class
/// whatever model the map gives it. The others that restore something have none there.
pub(super) fn used_up(class: &str) -> Option<&'static str> {
    Some(match class.strip_prefix("misc_model_")? {
        "borg_ammo" => "models/mapobjects/borg/plugin_in.md3",
        "borg_health" => "models/mapobjects/borg/plugin2_in.md3",
        "stasis_ammo" => "models/mapobjects/stasis/plugin_in.md3",
        "stasis_health" => "models/mapobjects/stasis/plugin2_in.md3",
        "stasis_ammo_floor" => "models/mapobjects/stasis/plugin_floor_in.md3",
        "stasis_health_floor" => "models/mapobjects/stasis/plugin2_floor_in.md3",
        "stasis_crystal_station" => "models/mapobjects/stasis/alien_ammo2_b.md3",
        "borg_crystal_station" => "models/mapobjects/borg/alien_ammo2_b.md3",
        "scav_crystal_station" => "models/mapobjects/scavenger/alien_ammo2_b.md3",
        "dn_crystal_station" => "models/mapobjects/dn/alien_ammo2_b.md3",
        "forge_mega_ammo" => "models/mapobjects/forge/power_up_bossoff.md3",
        _ => return None,
    })
}

/// The versions of itself besides the whole one that it can come to show, and their models.
pub(super) fn versions(e: &Keys, model: &str) -> Vec<(Version, String)> {
    // A mine that has been shot is seen until it goes off.
    if e.get("classname").is_some_and(|c| c.eq_ignore_ascii_case(mines::CLASS)) {
        return vec![(Version::Broken, model.to_owned())];
    }
    let Some(fixture) = fixture(e) else { return Vec::new() };
    let Some(stem) = model.len().checked_sub(4).and_then(|end| model.get(..end)) else { return Vec::new() };
    let mut out = Vec::new();
    if let Some(empty) = e.get("classname").and_then(|c| used_up(&c.to_ascii_lowercase())) {
        out.push((Version::Used, empty.to_owned()));
    }
    if fixture.used == Use::Once {
        out.push((Version::Used, model.to_owned()));
    }
    if fixture.used == Use::Swaps {
        out.push((Version::Used, format!("{stem}_u1.md3")));
    }
    if !fixture.goes && (fixture.health.is_some() || fixture.used == Use::Breaks) {
        out.push((Version::Broken, format!("{stem}_d1.md3")));
    }
    out
}

/// The model of an entity whose class alone says what it is, and that may show versions of it.
pub(super) fn own_model(e: &Keys) -> Option<&'static str> {
    e.get("classname").filter(|c| c.eq_ignore_ascii_case(mines::CLASS)).map(|_| mines::MODEL)
}

/// Its class says what it is drawn as, whatever model the map names.
pub(super) fn names_none(e: &Keys) -> bool {
    e.get("classname").is_some_and(|c| c.eq_ignore_ascii_case(BARREL) || c.eq_ignore_ascii_case(TURRET))
}
/// The models of an entity that names none, each with where it is, ahead and up, from the entity's
/// own place.
pub(super) fn models(e: &Keys, id: usize) -> Vec<(String, Vec3)> {
    let flags = flags(e);
    match e.get("classname").map(|c| c.to_ascii_lowercase()).as_deref() {
        Some(BARREL) => {
            let model = match flags {
                f if f & 8 != 0 => "models/mapobjects/cargo/barrel_wood2.md3".to_owned(),
                f if f & 2 != 0 => "models/mapobjects/scavenger/k_barrel.md3".to_owned(),
                // The game takes any of the three by chance; here each keeps its own (assumed).
                _ => format!("models/mapobjects/cargo/barrel{}.md3", id % 3),
            };
            vec![(model, Vec3::ZERO)]
        }
        // The base, the arm on it and the head on that.
        Some(TURRET) => super::turrets::models(e)[..3].iter().map(|name| name.to_string()).zip(super::turrets::stands(e)).collect(),
        _ => Vec::new(),
    }
}

/// Use, on what is within reach of the player's hand.
pub fn tick(world: &mut World, moment: &Moment) {
    if !moment.using {
        return;
    }
    if let Some(id) = world.fixture_at_hand(world.arsenal.eye, world.arsenal.forward, REACH) {
        world.set_off_by(id, world.player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(class: &str, more: &[(&str, &str)]) -> Keys {
        more.iter().chain(&[("classname", class)]).map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// TC-5 (R-EF-003.C5): a map entity's flags say what stands in the way and what breaking does.
    #[test]
    fn flags_say_what_a_model_does() {
        let crate_ = |flags: &str, more: &[(&str, &str)]| fixture(&keys("misc_model_breakable", &[&[("spawnflags", flags)][..], more].concat()));
        assert_eq!(crate_("0", &[]), None, "scenery");
        let solid = crate_("1", &[("mins", "-8 -8 0"), ("maxs", "0 0 0")]).unwrap();
        assert_eq!((solid.solid, solid.min, solid.max, solid.changes()), (true, vec3(-8., -8., 0.), Vec3::splat(16.), false));
        let breaks = crate_("5", &[("health", "40"), ("splashDamage", "10"), ("splashRadius", "64")]).unwrap();
        assert_eq!((breaks.health, breaks.stays_solid, breaks.goes, breaks.blast), (Some(40.), true, false, Some((10., 64.))));
        let quiet = crate_("2057", &[("health", "40"), ("splashdamage", "10"), ("splashradius", "64")]).unwrap();
        assert_eq!((quiet.goes, quiet.blast, quiet.sound), (true, None, None));
        let named = |flags| crate_(flags, &[("targetname", "it")]).unwrap().used;
        assert_eq!([named("1"), named("65"), named("96")], [Use::Breaks, Use::Nothing, Use::Swaps]);
        assert!(crate_("192", &[]).unwrap().by_hand);
        let station = fixture(&keys("misc_model_borg_ammo", &[("health", "0")])).unwrap();
        assert_eq!((station.solid, station.health, station.used), (true, None, Use::Fires));
        assert_eq!(fixture(&keys("misc_model_borg_disnode", &[("health", "20")])).unwrap().health, Some(20.));
        assert_eq!(fixture(&keys("misc_model", &[])), None);
        let switch = |flags| fixture(&keys(STASIS_SWITCH, &[("spawnflags", flags), ("mins", "-12 -9 -10")])).unwrap();
        assert_eq!((switch("0").by_hand, switch("1").by_hand, switch("0").used, switch("0").min), (true, false, Use::Once, vec3(-12., -9., -10.)));
    }

    /// TC-5 (R-EF-003.C5): a changed model's file is named after the whole one's.
    #[test]
    fn versions_are_named_after_the_whole_model() {
        let of = |flags: &str| versions(&keys("misc_model_breakable", &[("spawnflags", flags), ("health", "5"), ("targetname", "it")]), "models/a/Lamp.md3");
        assert_eq!(of("1"), [(Version::Broken, "models/a/Lamp_d1.md3".to_owned())]);
        assert_eq!(of("96"), [(Version::Used, "models/a/Lamp_u1.md3".to_owned()), (Version::Broken, "models/a/Lamp_d1.md3".to_owned())]);
        assert_eq!(of("9"), []);
    }

    /// TC-9 (R-EF-007.C5): a station's used-up model is the one its class has, whatever it stands as.
    #[test]
    fn a_station_has_a_used_up_model_by_its_class() {
        let of = |class| {
            let e = keys(class, &[]);
            (fixture(&e).is_some_and(|f| f.changes()), versions(&e, "models/mapobjects/borg/plugin2.md3"))
        };
        let shows = |model: &str| (true, vec![(Version::Used, format!("models/mapobjects/{model}.md3"))]);
        assert_eq!(of("misc_model_borg_health"), shows("borg/plugin2_in"));
        assert_eq!(of("misc_model_borg_ammo"), shows("borg/plugin_in"));
        assert_eq!(of("misc_model_stasis_health_floor"), shows("stasis/plugin2_floor_in"));
        assert_eq!(of("misc_model_scav_crystal_station"), shows("scavenger/alien_ammo2_b"));
        assert_eq!(of("misc_model_forge_mega_ammo"), shows("forge/power_up_bossoff"));
        assert_eq!(of("misc_model_forge_ammo"), (false, vec![]));
    }

    /// TC-8 (R-EF-003.C7): a barrel and a turret name no model, and have theirs all the same.
    #[test]
    fn what_names_no_model_has_one() {
        let of = |class, flags| models(&keys(class, &[("spawnflags", flags)]), 4);
        assert_eq!(of("object_cargo_barrel1", "0"), [("models/mapobjects/cargo/barrel1.md3".to_owned(), Vec3::ZERO)]);
        assert_eq!(of("object_cargo_barrel1", "8")[0].0, "models/mapobjects/cargo/barrel_wood2.md3");
        let turret = of("misc_turret", "0");
        assert_eq!(turret.iter().map(|m| m.1).collect::<Vec<_>>(), [vec3(0., 0., -8.), vec3(0., 0., -8.), vec3(18., 0., 4.)]);
        assert_eq!(of("misc_turret", "259")[0].0, "models/mapobjects/forge/turret.md3");
        assert_eq!(of("misc_model_breakable", "0"), []);
    }
}
