//! Elite Force's weapons: `ext_data/weapons.dat`, which says what each costs, how fast it fires and
//! what is heard, and what its shots do, which is in the game's program and not in its data
//! (`docs/games/ef/README.md` says where each figure is from). They are carried, aimed and shot by
//! the shared arsenal.
use super::items;
use crate::arena::script::arms::Moment;
use crate::arena::script::arsenal::{self, Bounces, Mode, PlayerWeapon, Round};
use crate::arena::script::homing::Homing;
use crate::arena::script::fx;
use crate::arena::script::lang::Value;
use crate::arena::script::world::{sound_path, Event, World};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::rc::Rc;

pub const WEAPONS_FILE: &str = "ext_data/weapons.dat";
pub const ITEMS_FILE: &str = "ext_data/items.dat";
/// The pools, by the number a weapon's `ammotype` gives: none, and the three kinds of power.
pub const POOLS: [&str; 4] = ["", "starfleet", "alien", "phaser"];
const POOL_NAMES: [&str; 4] = ["AMMO_NONE", "AMMO_STARFLEET", "AMMO_ALIEN", "AMMO_PHASER"];

/// One way a weapon fires, as the file has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shot {
    pub ms: f32,
    pub cost: i32,
    pub range: f32,
    pub flash_sound: String,
    pub loop_sound: String,
    pub missile: String,
    pub missile_sound: String,
    pub hit_sound: String,
}

/// A weapon of the file.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Def {
    /// Its `weapontype` without `WP_`, in lower case.
    pub name: String,
    pub class: String,
    pub model: String,
    pub icon: String,
    /// Which of `POOLS` it draws on.
    pub ammo: usize,
    pub low: i32,
    pub stop_sound: String,
    pub shots: [Shot; 2],
}

/// Both files, read.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    pub weapons: Vec<Def>,
    pub ammo_max: [i32; 4],
    pub items: Vec<items::Item>,
}

/// The blocks of a file: each line's first word in lower case, and the rest of it. Comments run to
/// the end of the line.
pub fn blocks(text: &str) -> Vec<Vec<(String, String)>> {
    let mut found = Vec::new();
    let mut open: Option<Vec<(String, String)>> = None;
    for line in text.lines() {
        match line.split("//").next().unwrap_or("").trim() {
            "" => {}
            "{" => open = Some(Vec::new()),
            "}" => found.extend(open.take()),
            line => {
                let (key, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
                if let Some(block) = &mut open {
                    block.push((key.to_ascii_lowercase(), rest.trim().trim_matches('"').to_owned()));
                }
            }
        }
    }
    found
}

/// Read `weapons.dat`. Where a block gives a figure twice the last one stands, as each line is read
/// into the same place.
pub fn read_weapons(text: &str) -> (Vec<Def>, [i32; 4]) {
    let (mut weapons, mut most) = (Vec::new(), [0; 4]);
    for block in blocks(text) {
        let get = |key: &str| block.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
        let number = |key: &str| get(key).and_then(|v| v.split_whitespace().next()).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.);
        let path = |key: &str| get(key).map(sound_path).unwrap_or_default();
        if let Some(kind) = get("weapontype") {
            let shot = |alt: &str| Shot {
                ms: number(&format!("{alt}firetime")),
                cost: number(&format!("{alt}energypershot")) as i32,
                range: number(&format!("{alt}range")),
                flash_sound: path(&format!("{alt}flashsound")),
                loop_sound: path(&format!("{alt}firingsound")),
                missile: path(&format!("{alt}missilemodel")),
                missile_sound: path(&format!("{alt}missilesound")),
                hit_sound: path(&format!("{alt}missilehitsound")),
            };
            weapons.push(Def {
                name: kind.to_ascii_lowercase().trim_start_matches("wp_").to_owned(),
                class: get("weaponclass").unwrap_or_default().to_owned(),
                model: path("weaponmodel"),
                icon: path("weaponicon"),
                ammo: (number("ammotype") as usize).min(3),
                low: number("ammolowcount") as i32,
                stop_sound: path("stopsound"),
                shots: [shot(""), shot("alt")],
            });
        } else if let Some(pool) = get("ammo").or(get("ammotype")).and_then(|name| POOL_NAMES.iter().position(|p| name.eq_ignore_ascii_case(p))) {
            most[pool] = number("ammomax") as i32;
        }
    }
    (weapons, most)
}

