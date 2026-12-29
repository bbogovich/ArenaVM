//! What Elite Force's maps place for the player: weapons and ammunition to pick up, from
//! `ext_data/items.dat`, and the stations that restore health, armour and ammunition.
use super::weapons::{add_ammo, blocks, give, heard, held, most, raise_most, Tables, EMPTY_SOUND};
use crate::arena::script::arms::{Moment, Refill};
use crate::arena::script::fixtures::Version;
use crate::arena::script::arsenal::ray_box;
use crate::arena::script::lang::Value;
use crate::arena::script::world::{sound_path, Ent, World};
use super::placed;
use crate::collision::World as Solid;
use macroquad::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// A weapon, by its name in the weapons' table.
    Weapon(String),
    /// Ammunition for one of the pools.
    Ammo(usize),
    /// Something a level's script asks for.
    Other,
}
/// An item of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub class: String,
    pub model: String,
    pub count: i32,
    pub min: Vec3,
    pub max: Vec3,
    pub kind: Kind,
    pub sound: String,
}

const PICKUP_SOUND: &str = "sound/weapons/w_pkup.wav";

/// Read `items.dat`.
pub fn read_items(text: &str) -> Vec<Item> {
    let mut items = Vec::new();
    for block in blocks(text) {
        let get = |key: &str| block.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        let Some(class) = get("classname") else { continue };
        let tag = get("tag").unwrap_or_default().to_ascii_lowercase();
        let kind = match tag.as_str() {
            "ammo_starfleet" => Kind::Ammo(1),
            "ammo_alien" => Kind::Ammo(2),
            "ammo_phaser" => Kind::Ammo(3),
            tag => tag.strip_prefix("wp_").map_or(Kind::Other, |name| Kind::Weapon(name.to_owned())),
        };
        items.push(Item {
            class: class.to_ascii_lowercase(),
            model: get("worldmodel").map(sound_path).unwrap_or_default(),
            count: get("count").and_then(|c| c.trim().parse().ok()).unwrap_or(0),
            min: get("min").and_then(crate::bsp::vector).unwrap_or(vec3(-16., -16., -2.)),
            max: get("max").and_then(crate::bsp::vector).unwrap_or(Vec3::splat(16.)),
            kind,
            sound: get("pickupsound").map_or_else(|| PICKUP_SOUND.to_owned(), sound_path),
        });
    }
    items
}

/// An item's spawnflags, from the program.
const NOT_FOR_THE_PLAYER: u32 = 2;
const NOT_BY_TOUCH: u32 = 8;
const WAITS_UNSEEN: u32 = 0x20;
fn flags(e: &Ent) -> u32 {
    e.key("spawnflags").and_then(|f| f.trim().parse::<f32>().ok()).map_or(0, |f| f as u32)
}
fn number(e: &Ent, name: &str) -> Option<f32> {
    match e.vars.get(name) {
        Some(Value::Float(n)) => Some(*n),
        _ => None,
    }
}
fn set(e: &mut Ent, name: &str, value: f32) {
    e.vars.insert(name.into(), Value::Float(value));
}
fn count_key(e: &Ent) -> Option<i32> {
    e.key("count").and_then(|c| c.trim().parse::<f32>().ok()).map(|c| c as i32).filter(|c| *c > 0)
}
/// What is set on an item the player is to be given wherever they stand.
const GIVEN: &str = "given";

fn item_of<'a>(tables: &'a Tables, e: &Ent) -> Option<&'a Item> {
    let may_be = e.class.contains('_') && !e.class.starts_with("trigger") && !e.class.starts_with("func");
    tables.items.iter().filter(|_| may_be).find(|i| i.class.eq_ignore_ascii_case(&e.class))
}

/// A level has begun: items come to lie where they are drawn, and those that wait for something to
/// set them off aren't there yet.
pub fn prepare(world: &mut World, tables: &Tables, solid: Option<&Solid>) {
    for e in &mut world.ents {
        let Some(item) = item_of(tables, e) else { continue };
        let flags = flags(e);
        e.loose = true;
        e.hidden |= flags & WAITS_UNSEEN != 0;
        if let Some(solid) = solid.filter(|_| flags & placed::SUSPENDED == 0) {
            let size = placed::Item { model: String::new(), min: item.min, max: item.max };
            e.origin = placed::dropped(solid, e.origin, &size);
            e.start_origin = e.origin;
        }
    }
}

/// A `target_give`, or an item, is set off. True for those: nothing else follows from it.
pub fn fired(world: &mut World, id: usize) -> bool {
    let Some(tables) = super::weapons::tables(world) else { return false };
    if world.ents[id].class == "target_give" {
        for target in world.ents[id].key("target").map(|t| world.all_named(t)).unwrap_or_default() {
            set(&mut world.ents[target], GIVEN, 1.);
        }
        return true;
    }
    let e = &mut world.ents[id];
    if item_of(&tables, e).is_none() {
        return false;
    }
    if e.hidden {
        e.hidden = false;
    } else {
        set(e, GIVEN, 1.);
    }
    true
}

