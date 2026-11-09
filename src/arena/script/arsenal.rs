//! What the player carries and fires, read from the weapon definitions. Ammunition comes in named
//! pools shared between weapons, and each weapon keeps a clip.
use super::lang::Value;
use super::vm::{float, text, Reply};
use super::world::{Binding, Ent, Event, World};
use crate::arena::actors::rig::sections;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub struct Mode {
    pub projectile_path: String,
    pub bullet: bool,
    pub ammo: String,
    pub required: i32,
    pub clip: i32,
    pub start: i32,
    pub range: f32,
    pub spread: f32,
    pub damage: f32,
    pub regen: f32,
    pub means: String,
    pub melee: bool,
}

#[derive(Debug, Default)]
pub struct PlayerWeapon {
    pub name: String,
    pub path: String,
    pub view: String,
    pub modes: [Mode; 2],
    /// Fires nothing: a tool such as the tricorder, or a weapon with no firing mode.
    pub tool: bool,
}

/// Parse a weapon's `modeset` lines. Numbers not given are zero, as the game's data gives what it
/// needs; a mode with no fire type does not fire.
pub fn read_weapon(assets: &mut Assets, path: &str) -> Option<PlayerWeapon> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let mut weapon = PlayerWeapon { path: path.to_owned(), ..PlayerWeapon::default() };
    for (command, args) in &found.server {
        match (command.as_str(), args.as_slice()) {
            ("name", [name, ..]) => weapon.name = name.to_ascii_lowercase(),
            ("weaponviewmodel", [view, ..]) => weapon.view = view.replace('\\', "/").to_ascii_lowercase(),
            ("modeset", [mode, key, rest @ ..]) => {
                let slot = match mode.to_ascii_lowercase().as_str() {
                    "mode1" => 0,
                    "mode2" => 1,
                    _ => continue,
                };
                let m = &mut weapon.modes[slot];
                let value = rest.first().map(String::as_str).unwrap_or("");
                let number = value.parse::<f32>().unwrap_or(0.);
                match key.to_ascii_lowercase().as_str() {
                    "firetype" => {
                        let kind = value.to_ascii_lowercase();
                        m.bullet = kind == "bullet";
                        m.melee = kind == "melee";
                    }
                    "projectile" => m.projectile_path = value.replace('\\', "/").to_ascii_lowercase(),
                    "ammotype" => m.ammo = value.to_ascii_lowercase(),
                    "ammorequired" => m.required = number as i32,
                    "clipsize" => m.clip = number as i32,
                    "startammo" => m.start = number as i32,
                    "bulletrange" => m.range = number,
                    "bulletspread" => m.spread = number,
                    "bulletdamage" | "meleedamage" => m.damage = number,
                    "regenamount" => m.regen = number,
                    "meansofdeath" => m.means = value.to_ascii_lowercase(),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let [first, second] = &weapon.modes;
    weapon.tool = !first.bullet && !first.melee && first.projectile_path.is_empty() && !second.bullet && second.projectile_path.is_empty();
    (!weapon.name.is_empty()).then_some(weapon)
}

/// A projectile's flight and blast, from its definition and the explosion it names.
#[derive(Clone, Debug, Default)]
pub struct Round {
    pub speed: f32,
    pub direct: f32,
    pub splash: f32,
    pub radius: f32,
    pub gravity: f32,
    pub means: String,
}

pub fn read_round(assets: &mut Assets, path: &str) -> Option<Round> {
    let path = if path.starts_with("models/") { path.to_owned() } else { format!("models/{path}") };
    let text = crate::arena::models::expand(assets, &path).ok()?;
    let found = sections(&text);
    let mut round = Round { speed: 1000., ..Round::default() };
    let mut explosion = None;
    for (command, args) in &found.server {
        let number = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
        match command.as_str() {
            "speed" => round.speed = number,
            "hitdamage" => round.direct = number,
            "gravity" => round.gravity = number,
            "meansofdeath" => round.means = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "explosionmodel" => explosion = args.first().cloned(),
            _ => {}
        }
    }
    if let Some(file) = explosion {
        let file = file.replace('\\', "/").to_ascii_lowercase();
        let file = if file.starts_with("models/") { file } else { format!("models/{file}") };
        if let Some(text) = crate::arena::models::expand(assets, &file).ok() {
            for (command, args) in &sections(&text).server {
                let number = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
                match command.as_str() {
                    "explosiondamage" | "radiusdamage" | "damage" => round.splash = number,
                    "radius" => round.radius = number,
                    _ => {}
                }
            }
        }
    }
    Some(round)
}

/// A projectile in the air.
pub struct Flying {
    pub at: Vec3,
    pub velocity: Vec3,
    pub round: Round,
    pub owner: usize,
    pub damage: f32,
    pub dies: f32,
}

#[derive(Default)]
pub struct Arsenal {
    pub weapons: Vec<Rc<PlayerWeapon>>,
    pub current: Option<usize>,
    pub ammo: BTreeMap<String, i32>,
    pub clips: BTreeMap<String, i32>,
    pub armor: f32,
    pub no_damage: bool,
    pub immobile: bool,
    /// The hands on screen.
    pub view_ent: Option<usize>,
    view_name: String,
    pub ready_at: f32,
    pub mode: usize,
    pub eye: Vec3,
    pub forward: Vec3,
    pub rotation: Quat,
    pub shots: u32,
    pub hits: u32,
    regen: f32,
    pub flash: f32,
}

/// Pool sizes. Weapons state what they use, not how much a pool holds; these are provisional.
pub const MAX_AMMO: i32 = 400;

impl Arsenal {
    pub fn weapon(&self) -> Option<&Rc<PlayerWeapon>> {
        self.weapons.get(self.current?)
    }
    /// Take a weapon, with its starting ammunition. Having it already only adds the ammunition.
    pub fn give(&mut self, weapon: Rc<PlayerWeapon>) -> bool {
        for mode in &weapon.modes {
            if !mode.ammo.is_empty() && mode.start > 0 {
                let pool = self.ammo.entry(mode.ammo.clone()).or_default();
                *pool = (*pool + mode.start).min(MAX_AMMO);
            }
        }
        if self.weapons.iter().any(|w| w.name == weapon.name) {
            return false;
        }
        let clip = weapon.modes[0].clip;
        if clip > 0 {
            let pool = self.ammo.entry(weapon.modes[0].ammo.clone()).or_default();
            let fill = clip.min(*pool);
            *pool -= fill;
            self.clips.insert(weapon.name.clone(), fill);
        }
        self.weapons.push(weapon);
        true
    }
    pub fn select(&mut self, name: &str) -> bool {
        let wanted = name.to_ascii_lowercase();
        match self.weapons.iter().position(|w| w.name == wanted) {
            Some(at) => {
                self.current = Some(at);
                true
            }
            None => false,
        }
    }
    pub fn cycle(&mut self, by: i32) {
        let count = self.weapons.len() as i32;
        if count > 0 {
            let from = self.current.map_or(0, |c| c as i32);
            self.current = Some((from + by).rem_euclid(count) as usize);
        }
    }
    /// Shots left in the clip, or in the pool when the weapon has no clip.
    pub fn loaded(&self) -> i32 {
        let Some(weapon) = self.weapon() else { return 0 };
        if weapon.modes[0].clip > 0 {
            self.clips.get(&weapon.name).copied().unwrap_or(0)
        } else {
            self.ammo.get(&weapon.modes[self.mode].ammo).copied().unwrap_or(0)
        }
    }
    fn can_pay(&self, mode: &Mode) -> bool {
        mode.required <= 0 || mode.ammo.is_empty() || self.loaded() >= mode.required
    }
    fn pay(&mut self, mode: &Mode) {
        if mode.required <= 0 || mode.ammo.is_empty() {
            return;
        }
        let Some(weapon) = self.weapon().cloned() else { return };
        if weapon.modes[0].clip > 0 {
            if let Some(clip) = self.clips.get_mut(&weapon.name) {
                *clip -= mode.required;
            }
        } else if let Some(pool) = self.ammo.get_mut(&mode.ammo) {
            *pool -= mode.required;
        }
    }
    /// Refill the clip from the pool. False if it's full or there's nothing to fill it with.
    pub fn reload(&mut self) -> bool {
        let Some(weapon) = self.weapon().cloned() else { return false };
        let size = weapon.modes[0].clip;
        if size <= 0 {
            return false;
        }
        let have = self.clips.get(&weapon.name).copied().unwrap_or(0);
        let pool = self.ammo.entry(weapon.modes[0].ammo.clone()).or_default();
        let fill = (size - have).min(*pool);
        if fill <= 0 {
            return false;
        }
        *pool -= fill;
        self.clips.insert(weapon.name.clone(), have + fill);
        true
    }
    /// Harm that reaches the player: armor takes it first.
    pub fn absorb(&mut self, amount: f32) -> f32 {
        let taken = amount.min(self.armor);
        self.armor -= taken;
        amount - taken
    }
}

fn weapon_path(name: &str) -> String {
    let path = name.replace('\\', "/").to_ascii_lowercase();
    if path.starts_with("models/") {
        path
    } else {
        format!("models/{path}")
    }
}

pub fn give_weapon(world: &mut World, assets: &mut Assets, name: &str) {
    let Some(weapon) = read_weapon(assets, &weapon_path(name)) else {
        *world.unknown.entry(format!("no weapon {name}")).or_default() += 1;
        return;
    };
    let first = world.arsenal.weapons.is_empty();
    let weapon = Rc::new(weapon);
    let label = weapon.name.clone();
    world.arsenal.give(weapon);
    if first {
        world.arsenal.select(&label);
    }
}

/// Commands to `$player`. `None` means it's nothing special, and the general handling applies.
pub fn player_command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let world = &mut *binding.world;
    if id != world.player {
        return None;
    }
    let done = Some(Reply::Value(Value::Float(0.)));
    let a = args.first();
    match name {
        "give" => {
            give_weapon(world, binding.assets, &text(a));
            done
        }
        "use" => {
            let wanted = text(a);
            world.arsenal.select(&wanted);
            done
        }
        "take" => {
            let wanted = text(a).to_ascii_lowercase();
            let current = world.arsenal.weapon().map(|w| w.name.clone());
            world.arsenal.weapons.retain(|w| w.name != wanted);
            let at = current.and_then(|c| world.arsenal.weapons.iter().position(|w| w.name == c));
            world.arsenal.current = at.or((!world.arsenal.weapons.is_empty()).then_some(0));
            done
        }
        "freeinventory" => {
            world.arsenal.weapons.clear();
            world.arsenal.current = None;
            done
        }
        "ammo" => {
            let pool = world.arsenal.ammo.entry(text(a).to_ascii_lowercase()).or_default();
            *pool = (*pool + float(args.get(1)) as i32).clamp(0, MAX_AMMO);
            done
        }
        "health" => {
            world.player_health = float(a).clamp(0., 100.);
            done
        }
        "armor" => {
            world.arsenal.armor = float(a).clamp(0., 100.);
            done
        }
        "immobilize" => {
            world.arsenal.immobile = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "nodamage" => {
            world.arsenal.no_damage = true;
            done
        }
        "takedamage" => {
            world.arsenal.no_damage = false;
            done
        }
        "gethealth" => Some(Reply::Value(Value::Float(world.player_health))),
        "loadobjectives" => {
            world.objectives.load(binding.assets, &text(a));
            done
        }
        "setobjectiveshow" => {
            world.objectives.show(&text(a), float(args.get(1)) != 0.);
            done
        }
        "setobjectivecomplete" => {
            world.objectives.complete(&text(a), float(args.get(1)) != 0.);
            done
        }
        "setobjectivefailed" => {
            world.objectives.fail(&text(a), float(args.get(1)) != 0.);
            done
        }
        "missionfailed" => {
            world.mission_failed = true;
            done
        }
        "playerdeaththread" => {
            world.death_thread = text(a);
            done
        }
        _ => None,
    }
}

/// Keep the hands on screen in step with the weapon in use and the view.
pub fn tick_view(world: &mut World, assets: &mut Assets, dt: f32, show: bool) {
    let wanted = world.arsenal.weapon().map(|w| w.view.clone()).unwrap_or_default();
    let wanted = if show { wanted } else { String::new() };
    if wanted != world.arsenal.view_name {
        if let Some(old) = world.arsenal.view_ent.take() {
            world.ents[old].removed = true;
        }
        world.arsenal.view_name = wanted.clone();
        if !wanted.is_empty() {
            if let Some(rig) = super::acting::rig_for(world, assets, &wanted) {
                let id = world.add_named(Ent { class: "viewmodel".into(), solid: false, ..Default::default() });
                super::acting::give_body(world, assets, id, rig, 1., Some("raise"));
                if let Some(actor) = &mut world.ents[id].actor {
                    actor.play(assets, "raise", false);
                }
                world.arsenal.view_ent = Some(id);
                world.arsenal.ready_at = world.time + 0.5;
            }
        }
    }
    let regen_per_second = world.arsenal.weapon().map_or(0., |w| w.modes[0].regen);
    if regen_per_second > 0. {
        world.arsenal.regen += regen_per_second * dt;
        if world.arsenal.regen >= 1. {
            let whole = world.arsenal.regen.floor();
            world.arsenal.regen -= whole;
            if let Some(ammo) = world.arsenal.weapon().map(|w| w.modes[0].ammo.clone()) {
                let pool = world.arsenal.ammo.entry(ammo).or_default();
                *pool = (*pool + whole as i32).min(MAX_AMMO);
            }
        }
    }
    let Some(id) = world.arsenal.view_ent else { return };
    let (eye, rotation) = (world.arsenal.eye, world.arsenal.rotation);
    let e = &mut world.ents[id];
    e.origin = eye;
    e.rotation = rotation;
    if let Some(actor) = &mut e.actor {
        if actor.body.as_ref().is_none_or(|t| t.done() && !t.looping) {
            actor.play(assets, "idle", true);
        }
    }
}

/// The trigger is held on one mode. Plays the firing clip; the clip's `shoot` event, or this if it
/// has none, lets the shot go.
pub fn pull_trigger(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize) {
    if world.time < world.arsenal.ready_at || world.cinematic || world.cin_run.is_some() {
        return;
    }
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let spec = &weapon.modes[mode];
    let fires = spec.bullet || spec.melee || !spec.projectile_path.is_empty();
    if !fires {
        return;
    }
    world.arsenal.mode = mode;
    let view = world.arsenal.view_ent;
    if !world.arsenal.can_pay(spec) {
        if world.arsenal.reload() {
            let length = play_view(world, assets, view, &["reload_normal"]);
            world.arsenal.ready_at = world.time + length.max(0.5);
        } else {
            play_view(world, assets, view, &[if mode == 0 { "fire_noammo" } else { "alternatefire_noammo" }]);
            world.arsenal.ready_at = world.time + 0.4;
        }
        return;
    }
    let names: &[&str] = if mode == 0 { &["fire1", "fire"] } else { &["alternatefire", "fire2"] };
    let length = play_view(world, assets, view, names);
    world.arsenal.ready_at = world.time + if length > 0. { length } else { 0.3 };
    world.arsenal.pay(spec);
    world.arsenal.shots += 1;
    let has_shoot = view.and_then(|v| world.ents[v].actor.as_ref()).and_then(|a| a.body.as_ref()).is_some_and(|t| t.events.iter().any(|e| e.command == "shoot"));
    if !has_shoot {
        shoot(world, assets, solid);
    }
}

fn play_view(world: &mut World, assets: &mut Assets, view: Option<usize>, names: &[&str]) -> f32 {
    let Some(actor) = view.and_then(|v| world.ents[v].actor.as_mut()) else { return 0. };
    for name in names {
        if actor.play(assets, name, false) {
            return actor.clip_length(assets, name).unwrap_or(0.);
        }
    }
    0.
}

/// What a ray from the eye meets first: how far along, and which entity if it can be hurt.
pub fn trace(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, skip: usize) -> (f32, Option<usize>) {
    let mut best = range;
    if let Some(solid) = solid {
        let hit = solid.sweep(from, from + direction * range, Vec3::splat(0.5));
        if hit.fraction < 1. {
            best = range * hit.fraction;
        }
    }
    let mut who = None;
    for (id, e) in world.ents.iter().enumerate() {
        if id == skip || e.removed || e.hidden {
            continue;
        }
        let bounds = match &e.actor {
            Some(actor) if actor.rig.is_actor() && actor.health > 0. => (e.origin + vec3(-16., -16., 0.), e.origin + vec3(16., 16., 80.)),
            _ => {
                let Some(hull) = e.damage_bounds(world) else { continue };
                hull
            }
        };
        if let Some(t) = ray_box(from, direction, bounds.0, bounds.1) {
            if t < best {
                best = t;
                who = Some(id);
            }
        }
    }
    (best, who)
}

/// Distance along a ray to where it enters a box, if it does.
pub fn ray_box(from: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let (mut near, mut far) = (0f32, f32::INFINITY);
    for axis in 0..3 {
        if direction[axis].abs() < 1e-6 {
            if from[axis] < min[axis] || from[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - from[axis]) / direction[axis];
        let b = (max[axis] - from[axis]) / direction[axis];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

/// Let the player's shot go, in the mode last pulled.
pub fn shoot(world: &mut World, assets: &mut Assets, solid: Option<&Solid>) {
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let mode = weapon.modes[world.arsenal.mode].clone();
    let (eye, forward) = (world.arsenal.eye, world.arsenal.forward);
    let player = world.player;
    if !mode.projectile_path.is_empty() {
        launch(world, assets, &mode.projectile_path, eye + forward * 24., forward, player);
        return;
    }
    let spread = (mode.spread * 0.0002).min(0.2);
    let aim = (forward + vec3(jitter(spread), jitter(spread), jitter(spread))).normalize_or_zero();
    let range = if mode.melee { mode.range.max(96.) } else if mode.range > 0. { mode.range } else { 4096. };
    let (reach, who) = trace(world, solid, eye, aim, range, player);
    if !mode.melee {
        let muzzle = eye + forward * 24. + world.arsenal.rotation * vec3(0., -6., -8.);
        world.tracers.push((muzzle, eye + aim * reach, world.time + 0.06));
    }
    if let Some(target) = who {
        world.arsenal.hits += 1;
        world.hurt_at(target, mode.damage, Some(player), &mode.means, Some(eye + aim * reach));
    }
}

fn jitter(amount: f32) -> f32 {
    if amount <= 0. {
        0.
    } else {
        macroquad::rand::gen_range(-amount, amount)
    }
}

/// Send a projectile on its way.
pub fn launch(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, direction: Vec3, owner: usize) {
    let key = path.to_ascii_lowercase();
    let round = match world.rounds.get(&key) {
        Some(round) => round.clone(),
        None => {
            let round = read_round(assets, &key);
            world.rounds.insert(key, round.clone());
            round
        }
    };
    let Some(round) = round else { return };
    let time = world.time;
    world.flying.push(Flying {
        at: from,
        velocity: direction * round.speed.max(1.),
        damage: round.direct,
        round,
        owner,
        dies: time + 10.,
    });
}

/// Move what's in the air, and let it go off when it hits something.
pub fn tick_flying(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let now = world.time;
    let mut flying = std::mem::take(&mut world.flying);
    let mut blasts = Vec::new();
    flying.retain_mut(|shot| {
        shot.velocity.z -= shot.round.gravity * 800. * dt;
        let step = shot.velocity * dt;
        let length = step.length();
        let direction = step.normalize_or_zero();
        let (reach, who) = trace(world, solid, shot.at, direction, length.max(1.), shot.owner);
        if reach < length || who.is_some() {
            blasts.push((shot.at + direction * reach, who, shot.damage, shot.round.clone(), shot.owner));
            return false;
        }
        shot.at += step;
        now < shot.dies
    });
    world.flying = flying;
    for (at, who, damage, round, owner) in blasts {
        if let Some(target) = who {
            world.hurt_at(target, damage, Some(owner), &round.means, Some(at));
        }
        world.events.push(Event::Sound("sound/weapons/explode/explode_small.wav".into(), at));
        if round.splash > 0. && round.radius > 0. {
            let near = world
                .ents
                .iter()
                .enumerate()
                .filter(|(id, e)| Some(*id) != who && !e.removed && !e.hidden && (e.class == "player" || e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.)))
                .filter(|(_, e)| e.origin.distance(at) < round.radius)
                .map(|(id, e)| (id, e.origin.distance(at)))
                .collect::<Vec<_>>();
            for (id, distance) in near {
                let share = 1. - distance / round.radius;
                world.hurt_at(id, round.splash * share, Some(owner), &round.means, None);
            }
        }
    }
}

/// An item on the map.
#[derive(Clone, Debug)]
pub enum Pickup {
    Ammo(String, i32),
    Health(f32),
    Armor(f32),
    Weapon(String),
}

/// What an item's definition says it gives.
pub fn pickup_of(assets: &mut Assets, path: &str) -> Option<(Pickup, String)> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c == key).and_then(|(_, a)| a.first().cloned());
    let class = server("classname")?.to_ascii_lowercase();
    let amount = server("amount").and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
    let name = server("name").unwrap_or_default();
    let pickup = match class.as_str() {
        "ammoentity" | "ammo" => Pickup::Ammo(name.to_ascii_lowercase(), amount as i32),
        "health" | "healthitem" => Pickup::Health(amount),
        "armor" | "armorentity" | "shieldarmor" => Pickup::Armor(amount),
        "weapon" => Pickup::Weapon(path.to_owned()),
        _ => return None,
    };
    let sound = found
        .aliases
        .get("snd_pickup")
        .and_then(|l| l.first().cloned())
        .or_else(|| found.server.iter().find(|(c, a)| c == "aliascache" && a.first().is_some_and(|n| n.eq_ignore_ascii_case("snd_pickup"))).and_then(|(_, a)| a.get(1).cloned()))
        .unwrap_or_default();
    Some((pickup, sound.trim_matches('"').to_owned()))
}

/// A wall terminal, `classname Dispenser` in its definition: so much health or armour, given at
/// a rate while the player uses it. With `dispenser_instant` one press runs it until the player is
/// full or it's empty (inferred from the training's "until your life signs are normal or the
/// energy in the terminal is exhausted").
#[derive(Clone, Debug, PartialEq)]
pub struct Dispenser {
    pub kind: String,
    pub left: f32,
    pub rate: f32,
    pub instant: bool,
    pub sound: String,
    pub running: bool,
}

pub fn dispenser_of(assets: &mut Assets, path: &str) -> Option<Dispenser> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(key)).map(|(_, a)| a.first().cloned().unwrap_or_default());
    if !server("classname")?.eq_ignore_ascii_case("dispenser") {
        return None;
    }
    let number = |key: &str, or: f32| server(key).and_then(|v| v.parse::<f32>().ok()).unwrap_or(or);
    Some(Dispenser {
        kind: server("dispenser_type").unwrap_or_else(|| "health".into()).to_ascii_lowercase(),
        left: number("dispenser_maxamount", 100.),
        rate: number("dispenser_rate", 20.).max(1.),
        instant: server("dispenser_instant").is_some(),
        sound: server("dispenser_soundname").unwrap_or_default().trim_matches('"').to_owned(),
        running: false,
    })
}

/// The use key on a terminal within reach starts it; it gives while running.
pub fn tick_dispensers(world: &mut World, using: bool, held: bool, dt: f32) {
    let body = world.ents[world.player].origin + Vec3::Z * 40.;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(mut d) = e.dispenser.clone() else { continue };
        if e.removed || e.hidden {
            continue;
        }
        let near = e.origin.distance(body) < 96.;
        let (have, full) = match d.kind.as_str() {
            "armor" => (world.arsenal.armor, 100.),
            _ => (world.player_health, 100.),
        };
        if using && near && !d.running && d.left > 0. && have < full {
            d.running = true;
            if !d.sound.is_empty() {
                world.events.push(Event::Sound(super::world::sound_path(&d.sound), e.origin));
            }
        }
        if d.running {
            let give = (d.rate * dt).min(d.left).min(full - have);
            d.left -= give;
            match d.kind.as_str() {
                "armor" => world.arsenal.armor += give,
                _ => world.player_health += give,
            }
            if d.left <= 0. || have + give >= full || !near || (!d.instant && !held) {
                d.running = false;
            }
        }
        world.ents[id].dispenser = Some(d);
    }
}

