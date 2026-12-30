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
    pub unheard_death: bool,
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
    /// A node the player kept it off, that it is still to go to.
    #[serde(default)]
    pub short: Option<crate::arena::actors::Short>,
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
    /// The way a script told it to turn, and until when it plays a clip a script gave it.
    #[serde(default)]
    pub turn: Option<f32>,
    #[serde(default)]
    pub scripted_until: f32,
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
    pub figure: Option<Box<super::figures::State>>,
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
    // What play gave it. Saves from before these have none, and it starts afresh.
    #[serde(default)]
    pub size: Option<(Vec3, Vec3)>,
    /// Saves from before a placed model could change have every one whole.
    #[serde(default)]
    pub version: super::fixtures::Version,
    #[serde(default)]
    pub turret: Option<super::turrets::Aim>,
    #[serde(default)]
    pub pickup: Option<(super::arsenal::Pickup, String)>,
    #[serde(default)]
    pub alpha_fade: Option<(f32, f32, f32, f32)>,
    #[serde(default)]
    pub beam: Option<super::fx::TransportBeam>,
    #[serde(default)]
    pub over_at: Option<f32>,
    #[serde(default)]
    pub next_fire: f32,
    #[serde(default)]
    pub inside: bool,
    #[serde(default)]
    pub activator: Option<usize>,
    #[serde(default)]
    pub speaking_until: f32,
    #[serde(default)]
    pub remark_until: f32,
    #[serde(default)]
    pub camera: Option<super::world::CameraRig>,
    #[serde(default)]
    pub camera_speed: Option<f32>,
    #[serde(default)]
    pub orbit_height: Option<f32>,
    #[serde(default)]
    pub watch: Option<usize>,
    #[serde(default)]
    pub fov_blend: Option<(f32, f32, f32, f32)>,
    #[serde(default)]
    pub fov: Option<f32>,
    /// The ring a circling camera is on; other paths are laid out again from their nodes.
    #[serde(default)]
    pub ring: Vec<super::world::PathNode>,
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
    /// The skill it is played on. Saves made before it was kept have none.
    #[serde(default)]
    pub skill: Option<f32>,
    /// The health limit the choice of skill set, likewise.
    #[serde(default)]
    pub handicap: Option<f32>,
    /// Whether the next film comes up from black and goes down to it, as the scripts last asked.
    #[serde(default)]
    pub film_fades: [bool; 2],
    /// Saved since a walk ends on its goal and not a frame's step short of it (`finish_walks`).
    #[serde(default)]
    pub walks_end_on_goals: bool,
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
    pub adaption: super::adaption::Adaption,
    /// Weapons that don't work on this level.
    #[serde(default)]
    pub broken: std::collections::BTreeSet<String>,
    /// When a character's `failmission` is due.
    #[serde(default)]
    pub fails_at: Option<f32>,
    /// Characters are held (`level_ai 0`).
    #[serde(default)]
    pub ai_held: bool,
    /// The threads to run when the player dies, and when a scene is skipped.
    #[serde(default)]
    pub death_thread: String,
    #[serde(default)]
    pub skip_thread: String,
    /// The screen's fade, its letterbox bars and the message on it.
    #[serde(default)]
    pub fade: Option<super::world::Fade>,
    #[serde(default)]
    pub letterbox: (f32, f32, f32, f32),
    #[serde(default)]
    pub centerprint: Option<(String, f32)>,
    /// What a game's own level scripts keep.
    #[serde(default)]
    pub level_scripts: Option<serde_json::Value>,
    pub vm: Option<VmState>,
    pub ents: Vec<EntState>,
    pub doors: Vec<(f32, u8, f32, bool, bool)>,
    /// What scripts set on each door: its stay-open time and its use sound.
    #[serde(default)]
    pub door_settings: Vec<(f32, Option<String>)>,
    /// Where scripts have taken each door.
    #[serde(default)]
    pub door_moves: Vec<[f32; 3]>,
    pub map_ents: usize,
}