/// What the scavenger rifle comes with, whatever the map or the table says, easiest first.
const SCAVENGER_AMMO: [i32; 3] = [40, 30, 20];
/// What a crystal gives whose place on the map doesn't say.
const CRYSTAL: i32 = 75;

/// Give the player an item, if it does them any good.
fn take(world: &mut World, tables: &Tables, id: usize, item: &Item) -> bool {
    let placed = count_key(&world.ents[id]);
    match &item.kind {
        Kind::Weapon(name) => {
            let Some(def) = tables.weapons.iter().find(|d| d.name == *name) else { return false };
            let new = give(world, tables, def);
            let amount = if name == "scavenger_rifle" { SCAVENGER_AMMO[super::skill::of(world)] } else { placed.unwrap_or(if item.count > 0 { item.count } else { 50 }) };
            let added = def.ammo > 0 && add_ammo(world, tables, def.ammo, amount) > 0;
            // A new weapon comes out, unless the player is firing or it is a tool (assumed).
            if new && world.arms.pulled.is_none() && world.arsenal.weapons.iter().any(|w| w.name == *name && !w.tool) {
                world.arsenal.select(name);
            }
            new || added
        }
        Kind::Ammo(pool) => add_ammo(world, tables, *pool, placed.unwrap_or(CRYSTAL)) > 0,
        Kind::Other => true,
    }
}

/// The player's body and an item's box overlap.
fn touching(feet: Vec3, at: Vec3, min: Vec3, max: Vec3) -> bool {
    let p = &super::PROFILE;
    let (lo, hi) = (feet - vec3(p.half_width, p.half_width, 0.), feet + vec3(p.half_width, p.half_width, p.body));
    (at + min).cmple(hi).all() && (at + max).cmpge(lo).all()
}

/// A station that restores something, by what its class says it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Station {
    /// Health, and armour with it.
    Health,
    /// Starfleet ammunition.
    Energy,
    /// Raises how much ammunition can be carried and fills both kinds, once.
    Mega,
    /// Crystals, which are taken by touch.
    Crystal,
}
pub fn station_of(class: &str, flags: u32) -> Option<Station> {
    let class = class.strip_prefix("misc_model_")?;
    if class.ends_with("_crystal_station") {
        Some(Station::Crystal)
    } else if class == "forge_mega_ammo" || (class == "forge_ammo" && flags & 0x10 != 0) {
        Some(Station::Mega)
    } else if class.contains("_ammo") {
        Some(Station::Energy)
    } else {
        class.contains("_health").then_some(Station::Health)
    }
}
/// What a station holds that its place on the map gives no figure for.
fn holds(station: Station, skill: usize) -> i32 {
    match station {
        Station::Health => [100, 75, 50][skill],
        Station::Energy => [150, 100, 100][skill],
        Station::Crystal => CRYSTAL,
        Station::Mega => 1,
    }
}
/// How far ahead Use reaches, and how far from a station the player may go before it stops
/// (the second assumed).
const REACH: f32 = 96.;
const LEAVES: f32 = 128.;
/// A station gives a little at a time: its first after this long, and then once a server frame,
/// twenty times a second (assumed).
const BEAT: f32 = 0.05;
const HEALTH_SOUND: &str = "sound/player/suithealth.wav";
const ENERGY_SOUND: &str = "sound/player/suitenergy.wav";
const MEGA_SOUND: &str = "sound/player/superenergy.wav";
const LEFT: &str = "left";
const NEXT: &str = "next";

fn bounds(e: &Ent) -> (Vec3, Vec3) {
    let corner = |key: &str, or: f32| e.key(key).and_then(crate::bsp::vector).unwrap_or(Vec3::splat(or));
    (corner("mins", -15.), corner("maxs", 15.))
}

/// Whether a station has anything for the player as they are.
fn needed(world: &World, tables: &Tables, station: Station) -> bool {
    match station {
        Station::Health => world.player_health < super::skill::max_health(world) || world.arsenal.armor < super::skill::max_health(world),
        Station::Energy => held(world, 1) < most(world, tables, 1),
        Station::Mega => true,
        Station::Crystal => held(world, 2) < most(world, tables, 2),
    }
}

/// How much a station has left.
fn left_in(world: &World, e: &Ent, station: Station) -> i32 {
    number(e, LEFT).map_or_else(|| count_key(e).unwrap_or_else(|| holds(station, super::skill::of(world))), |n| n as i32)
}

/// What a station has for the player as they are (`Arms::refill`). One that raises how much can be
/// carried is not asked for: it is used once, and a route says when.
pub fn refill(world: &World, id: usize) -> Option<Refill> {
    let e = &world.ents[id];
    let station = station_of(&e.class, flags(e)).filter(|s| *s != Station::Mega && e.version != Version::Broken)?;
    let tables = super::weapons::tables(world)?;
    let left = left_in(world, e, station);
    let low = |pool: usize| held(world, pool) * 3 < most(world, &tables, pool);
    let short = match station {
        Station::Health => world.player_health < 80.,
        Station::Energy => low(1),
        _ => low(2),
    };
    let more = left > 0 && needed(world, &tables, station);
    Some(Refill { short: short && left >= 20, more, running: number(e, NEXT).is_some(), by_touch: station == Station::Crystal })
}