/// Walking over something useful picks it up, unless there's no room for it.
pub fn tick_pickups(world: &mut World, assets: &mut Assets) {
    let feet = world.ents[world.player].origin;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some((pickup, sound)) = e.pickup.clone() else { continue };
        if e.removed || e.hidden || e.origin.distance(feet) > 52. {
            continue;
        }
        let taken = match pickup {
            Pickup::Ammo(name, amount) => {
                let pool = world.arsenal.ammo.entry(name).or_default();
                let room = *pool < MAX_AMMO;
                *pool = (*pool + amount).min(MAX_AMMO);
                room
            }
            Pickup::Health(amount) => {
                let room = world.player_health < 100.;
                if room {
                    world.player_health = (world.player_health + amount).min(100.);
                }
                room
            }
            Pickup::Armor(amount) => {
                let room = world.arsenal.armor < 100.;
                if room {
                    world.arsenal.armor = (world.arsenal.armor + amount).min(100.);
                }
                room
            }
            Pickup::Weapon(path) => {
                give_weapon(world, assets, &path);
                true
            }
        };
        if taken {
            world.ents[id].removed = true;
            if !sound.is_empty() {
                world.events.push(Event::Sound(super::world::sound_path(&sound), feet));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_heals_until_full() {
        let mut w = World::default();
        w.player = w.ents.len();
        w.ents.push(Ent::default());
        w.player_health = 90.;
        w.ents.push(Ent { origin: vec3(40., 0., 40.), dispenser: Some(Dispenser { kind: "health".into(), left: 200., rate: 40., instant: true, sound: String::new(), running: false }), ..Default::default() });
        tick_dispensers(&mut w, true, false, 0.1);
        for _ in 0..10 {
            tick_dispensers(&mut w, false, false, 0.1);
        }
        assert_eq!(w.player_health, 100.);
        let d = w.ents[1].dispenser.as_ref().unwrap();
        assert!(!d.running && (d.left - 190.).abs() < 1e-3);
    }

    fn rifle() -> Rc<PlayerWeapon> {
        Rc::new(PlayerWeapon {
            name: "rifle".into(),
            modes: [
                Mode { bullet: true, ammo: "fed".into(), required: 5, clip: 20, start: 50, damage: 10., range: 1000., ..Mode::default() },
                Mode::default(),
            ],
            ..PlayerWeapon::default()
        })
    }

    #[test]
    fn a_new_weapon_loads_its_clip_from_its_starting_ammo() {
        let mut a = Arsenal::default();
        assert!(a.give(rifle()));
        a.select("Rifle");
        assert_eq!(a.loaded(), 20);
        assert_eq!(a.ammo["fed"], 30);
        assert!(!a.give(rifle()), "a second one only adds ammunition");
        assert_eq!(a.ammo["fed"], 80);
    }

    #[test]
    fn firing_empties_the_clip_and_reloading_draws_on_the_pool() {
        let mut a = Arsenal::default();
        a.give(rifle());
        a.select("rifle");
        let mode = a.weapon().unwrap().modes[0].clone();
        for _ in 0..4 {
            assert!(a.can_pay(&mode));
            a.pay(&mode);
        }
        assert_eq!(a.loaded(), 0);
        assert!(!a.can_pay(&mode));
        assert!(a.reload());
        assert_eq!(a.loaded(), 20);
        assert_eq!(a.ammo["fed"], 10);
        assert!(!a.reload(), "already full");
    }

    #[test]
    fn armor_takes_harm_first() {
        let mut a = Arsenal { armor: 30., ..Arsenal::default() };
        assert_eq!(a.absorb(20.), 0.);
        assert_eq!(a.armor, 10.);
        assert_eq!(a.absorb(20.), 10.);
        assert_eq!(a.armor, 0.);
    }

    #[test]
    fn a_ray_finds_a_box_only_if_it_goes_through() {
        let (lo, hi) = (vec3(10., -1., -1.), vec3(12., 1., 1.));
        assert_eq!(ray_box(Vec3::ZERO, Vec3::X, lo, hi), Some(10.));
        assert_eq!(ray_box(Vec3::ZERO, Vec3::Y, lo, hi), None);
        assert_eq!(ray_box(Vec3::X * 20., Vec3::X, lo, hi), None, "behind it");
    }

    #[test]
    fn a_shot_hits_who_it_points_at_and_stops_at_walls() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let rig = Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
        let mut assets = Assets::fixture();
        let who = world.add_named(Ent { origin: vec3(200., 0., 0.), solid: true, ..Default::default() });
        super::super::acting::give_body(&mut world, &mut assets, who, rig, 1., None);
        let eye = vec3(0., 0., 40.);
        assert_eq!(trace(&world, None, eye, Vec3::X, 1000., 0).1, Some(who));
        assert_eq!(trace(&world, None, eye, Vec3::Y, 1000., 0).1, None);
        let wall = Solid::fixture(&[(vec3(100., -500., -500.), vec3(110., 500., 500.))]);
        let (reach, hit) = trace(&world, Some(&wall), eye, Vec3::X, 1000., 0);
        assert_eq!(hit, None);
        assert!(reach < 101., "{reach}");
    }
}