const VERSION: u32 = 1;

/// Why a game can't be saved just now: a scene is running a camera whose state isn't saved (a
/// game's own level scripts save theirs), or a puzzle is being played on a screen whose state isn't.
pub fn blocked(world: &World) -> bool {
    (world.view().is_some() && !world.scripts_look()) || world.cin_run.is_some() || world.playing_puzzle()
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
                removed: e.removed || world.is_flying_off(id) || e.class == "viewmodel" || e.class == "playerbody" || held.contains(&id),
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
                figure: e.figure.as_ref().map(|f| Box::new(f.state.clone())),
                spin: e.spin,
                platform: e.platform.clone(),
                bound: e.bound,
                bound_turn: Some(e.bound_turn),
                bound_bone: e.bound_bone.clone(),
                durability: e.durability,
                alpha: e.alpha,
                size: e.size,
                version: e.version,
                turret: e.turret.clone(),
                pickup: e.pickup.clone(),
                alpha_fade: e.alpha_fade,
                beam: e.beam.clone(),
                over_at: e.over_at,
                next_fire: e.next_fire,
                inside: e.inside,
                activator: e.activator,
                speaking_until: e.speaking_until,
                remark_until: e.remark_until,
                camera: e.camera,
                camera_speed: e.camera_speed,
                orbit_height: e.orbit_height,
                watch: e.watch,
                fov_blend: e.fov_blend,
                fov: Some(e.fov),
                ring: if e.camera.is_some_and(|rig| rig.circles()) { e.path.clone() } else { Vec::new() },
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
                    unheard_death: a.unheard_death,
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
                    short: a.short.clone(),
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
                    turn: a.turn,
                    scripted_until: a.scripted_until,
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
        skill: Some(world.skill),
        handicap: Some(world.handicap),
        film_fades: world.stage.film_fades,
        walks_end_on_goals: true,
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
        ai_held: world.ai_held,
        death_thread: world.death_thread.clone(),
        skip_thread: world.skip_thread.clone(),
        fade: world.fade,
        letterbox: world.letterbox,
        centerprint: world.centerprint.clone(),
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
        level_scripts: world.rules.level_scripts.and_then(|scripts| (scripts.save)(world)),
        vm: vm.map(Vm::snapshot),
        ents,
        doors,
        door_settings: Vec::new(),
        door_moves: Vec::new(),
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
    world.handicap = save.handicap.unwrap_or(100.);
    world.cinematic = save.cinematic;
    world.frozen = save.frozen;
    world.vehicle.clone_from(&save.vehicle);
    world.fails_at = save.fails_at;
    world.ai_held = save.ai_held;
    world.death_thread.clone_from(&save.death_thread);
    world.skip_thread.clone_from(&save.skip_thread);
    world.fade = save.fade;
    world.letterbox = save.letterbox;
    world.stage.film_fades = save.film_fades;
    world.centerprint.clone_from(&save.centerprint);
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
        if world.ents[id].name != state.name {
            world.rename(id, &state.name);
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
        e.figure = state.figure.as_deref().cloned().map(super::figures::Figure::new);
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
        e.size = state.size;
        e.version = state.version;
        // A save from before turrets did anything has what the map gives.
        if state.turret.is_some() {
            e.turret.clone_from(&state.turret);
        }
        e.alpha_fade = state.alpha_fade;
        e.beam.clone_from(&state.beam);
        e.next_fire = state.next_fire;
        e.inside = state.inside;
        e.activator = state.activator;
        e.speaking_until = state.speaking_until;
        e.remark_until = state.remark_until;
        e.camera = state.camera;
        e.camera_speed = state.camera_speed;
        e.orbit_height = state.orbit_height;
        e.watch = state.watch;
        e.fov_blend = state.fov_blend;
        e.fov = state.fov.unwrap_or(e.fov);
        if !state.ring.is_empty() {
            e.path.clone_from(&state.ring);
        }
        // Saves from before these were kept: an item or effect has what its model gives it.
        if state.pickup.is_some() {
            e.pickup.clone_from(&state.pickup);
        }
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
        // The level's own body for it may be another size than a script has since made it.
        actor.scale = actor.rig.scale * saved.scale;
        actor.facing = saved.facing;
        actor.turn = saved.turn;
        actor.scripted_until = saved.scripted_until;
        actor.ai = saved.ai;
        actor.health = saved.health;
        actor.max_health = saved.max_health;
        actor.boss_health = saved.boss_health.unwrap_or(actor.boss_health);
        actor.immortal = saved.immortal;
        actor.invulnerable = saved.invulnerable;
        actor.unheard_death = saved.unheard_death;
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
        actor.short.clone_from(&saved.short);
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
    // Giving a body times an effect afresh, so this comes after.
    for (e, state) in world.ents.iter_mut().zip(&save.ents) {
        e.over_at = state.over_at.or(e.over_at);
    }
    if !save.walks_end_on_goals {
        acting::finish_walks(world);
    }
    world.relay_paths();
    world.collision_dirty = true;
    if let (Some(vm), Some(state)) = (vm, &save.vm) {
        vm.restore(state.clone());
    }
    if let (Some(scripts), Some(state)) = (world.rules.level_scripts, &save.level_scripts) {
        (scripts.restore)(world, state);
    }
}

/// What a save lost or changed between `before` and the level it was loaded into, a line for each.
/// Everything a save holds counts, and what is drawn and stands in the way. A held weapon and the
/// models fixed to a character do not: they are made again in its hand and at its bones.
pub fn differences(before: (&World, Option<&Vm>), after: (&World, Option<&Vm>)) -> anyhow::Result<Vec<String>> {
    let state = |(world, vm): (&World, Option<&Vm>)| serde_json::to_value(capture(world, vm, "", Vec3::ZERO, 0., 0., Vec::new()));
    let (mut was, mut now) = (state(before)?, state(after)?);
    let (was_ents, now_ents) = (was["ents"].take(), now["ents"].take());
    let mut found = Vec::new();
    compare("the level", &was, &now, &mut found);
    let none = Vec::new();
    let (was_ents, now_ents) = (was_ents.as_array().unwrap_or(&none), now_ents.as_array().unwrap_or(&none));
    if was_ents.len() != now_ents.len() {
        found.push(format!("{} entities, now {}", was_ents.len(), now_ents.len()));
    }
    for (id, (a, b)) in was_ents.iter().zip(now_ents).enumerate() {
        if a["carried"] == true || (a["removed"] == true && b["removed"] == true) {
            continue;
        }
        let (e, f) = (&before.0.ents[id], &after.0.ents[id]);
        let what = format!("entity {id} {} {}", e.class, e.name);
        compare(&what, a, b, &mut found);
        let seen = |w: &World| w.render_id(id).is_some();
        if seen(before.0) != seen(after.0) {
            found.push(format!("{what}: drawn {}, now {}", seen(before.0), seen(after.0)));
        }
        if e.collider.is_some() != f.collider.is_some() {
            found.push(format!("{what}: has a shape {}, now {}", e.collider.is_some(), f.collider.is_some()));
        }
    }
    Ok(found)
}

/// What characters held or had fixed to them in `before` and have not got back in `after`, which has
/// played on for a moment since its load.
pub fn empty_hands(before: &World, after: &World) -> Vec<String> {
    let there = |w: &World, id: Option<usize>| id.is_some_and(|id| !w.ents[id].removed);
    let held = |w: &World, id: usize| {
        let actor = w.ents[id].actor.as_ref()?;
        Some((actor.weapon.clone(), there(w, actor.carried), actor.attached.iter().filter(|a| there(w, a.ent)).count()))
    };
    let all = 0..before.ents.len().min(after.ents.len());
    all.filter(|&id| !before.ents[id].removed && !after.ents[id].removed)
        .filter_map(|id| {
            let (was, now) = (held(before, id)?, held(after, id)?);
            let lost = was.0 == now.0 && was.1 && !now.1 || now.2 < was.2;
            lost.then(|| format!("entity {id} {}: held {was:?}, now {now:?}", before.ents[id].name))
        })
        .collect()
}

fn compare(what: &str, was: &serde_json::Value, now: &serde_json::Value, found: &mut Vec<String>) {
    if let (Some(a), Some(b)) = (was.as_object(), now.as_object()) {
        let none = serde_json::Value::Null;
        for key in a.keys().chain(b.keys().filter(|k| !a.contains_key(*k))) {
            compare(&format!("{what}: {key}"), a.get(key).unwrap_or(&none), b.get(key).unwrap_or(&none), found);
        }
    } else if was != now {
        let short = |v: &serde_json::Value| v.to_string().chars().take(100).collect::<String>();
        found.push(format!("{what} {}, now {}", short(was), short(now)));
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

/// Delete a saved game with everything that belongs to it.
pub fn delete(name: &str) -> anyhow::Result<()> {
    delete_in(&folder(), name)
}

/// A save is `<name>.json`, and `<name>.tmp` if writing it was once cut short. The name has to be
/// that of a file in the folder itself, whatever it holds.
fn delete_in(folder: &std::path::Path, name: &str) -> anyhow::Result<()> {
    let plain = |file: &str| {
        let mut parts = std::path::Path::new(file).components();
        matches!((parts.next(), parts.next()), (Some(std::path::Component::Normal(part)), None) if part == file)
    };
    let (save, left_over) = (format!("{name}.json"), format!("{name}.tmp"));
    anyhow::ensure!(!name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && plain(&save) && plain(&left_over), "{name:?} isn't the name of a save");
    // What is at the path itself: a link is removed, not what it leads to.
    let found = std::fs::symlink_metadata(folder.join(&save))?;
    anyhow::ensure!(!found.is_dir(), "{save} is a folder");
    // The save goes last, so that one that can't be deleted whole can still be loaded.
    match std::fs::remove_file(folder.join(&left_over)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
        _ => {}
    }
    Ok(std::fs::remove_file(folder.join(&save))?)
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

    /// A saves folder of its own, inside another that holds a file no save's name may reach.
    fn saves(test: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let around = std::env::temp_dir().join(format!("arenavm-delete-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&around);
        let folder = around.join("saves");
        std::fs::create_dir_all(folder.join("inner")).unwrap();
        for file in ["saves/one.json", "saves/one.tmp", "saves/one1.json", "saves/two.json", "saves/two.tmp", "saves/inner/one.json", "outside.json"] {
            std::fs::write(around.join(file), file).unwrap();
        }
        (around, folder)
    }

    fn files(folder: &std::path::Path) -> Vec<String> {
        let mut names = std::fs::read_dir(folder).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn deleting_a_save_takes_all_of_it_and_nothing_else() {
        let (around, folder) = saves("one");
        delete_in(&folder, "one").unwrap();
        assert_eq!(files(&folder), ["inner", "one1.json", "two.json", "two.tmp"]);
        assert_eq!(files(&folder.join("inner")), ["one.json"]);
        assert!(delete_in(&folder, "one").is_err(), "it isn't there any more");
        delete_in(&folder, "one1").unwrap();
        assert_eq!(files(&folder), ["inner", "two.json", "two.tmp"], "a save with nothing left over");
        std::fs::remove_dir_all(around).unwrap();
    }

    #[test]
    fn a_saves_name_leads_nowhere_else() {
        let (around, folder) = saves("path");
        let before = files(&folder);
        let absolute = around.join("outside").to_str().unwrap().to_owned();
        for name in ["", ".", "..", "../outside", "./one", "inner/one", "inner/../one", "/one", "..\\outside", "inner\\one", "C:one", "one\0", "one.json", "*", absolute.as_str()] {
            assert!(delete_in(&folder, name).is_err(), "{name:?}");
        }
        assert_eq!((files(&folder), files(&around), files(&folder.join("inner"))), (before, vec!["outside.json".into(), "saves".into()], vec!["one.json".into()]));
        std::fs::remove_dir_all(around).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_among_the_saves_goes_without_what_it_leads_to() {
        let (around, folder) = saves("link");
        std::os::unix::fs::symlink(around.join("outside.json"), folder.join("link.json")).unwrap();
        delete_in(&folder, "link").unwrap();
        assert!(!files(&folder).contains(&"link.json".to_owned()) && around.join("outside.json").exists());
        std::fs::remove_dir_all(around).unwrap();
    }

    #[test]
    fn a_save_that_cant_be_deleted_whole_stays() {
        let (around, folder) = saves("stuck");
        // What can't be removed as a file, on any system and as any user.
        std::fs::create_dir(folder.join("odd.json")).unwrap();
        assert!(delete_in(&folder, "odd").is_err());
        std::fs::remove_file(folder.join("two.tmp")).unwrap();
        std::fs::create_dir(folder.join("two.tmp")).unwrap();
        assert!(delete_in(&folder, "two").is_err());
        assert!(folder.join("odd.json").exists() && folder.join("two.json").exists());
        std::fs::remove_dir_all(around).unwrap();
    }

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

    /// TC-17 (R-EF-004.C26): a film's fades are as they were after a load; a save from before
    /// they were kept has none.
    #[test]
    fn a_films_fades_are_kept_in_a_save() {
        let mut world = World::default();
        world.stage.film_fades = [true, false];
        let text = serde_json::to_string(&capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![])).unwrap();
        let back: Save = serde_json::from_str(&text).unwrap();
        let mut fresh = World::default();
        apply(&back, &mut fresh, None, &mut Assets::fixture());
        assert_eq!(fresh.stage.film_fades, [true, false]);
        let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
        old.as_object_mut().unwrap().remove("film_fades");
        let old: Save = serde_json::from_value(old).unwrap();
        assert_eq!(old.film_fades, [false, false]);
    }

    /// TC (R-GEN-004): what a script gave another name is found by that one after a load, and no
    /// longer by its own.
    #[test]
    fn a_name_given_in_play_is_kept_in_a_save() {
        let made = || {
            let mut world = World::default();
            for name in ["player", "crate"] {
                world.add_named(Ent { name: name.into(), class: name.into(), ..Default::default() });
            }
            world
        };
        let (mut world, mut fresh) = (made(), made());
        world.rename(1, "Bomb");
        apply(&through_a_file(&world), &mut fresh, None, &mut Assets::fixture());
        assert_eq!((fresh.named("bomb"), fresh.named("crate")), (vec![1], vec![]));
    }

    /// One who died with no death thread is still owed it after a load.
    #[test]
    fn a_dead_character_still_owed_its_thread_is_saved_so() {
        use crate::arena::script::vm::Host;
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), solid: true, ..Default::default() });
        let mut assets = Assets::fixture();
        let rig = std::rc::Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
        let who = world.add_named(Ent { name: "guy".into(), class: "actor".into(), solid: true, ..Default::default() });
        acting::give_body(&mut world, &mut assets, who, rig.clone(), 1., None);
        world.hurt(who, 500., Some(0));
        let back = through_a_file(&world);
        let mut fresh = World::default();
        fresh.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        fresh.rigs.insert("models/fixture".into(), Some(rig));
        apply(&back, &mut fresh, None, &mut assets);
        super::super::world::Binding { world: &mut fresh, assets: &mut assets }.command(None, Some(who), "killthread", &[Value::Str("counted".into())]);
        assert_eq!(fresh.take_threads(), [("counted".to_owned(), Some(who))]);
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

    /// R-GEN-004 TC-1: a character's size, turn and scripted clip.
    #[test]
    fn a_character_the_level_already_has_keeps_its_size_and_what_it_was_told() {
        let mut assets = Assets::fixture();
        let rig = std::rc::Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
        let fill = |assets: &mut Assets| {
            let mut w = World::default();
            w.player = w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
            let id = w.add_named(Ent { name: "commander".into(), class: "actor".into(), ..Default::default() });
            acting::give_body(&mut w, assets, id, rig.clone(), 1., None);
            w
        };
        let (mut world, mut fresh) = (fill(&mut assets), fill(&mut assets));
        world.ai_held = true;
        {
            let actor = world.ents[1].actor.as_mut().unwrap();
            actor.scale *= 1.5;
            actor.turn = Some(90.);
            actor.scripted_until = 7.;
            // Kept off its node by the player, it still goes there after a load.
            actor.short = Some(crate::arena::actors::Short { end: Vec3::X * 20., clip: "walk".into(), at: Vec3::ZERO, facing: None });
        }
        apply(&through_a_file(&world), &mut fresh, None, &mut assets);
        let (was, now) = (world.ents[1].actor.as_ref().unwrap(), fresh.ents[1].actor.as_ref().unwrap());
        assert_eq!((now.scale, now.turn, now.scripted_until), (was.scale, was.turn, was.scripted_until));
        assert_eq!(now.short, was.short);
        assert!(fresh.ai_held, "characters held by `level_ai` stay held");
    }

    /// R-GEN-004 TC-1: things, triggers and effects.
    #[test]
    fn a_thing_keeps_what_play_gave_it() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        world.time = 4.;
        world.add_named(Ent {
            class: "item".into(),
            size: Some((Vec3::splat(-8.), Vec3::splat(8.))),
            pickup: Some((super::super::arsenal::Pickup::Health(25.), "health".into())),
            alpha: Some(0.75),
            alpha_fade: Some((1., 0., 3., 4.)),
            next_fire: 9.,
            inside: true,
            activator: Some(0),
            speaking_until: 6.,
            over_at: Some(8.),
            fov: 40.,
            watch: Some(0),
            ..Default::default()
        });
        let mut fresh = World::default();
        fresh.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        apply(&through_a_file(&world), &mut fresh, None, &mut Assets::fixture());
        let (was, now) = (&world.ents[1], &fresh.ents[1]);
        assert_eq!(now.size, was.size);
        assert_eq!(format!("{:?}", now.pickup), format!("{:?}", was.pickup), "an item can still be taken");
        assert_eq!((now.alpha, now.alpha_fade), (was.alpha, was.alpha_fade), "a fade goes on from where it was");
        assert_eq!((now.next_fire, now.inside, now.activator), (was.next_fire, was.inside, was.activator), "a trigger isn't set off again");
        assert_eq!((now.speaking_until, now.over_at), (was.speaking_until, was.over_at));
        assert_eq!((now.fov, now.watch), (was.fov, was.watch));
    }

    /// R-GEN-004 TC-2: the check sees each kind of loss, and nothing in a good load.
    #[test]
    fn what_a_load_loses_is_named() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        world.add_named(Ent { name: "lift".into(), class: "script_object".into(), origin: Vec3::X, ..Default::default() });
        let mut assets = Assets::fixture();
        let load = |assets: &mut Assets| {
            let mut fresh = World::default();
            apply(&through_a_file(&world), &mut fresh, None, assets);
            fresh
        };
        let mut fresh = load(&mut assets);
        assert_eq!(differences((&world, None), (&fresh, None)).unwrap(), Vec::<String>::new());
        fresh.ents[1].origin = Vec3::Y;
        fresh.player_health += 5.;
        let found = differences((&world, None), (&fresh, None)).unwrap();
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("the level: health"), "{found:?}");
        assert!(found[1].starts_with("entity 1 script_object lift: origin"), "{found:?}");
        fresh = load(&mut assets);
        fresh.add_named(Ent::default());
        assert_eq!(differences((&world, None), (&fresh, None)).unwrap(), ["2 entities, now 3"]);
        fresh = load(&mut assets);
        fresh.ents[1].removed = true;
        assert!(!differences((&world, None), (&fresh, None)).unwrap().is_empty());
    }

    /// R-GEN-004 TC-1: a camera goes on round what it circles, and along its path.
    #[test]
    fn cameras_go_on_along_their_paths() {
        use crate::arena::script::vm::Host;
        let fill = |w: &mut World| {
            w.player = w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
            for name in ["round", "along"] {
                w.add_named(Ent { name: name.into(), class: "func_camera".into(), ..Default::default() });
            }
            for (name, x, next) in [("n1", 0., "n2"), ("n2", 90., "n3"), ("n3", 180., "n4"), ("n4", 270., "")] {
                w.add_named(Ent { name: name.into(), class: "info_splinepath".into(), origin: Vec3::X * x, start_origin: Vec3::X * x, target: next.into(), ..Default::default() });
            }
        };
        let (mut world, mut fresh, mut assets) = (World::default(), World::default(), Assets::fixture());
        fill(&mut world);
        fill(&mut fresh);
        let mut b = super::super::world::Binding { world: &mut world, assets: &mut assets };
        b.command(None, Some(1), "orbit", &[Value::Entity(0), Value::Entity(0)]);
        b.command(None, Some(2), "follow", &[Value::Entity(3)]);
        world.tick(0.05, Vec3::ZERO, false);
        apply(&through_a_file(&world), &mut fresh, None, &mut assets);
        for _ in 0..20 {
            world.tick(0.05, Vec3::ZERO, false);
            fresh.tick(0.05, Vec3::ZERO, false);
        }
        for id in [1, 2] {
            assert_eq!(format!("{:?}", fresh.ents[id].camera), format!("{:?}", world.ents[id].camera));
        }
        assert_eq!(fresh.ents[1].path.len(), 4);
        assert_eq!(fresh.ents[3].path.len(), world.ents[3].path.len());
    }

    /// R-GEN-004 TC-3: a save from before a kind of state was kept still loads, and that starts afresh.
    #[test]
    fn a_save_without_the_newer_fields_still_loads() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        world.add_named(Ent { name: "crate".into(), origin: Vec3::X, next_fire: 9., inside: true, fov: 40., ..Default::default() });
        world.ai_held = true;
        let mut old = serde_json::to_value(capture(&world, None, "m1", Vec3::ZERO, 0., 0., vec![])).unwrap();
        let drop = |v: &mut serde_json::Value, keys: &[&str]| {
            for key in keys {
                assert!(v.as_object_mut().unwrap().remove(*key).is_some(), "{key} is in a save");
            }
        };
        drop(&mut old, &["ai_held", "death_thread", "skip_thread", "fade", "letterbox", "centerprint"]);
        let newer = [
            "size", "pickup", "alpha_fade", "beam", "over_at", "next_fire", "inside", "activator", "speaking_until", "remark_until", "camera",
            "camera_speed", "orbit_height", "watch", "fov_blend", "fov", "ring",
        ];
        for ent in old["ents"].as_array_mut().unwrap() {
            drop(ent, &newer);
        }
        let old: Save = serde_json::from_value(old).unwrap();
        let mut fresh = World::default();
        apply(&old, &mut fresh, None, &mut Assets::fixture());
        let e = &fresh.ents[1];
        assert_eq!((e.origin, e.next_fire, e.inside, e.fov), (Vec3::X, 0., false, Ent::default().fov));
        assert!(!fresh.ai_held);
    }

    fn through_a_file(world: &World) -> Save {
        let save = capture(world, None, "m1", Vec3::ZERO, 0., 0., vec![]);
        serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap()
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

    #[test]
    fn a_camera_a_games_own_level_scripts_hold_can_be_saved() {
        let mut world = World::default();
        world.ents.push(super::super::world::Ent::default());
        world.look_from(Some((Vec3::ZERO, Vec3::ZERO, 80.)));
        assert!(blocked(&world), "nothing keeps this camera");
        world.stage.state = Some(Box::new(()));
        assert!(!blocked(&world), "the scripts' machine keeps it");
    }
}
