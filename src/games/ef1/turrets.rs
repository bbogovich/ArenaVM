//! `misc_turret`: its parts, its figures and its sides, from the entity's keys and flags
//! (efgamex86.dll `0x20080fa0`, read and never run). What it does with them is
//! `arena::script::turrets`.
use super::fixtures::TURRET;
use crate::arena::script::fixtures::{Fixture, Use};
use crate::arena::script::shot_look::Part;
use crate::arena::script::turrets::Turret;
use macroquad::prelude::*;
use std::collections::BTreeMap;

type Keys = BTreeMap<String, String>;

/// Its flags: placed switched off, and of the Forge's make rather than the dreadnought's.
const START_OFF: u32 = 1;
const FORGE: u32 = 2;

fn number(e: &Keys, key: &str) -> Option<f32> {
    e.get(key)?.trim().parse::<f32>().ok().filter(|n| n.is_finite())
}
fn forge(e: &Keys) -> bool {
    number(e, "spawnflags").is_some_and(|f| f as u32 & FORGE != 0)
}

/// How fast a head's barrel frames play: one to each of the game's thinks while it fires.
pub(super) const BARREL_FRAMES: f32 = 20.;
/// The models of its base, arm and head, and of its base broken.
pub(super) fn models(e: &Keys) -> [&'static str; 4] {
    if forge(e) {
        ["models/mapobjects/forge/turret.md3", "models/mapobjects/forge/turret_neck.md3", "models/mapobjects/forge/turret_head.md3", "models/mapobjects/forge/turret_d1.md3"]
    } else {
        // The dreadnought's base has no broken model, so it stays as it was.
        ["models/mapobjects/dn/gunturret_base.md3", "models/mapobjects/dn/gunturret_arm.md3", "models/mapobjects/dn/gunturret_head.md3", "models/mapobjects/dn/gunturret_base.md3"]
    }
}

/// The bolts as the game draws them, afresh each frame (efgamex86.dll's missile functions). Which
/// end of a tail's image leads, and that a width is the whole width, are assumed.
const DREADNOUGHT_BOLT: &[Part] = &[
    Part::Tail { shader: "gfx/misc/yellowtrail", length: 64., width: (1.5, 1.5), alpha: 0.4 },
    Part::Sprite { shader: "gfx/misc/orangeparticle", radius: (24., 40.), alpha: (0.2, 0.4), tint: [1.; 3], rolls: false },
    Part::Sprite { shader: "gfx/misc/yellowparticle", radius: (6., 6.), alpha: (1., 1.), tint: [1.; 3], rolls: false },
];
const FORGE_BOLT: &[Part] = &[
    Part::Sprite { shader: "gfx/misc/sunny_flare", radius: (12., 28.), alpha: (0.6, 0.6), tint: [1.; 3], rolls: true },
    Part::Sprite { shader: "gfx/misc/dkorangeparticle", radius: (1., 17.), alpha: (0.6, 0.6), tint: [1.; 3], rolls: true },
    Part::Sprite { shader: "gfx/misc/whitering", radius: (38., 46.), alpha: (0.2, 0.2), tint: [1., 0.5, 0.2], rolls: false },
    Part::Tail { shader: "gfx/misc/orangetrail", length: 64., width: (4., 5.), alpha: 0.7 },
];

