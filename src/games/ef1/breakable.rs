//! A `func_breakable`: brushes that break when they are hit or set off, and are gone for good. What
//! the flags mean is worked out from how the maps use them: those with flag 1 give no health and
//! always have a name, so nothing but being set off breaks them; the one with flag 64 and health
//! starts a scene as it breaks, which being set off mustn't do; those with 128 are out of reach of
//! shots or work like a usable brush's (assumed, all three).
use crate::arena::script::quake::Harm;
use crate::arena::script::world::World;
use macroquad::prelude::Vec3;

const UNHARMED: u32 = 1;
const USE_KEEPS: u32 = 64;
/// What one takes where the map doesn't say (assumed): many say nothing, and have targets.
const HEALTH: f32 = 10.;
/// How far above the feet the game takes a body's place to be.
const BODY_ORIGIN: f32 = 24.;

pub fn is(world: &World, id: usize) -> bool {
    world.ents[id].class.eq_ignore_ascii_case("func_breakable")
}
fn number(world: &World, id: usize, key: &str) -> Option<f32> {
    world.ents[id].key(key).and_then(|v| v.trim().parse().ok()).filter(|n: &f32| *n > 0. && n.is_finite())
}
fn has(world: &World, id: usize, flag: u32) -> bool {
    number(world, id, "spawnflags").unwrap_or(0.) as u32 & flag != 0
}

/// What it can take, for one that hits can break.
pub fn health(world: &World, id: usize) -> Option<f32> {
    (is(world, id) && !has(world, id, UNHARMED)).then(|| number(world, id, "health").unwrap_or(HEALTH))
}

/// Set off by something.
pub fn set_off(world: &mut World, id: usize, by: usize) {
    if !has(world, id, USE_KEEPS) {
        shatter(world, id, by);
    }
}

/// Its pieces, from the middle of its brushes and away from the one who broke it.
fn throw_pieces(world: &mut World, id: usize, by: usize, blast: bool) {
    let Some((low, high)) = world.bounds_of(id) else { return };
    let middle = (low + high) * 0.5;
    let away = (by == world.player).then(|| middle - world.ents[by].origin - Vec3::Z * BODY_ORIGIN).and_then(Vec3::try_normalize);
    let material = number(world, id, "material").unwrap_or(0.) as u32;
    let wreck = super::wreck::brush(material, (high - low).length(), away.unwrap_or(Vec3::Z), blast);
    world.wreck(middle, wreck);
}

/// It breaks: its targets go off, and what it says of harm is done round it.
pub fn shatter(world: &mut World, id: usize, by: usize) {
    if world.ents[id].removed {
        return;
    }
    let at = world.sounds_from(id);
    let e = &mut world.ents[id];
    // First, as what it sets off may come back to it.
    e.removed = true;
    e.solid = false;
    e.count_hits(None);
    let (target, noise) = (e.target().to_owned(), e.key("noise").map(str::to_owned));
    world.collision_dirty = true;
    let blast = number(world, id, "splashdamage").zip(number(world, id, "splashradius"));
    if let Some((damage, radius)) = blast {
        world.harms.push(Harm { at, by: None, damage, radius, means: "explosion".into(), flat: false });
    }
    // Which sound goes with which material is assumed.
    let glass = matches!(number(world, id, "material").map(|n| n as u32), Some(1 | 2));
    let sound = noise.unwrap_or_else(|| if glass { "sound/weapons/explosions/glassbreak1.wav" } else { "sound/weapons/explosions/cargoexplode.wav" }.into());
    world.say_sound(sound, at, false);
    throw_pieces(world, id, by, blast.is_some());
    if !target.is_empty() {
        world.fire_named(&target, Some(by));
    }
}