/// Both tables from the data; empty ones where a file is missing.
pub fn read_tables(assets: &mut Assets) -> Tables {
    let mut text = |name: &str| assets.read(name).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    let (weapons, ammo_max) = read_weapons(&text(WEAPONS_FILE));
    Tables { weapons, ammo_max, items: items::read_items(&text(ITEMS_FILE)) }
}

/// What a way of firing sends out.
enum Way {
    /// Nothing that harms: a tool, or a weapon only characters use.
    Nothing,
    /// Lines that hit at once: harm, how much more by chance, how many, and how far each may stray.
    Ray { damage: f32, extra: f32, count: u32, spread: f32 },
    Missile(Round),
    Swing { damage: f32 },
}

/// What a weapon's two ways of firing do (its program's figures, on every level of skill).
/// `docs/games/ef/README.md` lists them and what is assumed.
fn ways(name: &str) -> [Way; 2] {
    let ray = |damage, extra| Way::Ray { damage, extra, count: 1, spread: 0. };
    let straight = |speed, direct, life| Round { speed, direct, life: Some(life), own_speed: true, ..Round::default() };
    let lobbed = |speed, up, direct, splash, radius, life| Round { splash, radius, gravity: 1., lift: Vec3::Z * up, ..straight(speed, direct, life) };
    match name {
        "phaser" => [ray(4., 0.), ray(10., 0.)],
        "compression_rifle" => [ray(25., 0.), ray(150., 0.)],
        "imod" => [ray(19.2, 9.6), ray(48., 24.)],
        "scavenger_rifle" => [
            Way::Missile(straight(1500., 10., 10.)),
            Way::Missile(Round { bounces: Bounces::Walls, bounce: 0.6, ..lobbed(950., 140., 0., 60., 80., 9.) }),
        ],
        "stasis" => [Way::Missile(straight(1200., 48., 10.)), ray(40., 0.)],
        "grenade_launcher" => [
            Way::Missile(Round { bounces: Bounces::Walls, bounce: 0.6, ..lobbed(900., 120., 100., 90., 128., 6.) }),
            Way::Missile(lobbed(1600., 0., 100., 90., 128., 3.)),
        ],
        "tetrion_disruptor" => [
            Way::Ray { damage: 4., extra: 0., count: 3, spread: 275. },
            Way::Missile(Round { bounces: Bounces::Walls, ..straight(1500., 40., 4.) }),
        ],
        "dreadnought" => [ray(13., 0.), Way::Missile(straight(1280., 60., 0.5))],
        "quantum_burst" => [
            Way::Missile(Round { splash: 64., radius: 128., ..straight(900., 100., 6.) }),
            Way::Missile(Round { splash: 100., radius: 128., homing: Some(SEEKING), ..straight(500., 125., 10.) }),
        ],
        // Not found in the program; assumed.
        "proton_gun" => [ray(20., 0.), ray(20., 0.)],
        "klingon_blade" | "imperial_blade" => [Way::Swing { damage: 25. }, Way::Swing { damage: 25. }],
        _ => [Way::Nothing, Way::Nothing],
    }
}

/// How the quantum burst's second shot looks for someone: the program's times and distances.
const SEEKING: Homing = Homing { first: 0.1, every: 0.2, ahead: 1024., aside: 102.4, lost: 1. };

/// The two smaller shots beside a stasis weapon's first: how far round each goes, and its key.
const SIDE_SHOTS: [f32; 2] = [5., -5.];
fn side_round(def: &Def) -> Round {
    Round { speed: 1100., direct: 24., life: Some(10.), own_speed: true, means: def.name.clone(), hit_sound: def.shots[0].hit_sound.clone(), ..Round::default() }
}
fn side_key(name: &str) -> String {
    format!("{WEAPONS_FILE}#{name}/side")
}

/// The mark a hit leaves on a wall, and its radius (which goes with which weapon is assumed).
fn wall_mark(name: &str, mode: usize) -> (&'static str, f32) {
    match (name, mode) {
        ("compression_rifle", 1) => ("gfx/damage/hole_lg_mrk", 12.),
        ("quantum_burst" | "grenade_launcher", _) | ("scavenger_rifle", 1) => ("gfx/damage/burnmark4", 32.),
        ("scavenger_rifle" | "stasis", _) | ("tetrion_disruptor", 1) => ("gfx/damage/plasma_mrk", 6.),
        _ => ("gfx/damage/burnmark3", 4.),
    }
}