/// One beat of a running station. What it has left, and whether it goes on.
fn give_beat(world: &mut World, tables: &Tables, station: Station, left: i32) -> (i32, bool) {
    match station {
        Station::Health => {
            let max = super::skill::max_health(world);
            let missing = (max - world.player_health).max(0.);
            let bare = (max - world.arsenal.armor).max(0.);
            let by = if missing > 0. { missing } else { bare }.min(3.).min(left as f32);
            if missing > 0. {
                world.player_health += by;
                world.arsenal.armor += bare.min(1.);
            } else {
                world.arsenal.armor += by;
            }
            let left = left - by.ceil() as i32;
            (left, left > 0 && needed(world, tables, station))
        }
        Station::Energy => {
            let left = left - add_ammo(world, tables, 1, left.min(2));
            (left, left > 0 && needed(world, tables, station))
        }
        Station::Mega => {
            let added = add_ammo(world, tables, 1, 5) + add_ammo(world, tables, 2, 5);
            (left, added > 0)
        }
        Station::Crystal => (left, false),
    }
}

/// What the player touches and uses, and the stations at work.
pub fn tick(world: &mut World, tables: &Tables, moment: &Moment) {
    let feet = moment.feet;
    let (eye, ahead) = (world.arsenal.eye, world.arsenal.forward);
    let mut used: Option<(f32, usize, Station)> = None;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        if e.removed || e.version == Version::Broken {
            continue;
        }
        if let Some(station) = station_of(&e.class, flags(e)) {
            let (min, max) = bounds(e);
            let at = e.origin;
            if station == Station::Crystal {
                let left = left_in(world, e, station);
                // The station is solid: the player stops at its side, or stands on it.
                if left > 0 && touching(feet, at, min - Vec3::ONE, max + Vec3::ONE) {
                    let got = add_ammo(world, tables, 2, left);
                    if got > 0 {
                        set(&mut world.ents[id], LEFT, (left - got) as f32);
                        drained(&mut world.ents[id], left - got);
                        heard(world, ENERGY_SOUND, at);
                    }
                }
                continue;
            }
            if moment.using && !e.hidden {
                if let Some(t) = ray_box(eye, ahead, at + min, at + max).filter(|t| *t <= REACH && used.is_none_or(|(best, ..)| *t < best)) {
                    used = Some((t, id, station));
                }
            }
            run(world, tables, id, station, feet);
            continue;
        }
        let Some(item) = item_of(tables, e) else { continue };
        let given = number(e, GIVEN).is_some();
        let flags = flags(e);
        let reached = !e.hidden && flags & (NOT_FOR_THE_PLAYER | NOT_BY_TOUCH) == 0 && touching(feet, e.origin, item.min, item.max);
        if !given && !reached {
            continue;
        }
        let taken = take(world, tables, id, item);
        if taken {
            world.ents[id].removed = true;
            heard(world, &item.sound, feet);
            for other in world.ents[id].key("target").map(|t| world.all_named(t)).unwrap_or_default() {
                world.fire(other);
            }
        } else {
            world.ents[id].vars.remove(GIVEN);
        }
    }
    if let Some((_, id, station)) = used {
        switch(world, tables, id, station);
    }
}

/// A station with nothing left shows the model it has for that.
fn drained(e: &mut Ent, left: i32) {
    if left <= 0 && super::fixtures::used_up(&e.class).is_some() {
        e.version = Version::Used;
    }
}

/// Use on a station: starts it, or stops it.
fn switch(world: &mut World, tables: &Tables, id: usize, station: Station) {
    let e = &world.ents[id];
    let at = e.origin;
    let left = left_in(world, e, station);
    if number(e, NEXT).is_some() {
        world.ents[id].vars.remove(NEXT);
        return;
    }
    if left <= 0 || !needed(world, tables, station) {
        heard(world, EMPTY_SOUND, at);
        return;
    }
    if station == Station::Mega {
        raise_most(world);
    }
    let now = world.time;
    set(&mut world.ents[id], LEFT, left as f32);
    set(&mut world.ents[id], NEXT, now + BEAT);
    heard(world, match station { Station::Health => HEALTH_SOUND, Station::Mega => MEGA_SOUND, _ => ENERGY_SOUND }, at);
}

/// A station that has been started gives what is due.
fn run(world: &mut World, tables: &Tables, id: usize, station: Station, feet: Vec3) {
    while let Some(next) = number(&world.ents[id], NEXT).filter(|next| *next <= world.time) {
        let left = number(&world.ents[id], LEFT).unwrap_or(0.) as i32;
        let (mut left, mut goes_on) = give_beat(world, tables, station, left);
        goes_on &= feet.distance(world.ents[id].origin) < LEAVES;
        if station == Station::Mega && !goes_on {
            left = 0;
        }
        let e = &mut world.ents[id];
        set(e, LEFT, left as f32);
        drained(e, left);
        if goes_on {
            set(e, NEXT, next + BEAT);
        } else {
            e.vars.remove(NEXT);
        }
    }
}
