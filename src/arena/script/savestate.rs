//! Saved games: the whole state of play, as data. A level's own data rebuilds the rest, so a save
//! holds no game content beyond names, and a save is only as good as the player's own discs.
use super::acting;
use super::lang::Value;
use super::vm::{Vm, VmState};
use super::world::{Ent, World};
use crate::assets::Assets;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

fn pushable() -> bool {
    true
}

fn cone_distance() -> f32 {
    crate::arena::actors::CONE_DISTANCE
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct ActorState {
    pub rig: String,
    pub scale: f32,
    pub clip: String,
    pub clip_time: f32,
    #[serde(default)]
    pub clip_held: bool,
    pub looping: bool,
    pub facing: f32,
    pub ai: bool,
    pub health: f32,
    pub max_health: f32,
    #[serde(default)]
    pub boss_health: Option<f32>,
    pub immortal: bool,
    #[serde(default)]
    pub invulnerable: bool,
    #[serde(default)]
    pub things: std::collections::BTreeSet<i32>,
    /// None in saves from before these were read: the definition's own stay.
    #[serde(default)]
    pub modifiers: Option<Vec<crate::arena::actors::DamageModifier>>,
    #[serde(default)]
    pub guard: Option<crate::arena::actors::Guard>,
    #[serde(default = "pushable")]
    pub pushable: bool,
    pub actor_type: String,
    /// Named flags (`setactorflag` and the like); saves before them have none.
    #[serde(default)]
    pub flags: std::collections::BTreeSet<String>,
    #[serde(default = "cone_distance")]
    pub cone_distance: f32,
    pub statemap: String,
    pub tendencies: BTreeMap<String, f32>,
    pub weapons: Vec<String>,
    pub weapon: String,
    /// Saves before it have what the model gives.
    #[serde(default)]
    pub attached: Option<Vec<crate::arena::actors::Attached>>,
    pub head_target: Option<usize>,
    pub walk: Option<(Vec<Vec3>, String, bool)>,
    /// That walk is turned to its enemy.
    #[serde(default)]
    pub walk_faces_enemy: bool,
    pub enemy: Option<usize>,
    pub stage: i32,
    pub vars: BTreeMap<String, f32>,
    /// What `setvar` set in words, and the noise it hasn't looked into; saves before them have none.
    #[serde(default)]
    pub words: BTreeMap<String, String>,
    #[serde(default)]
    pub noise_at: Option<Vec3>,
    /// Its enemy is one it was told of, kept even unseen.
    #[serde(default)]
    pub told_enemy: bool,
    pub thinks: bool,
    /// Its machine has run, so it doesn't begin again after a load.
    #[serde(default)]
    pub begun: bool,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct EntState {
    pub name: String,
    pub class: String,
    pub origin: Vec3,
    pub rotation: Quat,
    pub start_origin: Vec3,
    pub hidden: bool,
    pub solid: bool,
    pub removed: bool,
    pub triggerable: bool,
    #[serde(default)]
    pub touches_triggers: bool,
    #[serde(default)]
    pub light: super::world::Lamp,
    pub thread: String,
    pub on_use: String,
    pub on_touch: String,
    pub on_damage: String,
    #[serde(default)]
    pub required_means: Vec<String>,
    #[serde(default)]
    pub no_damage: bool,
    #[serde(default)]
    pub handles_damage: bool,
    pub on_end: String,
    pub target: String,
    pub once: bool,
    pub delay: f32,
    pub vars: BTreeMap<String, Value>,
    pub keys: BTreeMap<String, String>,
    pub move_time: f32,
    /// A scripted move under way or asked for, and a path being followed. Saves from before
    /// these hold what was moving at the end of its move, and what followed a path stopped.
    #[serde(default)]
    pub motion: Option<super::world::Motion>,
    #[serde(default)]
    pub pending: Option<(Vec3, Vec3)>,
    #[serde(default)]
    pub pending_speed: Option<f32>,
    #[serde(default)]
    pub follow: Option<super::world::Following>,
    pub spin: Vec3,
    #[serde(default)]
    pub platform: Option<super::platforms::Platform>,
    pub bound: Option<(usize, Vec3)>,
    #[serde(default)]
    pub bound_turn: Option<Quat>,
    #[serde(default)]
    pub bound_bone: Option<String>,
    pub durability: Option<f32>,
    pub actor: Option<ActorState>,
    pub picked: bool,
    pub carried: bool,
    #[serde(default)]
    pub alpha: Option<f32>,
    /// What it has to say and what it has said; saves before it have what the model gives.
    #[serde(default)]
    pub lines: Option<super::talk::Lines>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Save {
    pub version: u32,
    pub map: String,
    pub label: String,
    pub time: f32,
    pub feet: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub health: f32,
    pub armor: f32,
    pub weapons: Vec<String>,
    pub current: Option<usize>,
    #[serde(default)]
    pub holstered: bool,
    #[serde(default)]
    pub weapons_locked: bool,
    /// The model a script gave the player.
    #[serde(default)]
    pub player_model: String,
    /// Path nodes a script has parted.
    #[serde(default)]
    pub parted_nodes: std::collections::BTreeSet<(usize, usize)>,
    pub ammo: BTreeMap<String, i32>,
    pub clips: BTreeMap<String, i32>,
    pub objectives: super::objectives::Objectives,
    pub level_vars: BTreeMap<String, Value>,
    /// `game.` variables, which outlive the level.
    #[serde(default)]
    pub game_vars: BTreeMap<String, Value>,
    /// Collectibles taken this game, and secret areas found on this level.
    #[serde(default)]
    pub secrets: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub secret_areas: u32,
    /// Screens and stats the scripts put up.
    #[serde(default)]
    pub time_scale: Option<f32>,
    #[serde(default)]
    pub huds: Vec<String>,
    #[serde(default)]
    pub stats: BTreeMap<String, f32>,
    /// Sounds entities loop, by entity.
    #[serde(default)]
    pub loops: BTreeMap<usize, String>,
    pub cinematic: bool,
    pub frozen: bool,
    /// The sky camera entity, by its place in the entity list.
    #[serde(default)]
    pub sky_origin: Option<usize>,
    /// Distance fog and its colour.
    #[serde(default)]
    pub farplane: (f32, Vec3),
    #[serde(default)]
    pub lights: super::lights::Lights,
    /// Whether scene cameras shake; saves before it have it off.
    #[serde(default)]
    pub camera_shakes: bool,
    #[serde(default)]
    pub weather: super::weather::Weather,
    /// The gravity a script set, if any.
    #[serde(default)]
    pub gravity: Option<f32>,
    /// What the player is in (`useentity`), if anything.
    #[serde(default)]
    pub vehicle: Option<super::vehicle::Vehicle>,
    /// A conversation choice waiting for an answer, asked again on load.
    #[serde(default)]
    pub branch: Option<super::world::Branch>,
    /// The tricorder view modes the scripts made available, and the one showing.
    #[serde(default)]
    pub view_modes: Vec<String>,
    #[serde(default)]
    pub view_mode: String,
    #[serde(default)]
    pub night_vision: bool,
    /// The scripts have called `noIntermission` (see `World::no_intermission`).
    #[serde(default)]
    pub no_intermission: bool,
    /// Levels left earlier and kept to come back to, by map (see the viewer's level changes).
    /// Saves from before kept levels were dropped between visits call these `kept`, and lose them:
    /// theirs may be of a visit long over.
    #[serde(default, rename = "joined")]
    pub kept: BTreeMap<String, Save>,
    /// Threads asked for but not yet started, as a player start's arrival thread is when a
    /// game is saved on arriving.
    #[serde(default)]
    pub start_threads: Vec<(String, Option<usize>)>,
    /// Saves before it have these among the characters' keys.
    #[serde(default)]
    pub group_threads: BTreeMap<String, String>,
    /// What the Borg have learnt of the player's weapons on this level.
    #[serde(default)]
    pub adaption: crate::games::ef2::adapt::Adaption,
    /// Weapons that don't work on this level.
    #[serde(default)]
    pub broken: std::collections::BTreeSet<String>,
    /// When a character's `failmission` is due.
    #[serde(default)]
    pub fails_at: Option<f32>,
    pub vm: Option<VmState>,
    pub ents: Vec<EntState>,
    pub doors: Vec<(f32, u8, f32, bool, bool)>,
    /// What scripts set on each door: its stay-open time and its use sound.
    #[serde(default)]
    pub door_settings: Vec<(f32, Option<String>)>,
    pub map_ents: usize,
}

const VERSION: u32 = 1;

/// Why a game can't be saved just now: a scene is running a camera whose state isn't saved, or a
/// puzzle is being played on a screen whose state isn't.
pub fn blocked(world: &World) -> bool {
    world.view().is_some() || world.cin_run.is_some() || world.playing_puzzle()
}

pub fn capture(world: &World, vm: Option<&Vm>, map: &str, feet: Vec3, yaw: f32, pitch: f32, doors: Vec<(f32, u8, f32, bool, bool)>) -> Save {
    let held = world.ents.iter().filter_map(|e| e.actor.as_ref()).flat_map(|a| a.carried.into_iter().chain(a.attached.iter().filter_map(|a| a.ent))).collect::<Vec<_>>();
    let ents = world
        .ents
        .iter()
        .enumerate()
        .map(|(id, e)| {
            EntState {
                name: e.name.clone(),
                class: e.class.clone(),
                origin: e.origin,
                rotation: e.rotation,
                start_origin: e.start_origin,
                hidden: e.hidden,
                solid: e.solid,
                removed: e.removed || e.class == "viewmodel" || e.class == "playerbody" || held.contains(&id),
                triggerable: e.triggerable,
                touches_triggers: e.touches_triggers,
                light: e.light,
                thread: e.thread.clone(),
                on_use: e.on_use.clone(),
                on_touch: e.on_touch.clone(),
                on_damage: e.on_damage.clone(),
                required_means: e.required_means.clone(),
                no_damage: e.no_damage,
                handles_damage: e.handles_damage,
                on_end: e.on_end.clone(),
                target: e.target.clone(),
                once: e.once,
                delay: e.delay,
                vars: e.vars.iter().map(|(k, v)| (k.clone(), v.finite())).collect(),
                keys: e.keys.clone(),
                move_time: e.move_time,
                motion: e.motion,
                pending: e.pending,
                pending_speed: e.pending_speed,
                follow: e.follow,
                spin: e.spin,
                platform: e.platform.clone(),
                bound: e.bound,
                bound_turn: Some(e.bound_turn),
                bound_bone: e.bound_bone.clone(),
                durability: e.durability,
                alpha: e.alpha_fade.map_or(e.alpha, |f| Some(f.1)),
                picked: e.pickup.is_some() && e.removed,
                carried: held.contains(&id),
                lines: e.lines.as_deref().cloned(),
                actor: e.actor.as_ref().filter(|_| e.class != "viewmodel" && e.class != "playerbody" && !held.contains(&id)).map(|a| ActorState {
                    rig: a.rig.path.clone(),
                    scale: a.scale / a.rig.scale.max(0.001),
                    clip: a.body.as_ref().map(|t| t.name.clone()).unwrap_or_default(),
                    clip_time: a.body.as_ref().map_or(0., |t| t.time),
                    clip_held: a.held(),
                    looping: a.body.as_ref().is_none_or(|t| t.looping),
                    facing: a.facing,
                    ai: a.ai,
                    health: a.health,
                    max_health: a.max_health,
                    boss_health: Some(a.boss_health),
                    immortal: a.immortal,
                    invulnerable: a.invulnerable,
                    things: a.things.clone(),
                    modifiers: Some(a.modifiers.clone()),
                    guard: a.guard.clone(),
                    pushable: a.pushable,
                    flags: a.flags.clone(),
                    cone_distance: a.cone_distance,
                    actor_type: a.actor_type.clone(),
                    statemap: a.statemap.clone(),
                    tendencies: a.tendencies.clone(),
                    weapons: a.weapons.clone(),
                    weapon: a.weapon.clone(),
                    attached: Some(a.attached.clone()),
                    head_target: a.head_target,
                    walk_faces_enemy: a.walk.as_ref().is_some_and(|w| w.faces_enemy),
                    walk: a.walk.as_ref().map(|w| (w.path.iter().copied().collect(), w.clip.clone(), w.careful)),
                    enemy: a.brain.as_ref().and_then(|b| b.enemy),
                    stage: a.brain.as_ref().map_or(0, |b| b.stage),
                    vars: a.brain.as_ref().map(|b| b.vars.clone()).unwrap_or_default(),
                    words: a.brain.as_ref().map(|b| b.words.clone()).unwrap_or_default(),
                    told_enemy: a.brain.as_ref().is_some_and(|b| b.told_enemy),
                    noise_at: a.brain.as_ref().and_then(|b| b.noise_at),
                    thinks: a.brain.is_some(),
                    begun: a.brain.as_ref().is_some_and(|b| b.begun),
                }),
            }
        })
        .collect();
    Save {
        version: VERSION,
        map: map.to_owned(),
        label: map.to_owned(),
        time: world.time,
        feet,
        yaw,
        pitch,
        health: world.player_health,
        armor: world.arsenal.armor,
        weapons: world.arsenal.weapons.iter().map(|w| w.path.clone()).collect(),
        current: world.arsenal.current,
        holstered: world.arsenal.holstered,
        weapons_locked: world.arsenal.locked,
        player_model: world.player_model.clone(),
        parted_nodes: world.nav.parted.clone(),
        ammo: world.arsenal.ammo.clone(),
        clips: world.arsenal.clips.clone(),
        objectives: world.objectives.clone(),
        level_vars: world.level_vars.iter().map(|(k, v)| (k.clone(), v.finite())).collect(),
        game_vars: world.game_vars.iter().map(|(k, v)| (k.clone(), v.finite())).collect(),
        secrets: world.secrets.clone(),
        secret_areas: world.secret_areas,
        time_scale: world.time_scale,
        huds: world.huds.clone(),
        stats: world.stats.clone(),
        loops: world.loops.clone(),
        cinematic: world.cinematic,
        frozen: world.frozen,
        sky_origin: world.sky_origin,
        farplane: world.farplane,
        lights: world.lights.clone(),
        camera_shakes: world.camera_shakes,
        weather: world.weather,
        gravity: world.gravity,
        fails_at: world.fails_at,
        vehicle: world.vehicle.clone(),
        branch: world.branch.clone(),
        view_modes: world.view_modes.clone(),
        view_mode: world.view_mode.clone(),
        night_vision: world.night_vision,
        no_intermission: world.no_intermission,
        kept: BTreeMap::new(),
        start_threads: world.start_threads.clone(),
        group_threads: world.group_threads.clone(),
        adaption: world.adaption.clone(),
        broken: world.broken.clone(),
        vm: vm.map(Vm::snapshot),
        ents,
        doors,
        door_settings: Vec::new(),
        map_ents: 0,
    }
}

/// Put a freshly loaded level into the saved state.
pub fn apply(save: &Save, world: &mut World, vm: Option<&mut Vm>, assets: &mut Assets) {
    world.time = save.time;
    // Only the saved threads run, and those the save was waiting to start: not the arrival
    // thread of the freshly loaded level.
    world.start_threads.clone_from(&save.start_threads);
    world.player_health = save.health;
    world.cinematic = save.cinematic;
    world.frozen = save.frozen;
    world.vehicle.clone_from(&save.vehicle);
    world.fails_at = save.fails_at;
    if save.gravity.is_some() {
        world.gravity = save.gravity;
    }
    world.weather = save.weather;
    world.camera_shakes = save.camera_shakes;
    if save.lights.groups.len() == world.lights.groups.len() {
        world.lights = save.lights.clone();
    }
    if save.farplane.0 > 0. {
        world.farplane = save.farplane;
    }
    if save.sky_origin.is_some() {
        world.sky_origin = save.sky_origin;
    }
    world.level_vars.clear();
    world.game_vars = save.game_vars.clone();
    world.adaption.clone_from(&save.adaption);
    world.broken.clone_from(&save.broken);
    world.secrets = save.secrets.clone();
    world.secret_areas = save.secret_areas;
    world.time_scale = save.time_scale;
    world.huds.clone_from(&save.huds);
    world.stats.clone_from(&save.stats);
    world.branch.clone_from(&save.branch);
    world.view_modes.clone_from(&save.view_modes);
    world.view_mode.clone_from(&save.view_mode);
    world.night_vision = save.night_vision;
    world.no_intermission = save.no_intermission;
    world.group_threads.clone_from(&save.group_threads);
    world.loops = save.loops.clone();
    // Older saves kept every variable together, under its full name.
    for (name, value) in &save.level_vars {
        let (vars, key) = world.vars(name);
        vars.insert(key, value.clone());
    }
    world.objectives = save.objectives.clone();
    world.arsenal.armor = save.armor;
    world.arsenal.ammo = save.ammo.clone();
    world.arsenal.clips = save.clips.clone();
    world.arsenal.weapons = save.weapons.iter().filter_map(|p| super::arsenal::read_weapon(assets, p).map(std::rc::Rc::new)).collect();
    world.arsenal.current = save.current;
    world.arsenal.holstered = save.holstered;
    world.arsenal.locked = save.weapons_locked;
    world.nav.restore_parted(&save.parted_nodes);
    if !save.player_model.is_empty() {
        world.player_model.clone_from(&save.player_model);
    }
    for (id, state) in save.ents.iter().enumerate() {
        let added = id >= world.ents.len();
        if added {
            world.add_named(Ent { name: state.name.clone(), class: state.class.clone(), ..Default::default() });
        }
        let e = &mut world.ents[id];
        e.class.clone_from(&state.class);
        e.origin = state.origin;
        e.rotation = state.rotation;
        e.start_origin = state.start_origin;
        e.hidden = state.hidden;
        e.solid = state.solid;
        e.removed = state.removed;
        e.triggerable = state.triggerable;
        e.touches_triggers = state.touches_triggers;
        e.light = state.light;
        e.thread.clone_from(&state.thread);
        e.on_use.clone_from(&state.on_use);
        e.on_touch.clone_from(&state.on_touch);
        e.on_damage.clone_from(&state.on_damage);
        e.required_means.clone_from(&state.required_means);
        if let Some(lines) = &state.lines {
            e.lines = Some(Box::new(lines.clone()));
        }
        e.no_damage = state.no_damage;
        e.handles_damage = state.handles_damage;
        e.on_end.clone_from(&state.on_end);
        e.target.clone_from(&state.target);
        e.once = state.once;
        e.delay = state.delay;
        e.vars.clone_from(&state.vars);
        e.keys.clone_from(&state.keys);
        e.view_mode = super::world::view_mode_of(&e.keys);
        e.move_time = state.move_time;
        e.motion = state.motion;
        e.pending = state.pending;
        e.pending_speed = state.pending_speed;
        e.follow = state.follow;
        e.spin = state.spin;
        // A save from before platforms moved has it at rest, as its map gives it.
        if state.platform.is_some() {
            e.platform.clone_from(&state.platform);
        }
        e.bound = state.bound;
        e.bound_turn = state.bound_turn.unwrap_or(Quat::IDENTITY);
        e.bound_bone.clone_from(&state.bound_bone);
        // A save from before a thing could break doesn't say; it has what its map gives it.
        e.durability = state.durability.or(e.durability);
        e.alpha = state.alpha;
        if state.carried {
            e.actor = None;
        }
        // A cinematic object made in play: its file is read again.
        if state.class == "cinematic" && e.cin.is_none() {
            if let Some(key) = state.name.strip_prefix("cinematic:") {
                let parsed = world.read_cinematic(assets, key);
                world.ents[id].cin = Some(std::rc::Rc::new(parsed));
            }
        }
        let e = &mut world.ents[id];
        let Some(saved) = &state.actor else {
            e.actor = None;
            // Something made in play with a model and no skeleton is drawn again.
            if added && state.keys.get("model").is_some_and(|m| m.to_ascii_lowercase().ends_with(".tik")) {
                acting::show_prop(world, id);
            }
            continue;
        };
        let same = e.actor.as_ref().is_some_and(|a| a.rig.path == saved.rig);
        if !same {
            if let Some(rig) = acting::rig_for(world, assets, &saved.rig) {
                world.restoring = true;
                acting::give_body(world, assets, id, rig, saved.scale, None);
                world.restoring = false;
            }
        }
        let Some(actor) = world.ents[id].actor.as_mut() else { continue };
        actor.facing = saved.facing;
        actor.ai = saved.ai;
        actor.health = saved.health;
        actor.max_health = saved.max_health;
        actor.boss_health = saved.boss_health.unwrap_or(actor.boss_health);
        actor.immortal = saved.immortal;
        actor.invulnerable = saved.invulnerable;
        actor.things = saved.things.clone();
        if let Some(modifiers) = &saved.modifiers {
            actor.modifiers.clone_from(modifiers);
        }
        if saved.guard.is_some() {
            actor.guard.clone_from(&saved.guard);
        }
        actor.pushable = saved.pushable;
        actor.flags = saved.flags.clone();
        actor.cone_distance = saved.cone_distance;
        actor.actor_type.clone_from(&saved.actor_type);
        actor.statemap.clone_from(&saved.statemap);
        actor.tendencies.clone_from(&saved.tendencies);
        actor.weapons.clone_from(&saved.weapons);
        actor.weapon.clone_from(&saved.weapon);
        actor.carried = None;
        if let Some(attached) = &saved.attached {
            actor.attached.clone_from(attached);
        }
        actor.carried_name.clear();
        actor.head_target = saved.head_target;
        if !saved.clip.is_empty() {
            actor.play(assets, &saved.clip, saved.looping);
            if let Some(track) = &mut actor.body {
                track.time = saved.clip_time;
            }
            if saved.clip_held {
                actor.hold_still();
            }
        }
        actor.walk = saved.walk.as_ref().map(|(path, clip, careful)| crate::arena::actors::Walk {
            path: VecDeque::from(path.clone()),
            clip: clip.clone(),
            after: None,
            careful: *careful,
            faces_enemy: saved.walk_faces_enemy,
            stalled: 0.,
            failed: false,
        });
        if !saved.thinks {
            actor.brain = None;
        } else if let Some(brain) = &mut actor.brain {
            brain.enemy = saved.enemy;
            // Saves from before stages began at 1 hold 0.
                brain.stage = saved.stage.max(1);
            brain.vars.clone_from(&saved.vars);
            brain.words.clone_from(&saved.words);
            brain.noise_at = saved.noise_at;
            brain.told_enemy = saved.told_enemy;
            brain.begun = saved.begun;
        }
    }
    world.relay_paths();
    world.collision_dirty = true;
    if let (Some(vm), Some(state)) = (vm, &save.vm) {
        vm.restore(state.clone());
    }
}

/// ArenaVM's own folder on this computer: saves and settings.
pub fn home() -> std::path::PathBuf {
    let home = std::env::var_os("ARENAVM_HOME").map(std::path::PathBuf::from).or_else(|| {
        std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Library/Application Support/ArenaVM"))
    });
    home.unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Where saves live for this game, on this computer.
pub fn folder() -> std::path::PathBuf {
    home().join("saves").join(crate::games::active().slug)
}

pub fn write(save: &Save, name: &str) -> anyhow::Result<std::path::PathBuf> {
    let dir = folder();
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(format!("{name}.json"));
    let temporary = dir.join(format!("{name}.tmp"));
    std::fs::write(&temporary, serde_json::to_vec(save)?)?;
    std::fs::rename(&temporary, &path)?;
    Ok(path)
}

pub fn read(name: &str) -> anyhow::Result<Save> {
    let save: Save = serde_json::from_slice(&std::fs::read(folder().join(format!("{name}.json")))?)?;
    anyhow::ensure!(save.version == VERSION, "This save is from a different version");
    Ok(save)
}

/// Saved games, most recent first: name, and what's in it.
pub fn list() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(folder()) else { return Vec::new() };
    let mut found = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?.strip_suffix(".json")?.to_owned();
            Some((e.metadata().ok()?.modified().ok()?, name))
        })
        .collect::<Vec<_>>();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, name)| name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_survives_being_written_out_and_read_back() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), solid: true, ..Default::default() });
        let mut assets = Assets::fixture();
        let rig = std::rc::Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4), ("sit", 4)]));
        let who = world.add_named(Ent { name: "guy".into(), class: "actor".into(), origin: vec3(1., 2., 3.), solid: true, ..Default::default() });
        acting::give_body(&mut world, &mut assets, who, rig.clone(), 1., None);
        {
            let actor = world.ents[who].actor.as_mut().unwrap();
            actor.play(&mut assets, "sit", true);
            actor.health = 40.;
            actor.actor_type = "enemy".into();
        }
        world.player_health = 66.;
        world.arsenal.armor = 12.;
        world.arsenal.ammo.insert("fed".into(), 77);
        world.ents[who].hidden = true;
        let save = capture(&world, None, "m1", vec3(5., 5., 5.), 1., 0.5, vec![]);
        let text = serde_json::to_string(&save).unwrap();
        let back: Save = serde_json::from_str(&text).unwrap();

        let mut fresh = World::default();
        fresh.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        fresh.rigs.insert("models/fixture".into(), Some(rig));
        apply(&back, &mut fresh, None, &mut assets);
        assert_eq!(fresh.player_health, 66.);
        assert_eq!(fresh.arsenal.armor, 12.);
        assert_eq!(fresh.arsenal.ammo["fed"], 77);
        assert!(fresh.ents[who].hidden);
        assert_eq!(fresh.ents[who].origin, vec3(1., 2., 3.));
        assert_eq!(fresh.ents[who].name, "guy");
        let actor = fresh.ents[who].actor.as_ref().unwrap();
        assert_eq!((actor.health, actor.actor_type.as_str()), (40., "enemy"));
        assert_eq!(actor.body.as_ref().unwrap().name, "sit");
    }

    #[test]
    fn what_was_moving_or_on_a_path_goes_on_after_a_load() {
        use crate::arena::script::vm::Host;
        let named = |name: &str, class: &str, origin: Vec3, target: &str| Ent {
            name: name.into(),
            class: class.into(),
            origin,
            start_origin: origin,
            target: target.into(),
            solid: true,
            ..Default::default()
        };
        let fill = |w: &mut World| {
            w.player = w.add_named(named("player", "player", Vec3::ZERO, ""));
            w.add_named(named("lift", "script_object", Vec3::ZERO, ""));
            w.add_named(named("cart", "script_origin", Vec3::ZERO, ""));
            for (name, x, y, next) in [("n1", 0., 0., "n2"), ("n2", 90., 0., "n3"), ("n3", 90., 90., "n4"), ("n4", 0., 90., "n1")] {
                w.add_named(named(name, "info_splinepath", vec3(x, y, 0.), next));
            }
        };
        let (mut world, mut assets) = (World::default(), Assets::fixture());
        fill(&mut world);
        world.ents[1].move_time = 2.;
        world.ents[1].pending = Some((Vec3::Z * 100., vec3(0., 90., 0.)));
        super::super::world::Binding { world: &mut world, assets: &mut assets }.command(
            None, Some(2), "followpath", &[Value::Entity(3), Value::Str("loop".into())]);
        assert!(world.ents[2].follow.is_some());
        for _ in 0..20 {
            world.tick(0.05, Vec3::ZERO, false);
        }
        let text = serde_json::to_string(&capture(&world, None, "m1", vec3(1., 2., 3.), 0., 0., vec![])).unwrap();
        let back: Save = serde_json::from_str(&text).unwrap();
        assert_eq!(back.feet, vec3(1., 2., 3.));
        let mut fresh = World::default();
        fill(&mut fresh);
        apply(&back, &mut fresh, None, &mut assets);
        for _ in 0..30 {
            world.tick(0.05, Vec3::ZERO, false);
            fresh.tick(0.05, Vec3::ZERO, false);
            for id in [1, 2] {
                assert!(fresh.ents[id].origin.distance(world.ents[id].origin) < 0.01);
                assert!(fresh.ents[id].rotation.dot(world.ents[id].rotation).abs() > 0.9999);
            }
        }
        assert!((fresh.ents[1].origin.z - 100.).abs() < 0.01, "the lift gets where it was going");
        assert!(fresh.ents[2].origin.distance(back.ents[2].origin) > 0.1, "the cart goes on");
    }

    /// `noIntermission` may come well before the change of level it is for.
    #[test]
    fn a_change_without_an_intermission_is_still_to_come_after_a_load() {
        let mut world = World::default();
        let mut assets = Assets::fixture();
        let mut b = super::super::world::Binding { world: &mut world, assets: &mut assets };
        super::super::vm::Host::command(&mut b, None, None, "nointermission", &[]);
        assert!(world.no_intermission);
        let mut fresh = World::default();
        apply(&capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![]), &mut fresh, None, &mut assets);
        assert!(fresh.no_intermission);
    }

    #[test]
    fn a_waiting_choice_and_the_view_modes_are_saved() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let branch = super::super::world::Branch { name: "ask".into(), question: "$$Q$$".into(), options: vec![("$$A$$".into(), "answerA".into())] };
        world.branch = Some(branch.clone());
        world.view_modes = vec!["nightvision".into()];
        world.view_mode = "structuralintegrity".into();
        world.night_vision = true;
        world.add_named(Ent { name: "beam".into(), keys: [("viewmode".to_owned(), "Tripwire".to_owned())].into(), ..Default::default() });
        let save = capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![]);
        let back: Save = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        let mut fresh = World::default();
        fresh.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        apply(&back, &mut fresh, None, &mut Assets::fixture());
        assert_eq!(fresh.ents[1].view_mode.as_deref(), Some("tripwire"));
        assert_eq!(fresh.branch, Some(branch));
        assert_eq!((fresh.view_modes.clone(), fresh.view_mode.as_str(), fresh.night_vision), (vec!["nightvision".to_owned()], "structuralintegrity", true));
    }

    #[test]
    fn game_variables_are_saved_and_old_saves_sort_theirs_by_name() {
        use crate::arena::script::vm::Host;
        let mut world = World::default();
        let mut assets = Assets::fixture();
        let mut binding = super::super::world::Binding { world: &mut world, assets: &mut assets };
        let set = |b: &mut super::super::world::Binding<'_>, name: &str, v: f32| {
            b.command(None, None, "setfloatvar", &[Value::Str(name.into()), Value::Float(v)]);
        };
        set(&mut binding, "game.IGM", 2.);
        set(&mut binding, "level.lift", 1.);
        let save = capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![]);
        assert_eq!(save.game_vars["igm"], Value::Float(2.));
        assert_eq!(save.level_vars["lift"], Value::Float(1.));
        let back: Save = serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        let mut fresh = World::default();
        apply(&back, &mut fresh, None, &mut assets);
        assert_eq!(fresh.game_vars["igm"], Value::Float(2.));
        // A save from before game variables had their own place.
        let mut old = Save::default();
        old.level_vars.insert("game.checkentmission".into(), Value::Float(1.));
        old.level_vars.insert("level.x".into(), Value::Float(3.));
        apply(&old, &mut fresh, None, &mut assets);
        assert_eq!(fresh.game_vars["checkentmission"], Value::Float(1.));
        assert_eq!(fresh.level_vars["x"], Value::Float(3.));
    }

    #[test]
    fn with_no_camera_running_saving_is_allowed() {
        let world = World::default();
        assert!(!blocked(&world));
    }
}