/// The weapon the shared arsenal carries for one of the file's, and the flights of its shots, each
/// by the name `Mode::projectile_path` gives it.
pub fn build(def: &Def) -> (PlayerWeapon, Vec<(String, Round)>) {
    let mut weapon = PlayerWeapon { name: def.name.clone(), type_name: def.class.to_ascii_lowercase(), path: format!("{WEAPONS_FILE}#{}", def.name), tool: true, ..PlayerWeapon::default() };
    let mut rounds = Vec::new();
    for (i, way) in ways(&def.name).into_iter().enumerate() {
        let shot = &def.shots[i];
        let mode = &mut weapon.modes[i];
        *mode = Mode { ammo: POOLS[def.ammo].to_owned(), required: shot.cost, range: shot.range, means: def.name.clone(), ..Mode::default() };
        weapon.tool &= matches!(way, Way::Nothing);
        match way {
            Way::Nothing => {}
            Way::Ray { damage, extra, count, spread } => {
                (mode.bullet, mode.damage, mode.extra, mode.bullets, mode.spread) = (true, damage, extra, count, Vec2::splat(spread));
            }
            Way::Swing { damage } => (mode.melee, mode.damage, mode.range) = (true, damage, shot.range.clamp(0., 96.)),
            Way::Missile(round) => {
                mode.projectile_path = format!("{WEAPONS_FILE}#{}/{i}", def.name);
                mode.burst = if round.splash > 0. { round.radius } else { 0. };
                let (mark, radius) = wall_mark(&def.name, i);
                rounds.push((mode.projectile_path.clone(), Round { means: def.name.clone(), mark: (mark.into(), radius), hit_sound: shot.hit_sound.clone(), ..round }));
            }
        }
    }
    if def.name == "phaser" {
        // Out of power it still fires, weakly.
        weapon.modes[2] = Mode { damage: 1., required: 0, ammo: String::new(), ..weapon.modes[0].clone() };
    }
    if def.name == "stasis" {
        rounds.push((side_key(&def.name), side_round(def)));
    }
    (weapon, rounds)
}

/// A weapon by the path `build` gave it.
pub fn weapon(assets: &mut Assets, path: &str) -> Option<PlayerWeapon> {
    let name = path.rsplit('#').next()?;
    read_tables(assets).weapons.iter().find(|d| d.name.eq_ignore_ascii_case(name)).map(|d| build(d).0)
}

/// The tables, once `ready` has read them.
pub fn tables(world: &World) -> Option<Rc<Tables>> {
    world.arms.tables.clone()?.downcast::<Tables>().ok()
}
/// Give the level these tables, and the flights of what the weapons shoot.
pub fn equip(world: &mut World, tables: Tables) -> Rc<Tables> {
    for def in &tables.weapons {
        for (key, round) in build(def).1 {
            world.rounds.insert(key, Some(round));
        }
    }
    for (key, round) in super::fighting::rounds(&tables) {
        world.rounds.insert(key, Some(round));
    }
    let tables = Rc::new(tables);
    world.arms.tables = Some(tables.clone());
    tables
}
fn ready(world: &mut World, assets: &mut Assets) -> Rc<Tables> {
    match tables(world) {
        Some(tables) => tables,
        None => {
            let read = read_tables(assets);
            equip(world, read)
        }
    }
}

/// How much of a pool the player can hold. A station that adds to what can be held raises it for
/// the rest of the game.
const RAISED: &str = "ammunition_raised";
pub const RAISED_TO: i32 = 999;
pub fn most(world: &World, tables: &Tables, pool: usize) -> i32 {
    let raised = world.game_vars.contains_key(RAISED) && (pool == 1 || pool == 2);
    if raised { RAISED_TO } else { tables.ammo_max[pool] }
}
pub fn raise_most(world: &mut World) {
    world.game_vars.insert(RAISED.into(), Value::Float(1.));
}
pub fn held(world: &World, pool: usize) -> i32 {
    world.arsenal.ammo.get(POOLS[pool]).copied().unwrap_or(0)
}
/// Add to a pool, up to the most it holds. How much went in.
pub fn add_ammo(world: &mut World, tables: &Tables, pool: usize, amount: i32) -> i32 {
    let room = (most(world, tables, pool) - held(world, pool)).max(0);
    let added = amount.clamp(0, room);
    if added > 0 {
        *world.arsenal.ammo.entry(POOLS[pool].to_owned()).or_default() += added;
    }
    added
}