pub fn turret(e: &Keys) -> Turret {
    let forge = forge(e);
    let off = number(e, "spawnflags").is_some_and(|f| f as u32 & START_OFF != 0);
    let damage = number(e, "dmg").filter(|d| *d > 0.);
    let turned = crate::decorations::rotation(e) * Vec3::X;
    let common = Turret {
        team: if forge { "forge" } else { "dreadnought" }.into(),
        against: super::fighting::PLAYERS.into(),
        yaw: turned.y.atan2(turned.x).to_degrees(),
        base: vec3(0., 0., -8.),
        radius: number(e, "radius").filter(|r| *r > 0.).unwrap_or(512.),
        // `speed` is tenths of the degrees it turns in each 0.1 s, 3 without one.
        turn: number(e, "speed").filter(|s| *s > 0.).map_or(3., |s| s * 10.) * 10.,
        swing: 60.,
        tip: 90.,
        // Past the barrels' ends, clear of its own box (the game's shots begin 8 ahead).
        muzzle: 24.,
        means: "turret".into(),
        splash: 0.,
        splash_radius: 0.,
        wake_sound: "sound/enemies/turret/startup.wav",
        rest_sound: "sound/enemies/turret/shutdown.wav",
        move_sound: "sound/enemies/turret/move.wav",
        stop_sound: "sound/enemies/turret/stop.wav",
        search_sound: "sound/enemies/turret/ping.wav",
        ready: 1.,
        memory: 5.,
        off,
        ..Turret::default()
    };
    if forge {
        // One bolt in half a second, that bursts. Its harm is the middle skill's, until the level
        // gives it its own; `dmg` doesn't reach it.
        Turret {
            arm: vec3(14., 0., 4.),
            head: vec3(0., 0., 6.),
            shots: vec![(0., 0.)],
            cycle: 0.5,
            round: "turret/forge1".into(),
            look: FORGE_BOLT,
            speed: 500.,
            damage: 5.,
            splash: 4.,
            splash_radius: 64.,
            fire_sound: "sound/enemies/turret/ffire.wav",
            ..common
        }
    } else {
        // Two barrels, one 0.2 s after the other, every 11 thinks of 50 ms.
        let damage = damage.unwrap_or(5.);
        Turret {
            arm: Vec3::ZERO,
            head: vec3(18., 0., 12.),
            shots: vec![(0., 6.), (0.2, -6.)],
            cycle: 0.55,
            round: format!("turret/dreadnought{damage}"),
            look: DREADNOUGHT_BOLT,
            speed: 1100.,
            damage,
            fire_sound: "sound/enemies/turret/fire.wav",
            ..common
        }
    }
}

/// Where its three parts stand as the map has it, from the entity's own place.
pub(super) fn stands(e: &Keys) -> [Vec3; 3] {
    // As the model has them: the map's angle turns them where they're drawn.
    let t = Turret { yaw: 0., ..turret(e) };
    let posed = t.pose(Vec3::ZERO, Quat::IDENTITY, 0., 0.);
    [t.base, posed.arm.0, posed.head.0]
}

/// It stops the player and shots, takes `health` (100 without), and as it breaks sets off its
/// targets and bursts.
pub(super) fn fixture(e: &Keys) -> Fixture {
    let t = turret(e);
    let (base, head) = (t.base, t.pose(Vec3::ZERO, Quat::IDENTITY, 0., 0.).head.0);
    // Round its base, and its head's box as the game gives it. One box for both, so harm to the
    // base breaks it too (the game harms only the head; assumed to matter little).
    let (mut min, mut max) = (base - vec3(12., 12., 6.), base + vec3(12., 12., 6.));
    min = min.min(head - vec3(8., 8., 16.));
    max = max.max(head + vec3(8., 8., 16.));
    let splash = number(e, "splashdamage").filter(|d| *d > 0.).unwrap_or(10.);
    let radius = number(e, "splashradius").filter(|r| *r > 0.).unwrap_or(25.);
    Fixture {
        min,
        max,
        solid: true,
        health: Some(number(e, "health").filter(|h| *h > 0.).unwrap_or(100.)),
        used: Use::Switches,
        stays_solid: true,
        blast: Some((splash, radius)),
        sound: Some("sound/weapons/explosions/explode11.wav"),
        wreck: Some(super::wreck::turret(e, (max - min).max_element() * 0.5)),
        turret: Some(Box::new(t)),
        ..Fixture::default()
    }
}

/// Whether the entity is a turret.
pub(super) fn is_turret(e: &Keys) -> bool {
    e.get("classname").is_some_and(|c| c.eq_ignore_ascii_case(TURRET))
}

#[cfg(test)]
#[path = "turrets_tests.rs"]
mod tests;