/// Where a weapon comes among the others: the file's order, which is the program's.
fn order(tables: &Tables, name: &str) -> usize {
    tables.weapons.iter().position(|d| d.name == name).unwrap_or(usize::MAX)
}
/// Take a weapon, in its place among those carried. False if it was carried already.
pub fn give(world: &mut World, tables: &Tables, def: &Def) -> bool {
    let arsenal = &mut world.arsenal;
    if arsenal.weapons.iter().any(|w| w.name == def.name) {
        return false;
    }
    let mine = order(tables, &def.name);
    let at = arsenal.weapons.iter().position(|w| order(tables, &w.name) > mine).unwrap_or(arsenal.weapons.len());
    arsenal.weapons.insert(at, Rc::new(build(def).0));
    if let Some(current) = arsenal.current.as_mut().filter(|c| **c >= at) {
        *current += 1;
    }
    true
}

/// What the player has on a map that nothing was carried into. What the campaign would have given
/// by then isn't in the data the maps come with; this set is assumed, the same for every map.
pub fn start(world: &mut World, assets: &mut Assets, solid: &Solid) {
    // One who arrives with nothing has all the health the choice of skill allows.
    world.player_health = super::skill::max_health(world);
    outfit(world, assets);
    if let Some(tables) = tables(world) {
        items::prepare(world, &tables, Some(solid));
    }
}
fn outfit(world: &mut World, assets: &mut Assets) {
    let tables = ready(world, assets);
    for (name, pool, amount) in [("phaser", 3, 50), ("compression_rifle", 1, 100)] {
        if let Some(def) = tables.weapons.iter().find(|d| d.name == name) {
            give(world, &tables, def);
            add_ammo(world, &tables, pool, amount);
            world.arsenal.select(name);
        }
    }
}

/// Taking another weapon out keeps the player from firing this long (assumed).
pub const CHANGE: f32 = 0.45;
const CHANGE_SOUND: &str = "sound/weapons/change.wav";
pub const EMPTY_SOUND: &str = "sound/weapons/noammo.wav";
/// How long a trigger pulled on nothing keeps the player from firing.
const EMPTY: f32 = 0.5;
/// The phaser's power comes back while it isn't fired, this much a second up to so much (assumed).
const REFILL: f32 = 5.;
const REFILL_TO: i32 = 50;
/// A mark further off than this is left out: it is too small to see, or on the sky (assumed).
const MARK_REACH: f32 = 2000.;

pub fn heard(world: &mut World, sound: &str, at: Vec3) {
    if !sound.is_empty() {
        world.events.push(Event::Sound(sound.to_owned(), at));
    }
}

/// Whether a weapon has what one of its ways of firing costs. A tool always has.
fn can_fire(world: &World, weapon: &PlayerWeapon) -> bool {
    weapon.modes[..2].iter().any(|m| m.required <= 0 || world.arsenal.ammo.get(&m.ammo).copied().unwrap_or(0) >= m.required)
}

/// The trigger is held on one way of firing.
pub fn fire(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize) {
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let begins = world.arms.pulled != Some(mode);
    (world.arms.pulled, world.arms.pulled_now) = (Some(mode), true);
    let now = world.time;
    // Not before the weapon just chosen is out, which the next tick sees to.
    if now < world.arsenal.ready_at || world.arms.out.as_ref().is_some_and(|out| *out != weapon.name) {
        return;
    }
    let Some(tables) = tables(world) else { return };
    let Some(def) = tables.weapons.iter().find(|d| d.name == weapon.name) else { return };
    let (spec, shot, eye) = (&weapon.modes[mode], &def.shots[mode], world.arsenal.eye);
    let pool = held(world, def.ammo);
    let mut using = mode;
    if spec.required > pool {
        if weapon.modes[2].damage > 0. {
            using = 2;
        } else {
            heard(world, EMPTY_SOUND, eye);
            world.arsenal.ready_at = now + EMPTY;
            // With nothing left for either way the best weapon that can fire comes out.
            if !can_fire(world, &weapon) {
                if let Some(slot) = (0..world.arsenal.weapons.len()).rev().find(|&s| !world.arsenal.weapons[s].tool && can_fire(world, &world.arsenal.weapons[s])) {
                    world.arsenal.choose(slot);
                }
            }
            return;
        }
    } else if spec.required > 0 {
        world.arsenal.ammo.insert(POOLS[def.ammo].to_owned(), pool - spec.required);
    }
    // The next shot is due so long after this one was, not after the frame that noticed.
    let due = world.arsenal.ready_at;
    world.arsenal.ready_at = if now - due < 0.05 { due } else { now } + (shot.ms / 1000.).max(0.05);
    // A weapon with a sound that goes on while it fires starts it with the other.
    if begins || shot.loop_sound.is_empty() {
        heard(world, &shot.flash_sound, eye);
    }
    if !shot.loop_sound.is_empty() {
        world.clip_loops.insert(world.player, shot.loop_sound.clone());
    }
    heard(world, &shot.missile_sound, eye);
    world.arsenal.shots += 1;
    if weapon.tool || (using == 2 && macroquad::rand::gen_range(0., 1.) < 0.5) {
        return;
    }
    world.arsenal.mode = using;
    world.arms.shot = Some((mode, now));
    arsenal::shoot(world, assets, solid, None);
    let (ahead, player) = (world.arsenal.forward, world.player);
    if def.name == "stasis" && mode == 0 {
        for turn in SIDE_SHOTS {
            let way = Quat::from_rotation_z(turn.to_radians()) * ahead;
            arsenal::launch(world, assets, &side_key(&def.name), eye + ahead * 24., way, player);
        }
    }
    let spec = &weapon.modes[using];
    if let Some(solid) = solid.filter(|_| spec.bullet) {
        let (reach, who) = arsenal::trace(world, Some(solid), eye, ahead, spec.range, player);
        let hit = solid.shot_sweep(eye, eye + ahead * (reach + 2.), Vec3::ZERO);
        if who.is_none() && reach < MARK_REACH.min(spec.range) && hit.fraction < 1. {
            let (mark, radius) = wall_mark(&def.name, mode);
            fx::mark(world, mark, radius, eye + ahead * reach, hit.normal);
        }
    }
}

/// Each frame: what is picked up and used, the weapon coming out, and what goes on or stops with
/// the trigger.
pub fn tick(world: &mut World, assets: &mut Assets, moment: &Moment) {
    let tables = ready(world, assets);
    let now = world.time;
    if world.player_health > 0. {
        items::tick(world, &tables, moment);
        super::zoom::tick(world);
    super::fixtures::tick(world, moment);
    }
    if !std::mem::take(&mut world.arms.pulled_now) && world.arms.pulled.take().is_some() && world.clip_loops.remove(&world.player).is_some() {
        let stop = world.arsenal.weapon().and_then(|w| tables.weapons.iter().find(|d| d.name == w.name)).map(|d| d.stop_sound.clone());
        heard(world, &stop.unwrap_or_default(), moment.feet);
    }
    let out = world.arsenal.weapon().map(|w| w.name.clone());
    if out != world.arms.out {
        if world.arms.out.is_some() {
            world.arsenal.ready_at = now + CHANGE;
            heard(world, CHANGE_SOUND, moment.feet);
            world.clip_loops.remove(&world.player);
        }
        (world.arms.out, world.arms.out_at) = (out, now);
    }
    if world.arms.pulled.is_none() && held(world, 3) < REFILL_TO && world.arsenal.weapons.iter().any(|w| w.name == "phaser") {
        world.arms.refill += moment.dt * REFILL;
        let whole = world.arms.refill.floor();
        world.arms.refill -= whole;
        add_ammo(world, &tables, 3, whole as i32);
    }
    // For the display, which shows for a moment that a figure has changed.
    let (health, ammo) = (world.player_health, world.arsenal.weapon().map_or(0, |w| world.arsenal.ammo.get(&w.modes[0].ammo).copied().unwrap_or(0)));
    if health != world.arms.health.0 {
        world.arms.health = (health, if health > world.arms.health.0 { now } else { world.arms.health.1 });
    }
    if ammo != world.arms.ammo.0 {
        world.arms.ammo = (ammo, now);
    }
}

/// The commands `default.cfg` binds: `weapon` with a number, the next and the one before.
pub fn command(world: &mut World, command: &str) {
    let Some(tables) = tables(world) else { return };
    let step = match command {
        "weapnext" => 1,
        "weapprev" => -1,
        _ => {
            let wanted = command.strip_prefix("weapon ").and_then(|n| n.parse::<usize>().ok()).and_then(|n| tables.weapons.get(n));
            if let Some(def) = wanted {
                world.arsenal.select(&def.name);
            }
            return;
        }
    };
    // Those with nothing to fire are passed by (assumed).
    let count = world.arsenal.weapons.len() as i32;
    let from = world.arsenal.current.map_or(0, |c| c as i32);
    if let Some(slot) = (1..count).map(|by| (from + by * step).rem_euclid(count) as usize).find(|&s| can_fire(world, &world.arsenal.weapons[s])) {
        world.arsenal.choose(slot);
    }
}

#[cfg(test)]
#[path = "arms_tests.rs"]
mod tests;
