//! What level scripts act on: the map's entities, their motion and triggers, the camera, fades
//! and dialogue timing. The rest of the game reads this each frame. Commands that belong to
//! later phases (actor AI, weapons, objectives) are accepted and counted, so a level keeps
//! running and the check shows what remains.
use super::lang::Value;
use super::vm::{float, text, vector, Host, Reply, Wake};
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::collision::Collider;
use macroquad::prelude::*;
use std::collections::{BTreeMap, VecDeque};

/// Batch id for a placed model a script can reach, above any inline model number.
pub const PLACED_BASE: usize = 1_000_000;
/// How far over a moving platform a character may stand and still ride it, in units (a
/// standing gap, assumed; scripts place characters 2 units over the floor).
const RIDE_GAP: f32 = 8.;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PathNode {
    pub origin: Vec3,
    pub angles: Vec3,
    pub speed: f32,
    /// The field of view a camera takes on here, or 0 to keep its own.
    pub fov: f32,
    /// How long that takes, in seconds, if the node says.
    pub fade: Option<f32>,
    /// What a camera turns to here, by name: an entity, or `node` for the way the nodes face.
    pub watch: String,
    /// What a thing on the path sets off as it gets here (`thread`).
    pub thread: String,
}

/// The furthest a body is pushed out of something solid at once: about its own width (assumed).
const PUSH_OUT: f32 = 40.;

/// A moving light an entity carries (`lightOn`, `lightRadius`, `lightRed`...).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Lamp {
    pub on: bool,
    pub color: Vec3,
    pub radius: f32,
}
impl Default for Lamp {
    fn default() -> Self {
        Self { on: false, color: Vec3::ONE, radius: 0. }
    }
}

#[derive(Default)]
pub struct Ent {
    /// How it last moved along its path, a second.
    pub velocity: Vec3,
    pub name: String,
    pub class: String,
    pub origin: Vec3,
    pub rotation: Quat,
    pub start_origin: Vec3,
    pub model: Option<usize>,
    pub map_index: Option<usize>,
    pub hidden: bool,
    pub solid: bool,
    pub removed: bool,
    pub triggerable: bool,
    /// A script object told `touchtriggers`: it sets off the triggers that answer to such things.
    pub(super) touches_triggers: bool,
    /// Where a character stood when the triggers were last looked at.
    pub(super) stood_at: Option<Vec3>,
    pub light: Lamp,
    /// When an effect that plays once is over, and goes.
    pub(super) over_at: Option<f32>,
    pub volume: Option<(Vec3, Vec3)>,
    pub(super) thread: String,
    pub(super) on_use: String,
    pub(super) on_touch: String,
    pub(super) target: String,
    pub(super) once: bool,
    pub(super) delay: f32,
    pub(super) next_fire: f32,
    pub(super) inside: bool,
    /// Who last set this trigger off (`getlastactivatingentity`).
    pub(super) activator: Option<usize>,
    pub(super) vars: BTreeMap<String, Value>,
    pub(super) keys: BTreeMap<String, String>,
    pub(super) move_time: f32,
    /// A move asked for and not yet started: the offset, and the turn as pitch, yaw and roll
    /// in degrees added to the entity's own angles.
    pub(super) pending: Option<(Vec3, Vec3)>,
    pub(super) motion: Option<Motion>,
    pub(super) spin: Vec3,
    /// How it answers to the player's weight, for one that tips or sinks.
    pub(super) platform: Option<super::platforms::Platform>,
    pub(super) bound: Option<(usize, Vec3)>,
    /// The bone of what it is bound to that it hangs from, for a character's own parts
    /// (`attachactor`); `acting::hang` places it once that has moved.
    pub(super) bound_bone: Option<String>,
    /// When it can next spurt from a kind of hit that only draws one now and then (`bleed`).
    pub(super) bleeds_after: f32,
    /// The rotation of what it is bound to when last followed, so it turns as that turns.
    pub(super) bound_turn: Quat,
    /// Its solid shape turned to its last rotation, kept as turning a shape is slow.
    pub(super) turned: std::cell::RefCell<Option<(Quat, Collider)>>,
    pub(super) speaking_until: f32,
    /// Until when it is making a remark of its own (`talk::remark`), which no script waits for.
    pub(super) remark_until: f32,
    /// What it says when used, and in a fight.
    pub(super) lines: Option<Box<super::talk::Lines>>,
    pub(super) camera: Option<CameraRig>,
    /// A camera's own `speed`, times that of the path it is on.
    pub(super) camera_speed: Option<f32>,
    /// `orbit_height`, for the next `orbit`.
    pub(super) orbit_height: Option<f32>,
    /// What a camera keeps turned towards (`watch`), whatever its path says.
    pub(super) watch: Option<usize>,
    /// A thing (not a character) travelling a spline path, from `followpath`.
    pub(super) follow: Option<Following>,
    pub(super) path: Vec<PathNode>,
    pub(super) fov: f32,
    pub(super) fov_blend: Option<(f32, f32, f32, f32)>,
    pub(super) weapon: Option<String>,
    pub(super) pending_speed: Option<f32>,
    /// When its last move was due to end, and the tick that found it ended (see `CARRY`).
    pub(super) move_ended: Option<(f32, f32)>,
    pub(super) collider: Option<Collider>,
    pub actor: Option<Box<crate::arena::actors::Actor>>,
    pub(super) cin: Option<std::rc::Rc<crate::arena::actors::cin::Cin>>,
    pub(super) on_end: String,
    /// How see-through scripts have made it: now, and where it's heading.
    pub(super) alpha: Option<f32>,
    pub(super) alpha_fade: Option<(f32, f32, f32, f32)>,
    /// A transporter beam on it: the shader drawn over its body, and when the beam began.
    pub(super) beam: Option<super::fx::TransportBeam>,
    pub(super) on_damage: String,
    /// `addrequireddamagemod`: when any are given, only harm by one of these means of death
    /// (a weapon's `meansofdeath`) reaches it; the rest does nothing, not even its `ondamage`
    /// (the welding panels give way only to the phaser and the vaporizer).
    pub(super) required_means: Vec<String>,
    /// `nodamage` on an entity that isn't a script object: harm does nothing to it until
    /// `takedamage` (gamex86.dll Entity events `0x104d5d40`, `0x104d5ce0`).
    pub(super) no_damage: bool,
    /// `handlesdamage`: harm takes health from this script object. Without it, harm only runs its
    /// `ondamage` (gamex86.dll `0x102e507c`). See `is_script_object`.
    pub(super) handles_damage: bool,
    /// What it can take, for things that break. Characters keep theirs on the actor.
    pub durability: Option<f32>,
    /// How it goes up when its health runs out, for a model that explodes (`classname ExplodeObject`).
    pub explosive: Option<super::quake::Explosive>,
    pub pickup: Option<(super::arsenal::Pickup, String)>,
    /// A model with no skeleton, created in play, that the renderer draws as a placed model.
    pub prop: bool,
    /// A terminal that hands out health or armour while used.
    pub dispenser: Option<super::arsenal::Dispenser>,
    /// Drawn only in this tricorder view mode (`viewmode`).
    pub view_mode: Option<String>,
    /// A box around the origin given by `setsize`.
    pub size: Option<(Vec3, Vec3)>,
}

/// Scripts build a long smooth move from many short ones, each given when the last has ended
/// (`global_acceleratedmovement.scr`: a lift's 8 s in steps of about 0.1 s). A move is found ended
/// a part of a frame late, so each takes up from when the last was due to end; starting afresh
/// would lose that part every step, and make lifts slower the lower the frame rate. This is the
/// most a move may be behind, in seconds, so that a long hitch isn't made up in a rush.
const CARRY: f32 = 0.1;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Motion {
    from: Vec3,
    to: Vec3,
    from_rot: Quat,
    to_rot: Quat,
    start: f32,
    time: f32,
    /// For something bound when the move began: its offset from what it is bound to then. The
    /// move is made from there, so it goes on following what it is bound to.
    bound_from: Option<Vec3>,
}

/// A line a script asks about: how long, whom it looks for, and whether it met them.
pub(super) struct Beam {
    pub length: f32,
    pub target: usize,
    pub hits: bool,
    pub asked: f32,
}

/// A thing on a path (`followpath ( path , options… )`, gamex86.dll `0x102e5c10`).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Following {
    rig: CameraRig,
    turning: Turning,
    /// `loop`: from the last node back to the first, for good.
    round: bool,
}

/// How a thing on a path turns (each frame, `0x102e6394`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Turning {
    /// As the path's nodes are turned.
    Path,
    /// `normalangles`: to face the way it goes, upright.
    Ahead,
    /// `ignoreangles`: not at all.
    Kept,
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct CameraRig {
    /// The entity whose `path` it is on: for one circling something, the camera itself.
    path: usize,
    /// How far along (`sample`).
    at: f32,
    /// How many of the path's nodes it has reached.
    passed: usize,
    /// `orbit`: what it circles. Its path is then a ring round that, wherever it goes.
    about: Option<usize>,
}

impl CameraRig {
    fn new(path: usize) -> CameraRig {
        CameraRig { path, at: PATH_START, passed: 0, about: None }
    }
    /// Along by `dt` seconds, at `pace` times the speed its nodes give.
    fn advance(&mut self, nodes: &[PathNode], dt: f32, pace: f32, round: bool) {
        let steps = (dt / 0.05).ceil().max(1.);
        for _ in 0..steps as usize {
            self.at += sample(nodes, self.at, round).2 * pace * dt / steps;
        }
    }
    /// The path is a ring of its own, which no entities lay out.
    pub(super) fn circles(&self) -> bool {
        self.about.is_some()
    }
    /// How many nodes it has come to: one on starting, and another for each whole step.
    fn reached(&self) -> usize {
        (self.at - PATH_START + 0.001).max(0.) as usize + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fade {
    pub from: f32,
    pub to: f32,
    pub start: f32,
    pub time: f32,
    pub colour: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// Tilt about the line of sight, clockwise.
    pub roll: f32,
    pub fov: f32,
}

/// How far off a use trigger answers: they sit in walls and consoles, at arm's length.
const SWITCH_REACH: f32 = 64.;
/// And in line with the view: the original looks as far as `SWITCH_REACH` from the eye, goes back half
/// the body's width, and presses what lies within this of there (gamex86.dll, `Player::DoUse`). The
/// original presses nothing else; here what is close by answers too, whichever way they face.
const SWITCH_AROUND: f32 = 31.;

/// Whom a trigger answers to: bits of its `spawnflags` (`Ent::answers_to`).
pub const PLAYERS: u32 = 4;
pub const CHARACTERS: u32 = 8;
pub const SCRIPT_OBJECTS: u32 = 32;

/// The key the player's forced way of moving is kept under (`forcemovetype`).
pub(super) const MOVE_TYPE: &str = "$movetype";
/// A point that draws the player along, alone or as part of a path, and the key that says it
/// works. Every new one has it (`World::add`). One in a save from before December 2026 doesn't,
/// and stays off until a script sets it: that save's level had turned it off to no effect.
const GRAVITY_POINT: &str = "info_grav_pathnode";
const ACTIVE: &str = "$active";

/// What a push trigger does to whoever stands in it (`World::push_at`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Push {
    /// Set going at this velocity, toward the trigger's target.
    Throw(Vec3),
    /// Carried along at this velocity while in it.
    Blow(Vec3),
}

pub enum Event {
    Sound(String, Vec3),
    Dialog(String, Vec3),
    OpenDoor(usize),
    CloseDoor(usize),
    /// A door fired by a trigger or a script's `trigger`: it opens, or closes if it is one that does.
    FireDoor(usize),
    LockDoor(usize, bool),
    /// A door's stay-open time (negative: stays open) and its use sound, from scripts.
    DoorWait(usize, f32),
    DoorNoise(usize, String),
    Music(String),
    VertexClip(usize, String, bool),
    StopVoices,
}

#[derive(Default)]
pub struct World {
    /// What the running game does that its data doesn't say.
    pub rules: &'static crate::games::Rules,
    pub ents: Vec<Ent>,
    /// The entity whose position the sky is seen from (`rendereffects +skyorigin`).
    pub sky_origin: Option<usize>,
    /// Distance fog: `$world.farplane` and `farplane_color`. No fog at distance 0.
    pub farplane: (f32, Vec3),
    pub weather: super::weather::Weather,
    /// The drops falling now.
    pub sky: super::weather::Sky,
    /// The player's gravity from `$world.physicsvar("gravity", n)`; none is the game's own (800).
    pub gravity: Option<f32>,
    by_name: BTreeMap<String, Vec<usize>>,
    pub player: usize,
    cam_object: usize,
    pub(super) world_object: usize,
    pub time: f32,
    pub frozen: bool,
    pub cinematic: bool,
    /// The thread a script gave to run if the player skips the scene (`skipthread`).
    pub skip_thread: String,
    active_camera: Option<usize>,
    pub(super) letterbox: (f32, f32, f32, f32),
    pub(super) fade: Option<Fade>,
    pub events: Vec<Event>,
    pub next_level: Option<String>,
    pub player_warp: Option<Vec3>,
    /// The way a script turned the player to face (`playerviewangles`): pitch and yaw in degrees.
    pub player_turn: Option<(f32, f32)>,
    /// Lines scripts ask about (`traceHitsEntity`), by entity and tag. Each is measured once a
    /// frame (`acting::measure_beams`), so an answer is a frame old.
    pub(super) beams: BTreeMap<(usize, String), Beam>,
    pub collision_dirty: bool,
    pub(super) start_threads: Vec<(String, Option<usize>)>,
    /// `level_ai(0)`: every character's AI held until `level_ai(1)` (a holodeck lesson's
    /// opening, while its grid fades).
    pub ai_held: bool,
    /// The thread each group runs when its last member dies (`groupdeaththread`), by group number.
    /// It is the group's, not the member's it was told through.
    pub(super) group_threads: BTreeMap<String, String>,
    /// A save is being read, which has every character's parts already.
    pub(super) restoring: bool,
    /// The character the player has just used, for it to answer (`talk::tick`).
    pub(super) talk_to: Option<usize>,
    /// A context every character is asked for a remark in, at the next tick.
    pub(crate) remark_for_all: Option<&'static str>,
    /// The entities a fire is passing through just now, to stop a chain that loops.
    firing: Vec<usize>,
    /// Variables a script set by name. Those named `game.` last the whole game: they travel to
    /// the next level and into saves. The rest (`level.` or no prefix) belong to this level.
    pub(super) level_vars: BTreeMap<String, Value>,
    pub game_vars: BTreeMap<String, Value>,
    /// `noIntermission` was called: the change of level to come ends a set of joined levels (see
    /// the viewer's `return_to`).
    pub no_intermission: bool,
    /// How often each command not yet implemented was asked for.
    pub unknown: BTreeMap<String, u32>,
    pub deferred: BTreeMap<String, u32>,
    pub missing_targets: u32,
    pub centerprint: Option<(String, f32)>,
    pub(super) model_bounds: std::sync::Arc<Vec<(Vec3, Vec3)>>,
    /// Bodies by definition, as characters come and go.
    pub rigs: BTreeMap<String, Option<std::rc::Rc<crate::arena::actors::rig::Rig>>>,
    /// Characters the renderer hasn't heard of yet.
    pub new_bodies: Vec<usize>,
    /// Models with no skeleton, created in play, the renderer hasn't heard of yet.
    pub new_props: Vec<usize>,
    pub cin_run: Option<super::acting::CinRun>,
    pub library: super::brain::Library,
    pub nav: crate::arena::actors::nav::Nav,
    pub weapons: BTreeMap<String, Option<std::rc::Rc<super::acting::Weapon>>>,
    /// Shots in the air: from, to, and when they vanish.
    pub tracers: Vec<(Vec3, Vec3, f32)>,
    /// Spurts from hits to show: the effect, where, which way it faces and its size.
    pub(super) spurts: Vec<(String, Vec3, Vec3, f32)>,
    pub player_health: f32,
    /// Which way the player is walking this frame (length up to 1), for pushing characters.
    pub player_push: Vec2,
    /// What the player is in and working from (`useentity`), if anything.
    pub vehicle: Option<super::vehicle::Vehicle>,
    pub damage_taken: f32,
    /// Things that spawners have been told to produce: spawner entity ids.
    pub spawn_requests: Vec<usize>,
    /// Explosions a brush made as it broke (`doexplosion`), with where: played by the actors' tick.
    pub(super) bursts: Vec<(String, Vec3)>,
    /// What the Borg have learnt of the player's weapons, and the shields to show for it.
    pub adaption: super::adaption::Adaption,
    pub(crate) shields: Vec<super::adaption::Shield>,
    /// Hits shield armour stopped since the last frame: their means, where, and facing which way.
    pub(crate) reflections: Vec<(String, Vec3, Vec3)>,
    /// Weapons that don't work on this level (`$world.addbroken`), as the I-Mod while it is jammed.
    pub broken: std::collections::BTreeSet<String>,
    pub deaths: Vec<(usize, Option<String>)>,
    pub arsenal: super::arsenal::Arsenal,
    pub objectives: super::objectives::Objectives,
    pub flying: Vec<super::arsenal::Flying>,
    /// Noises not yet heard, when each who fires may next be heard, and what keeps noise out.
    pub noises: Vec<super::noise::Noise>,
    pub next_shot_noise: BTreeMap<usize, f32>,
    pub areas: super::noise::Areas,
    /// Earthquakes under way, how they shake the view, and harm effects have still to do. None of
    /// it is saved: it is over in moments.
    pub quakes: Vec<super::quake::Quake>,
    pub shake: super::quake::Shake,
    /// The map's named groups of lights, as scripts have set them.
    pub lights: super::lights::Lights,
    /// What is left of the kick the player's shots gave their view, in degrees.
    pub kick: Vec3,
    /// Scene cameras shake too (`canShakeCamera`); they don't unless a script says so.
    pub camera_shakes: bool,
    pub harms: Vec<super::quake::Harm>,
    /// What clips have told their entities to do that a script could have said as well.
    pub clip_commands: Vec<(usize, String, Vec<String>)>,
    /// How often a script has changed whom characters would rather fight (`sethatemodifier`).
    pub(super) hate_changes: u32,
    pub rounds: BTreeMap<String, Option<super::arsenal::Round>>,
    pub mission_failed: bool,
    /// When a character's `failmission <seconds>` fails the mission.
    pub fails_at: Option<f32>,
    pub death_thread: String,
    /// What scripts asked the interface to do.
    pub ui_commands: Vec<String>,
    pub puzzle: Option<(usize, f32)>,
    /// What harm to the player is multiplied by at the chosen skill level; none is 1.
    pub player_damage_scale: Option<f32>,
    /// The tricorder's puzzles are played on their own screens, not solved by holding Use.
    pub plays_puzzles: bool,
    /// `time_scale`: how fast time goes; none is 1.
    pub time_scale: Option<f32>,
    /// The skill level, 0 to 3, which scripts read as the setting `skill`.
    pub skill: f32,
    /// The player stands on something (`isplayeronground`); the game loop keeps it.
    pub player_grounded: bool,
    /// The way the player looks; the game loop keeps it.
    pub player_look: Vec3,
    /// What the tricorder's scan is on this frame.
    pub scanned: Option<usize>,
    /// The model the script gave the player, whose definition names their sounds.
    pub player_model: String,
    /// How fast and which way the player moved over the last tick.
    pub player_velocity: Vec3,
    /// A conversation choice waiting for the player, from `branchdialog`.
    pub branch: Option<Branch>,
    /// Sounds and effects definitions play.
    pub fx: super::fx::Fx,
    /// The tricorder view modes the scripts have made available, and the one in use.
    pub view_modes: Vec<String>,
    pub view_mode: String,
    /// Night vision, the player's own view mode (`nightvision`), on or off. It needs no tricorder.
    pub night_vision: bool,
    /// What each view mode does, from `global/viewmodes.txt`.
    pub view_mode_defs: std::rc::Rc<BTreeMap<String, ViewModeDef>>,
    /// The level's name, as its map file is named.
    pub map_name: String,
    /// Collectibles (`classname SecretItem`) taken this game, as `map x y z`. They travel to the
    /// next level and into saves, as `game.` variables do.
    pub secrets: std::collections::BTreeSet<String>,
    /// Secret areas (`trigger_secret`) found on this level.
    pub secret_areas: u32,
    /// Screens the scripts put over the view (`addhud`), and stats they set (`setstat`).
    pub huds: Vec<String>,
    pub stats: BTreeMap<String, f32>,
    /// Sounds entities loop (`loopsound`) until `stoploopsound` or `stopsound`, by entity.
    pub loops: BTreeMap<usize, String>,
    /// Sounds clips loop (a clip's `loopsound`) for as long as the clip plays, by entity. Not
    /// saved: the clips start them again.
    pub clip_loops: BTreeMap<usize, String>,
    /// The player's own body, drawn while they play through a scene camera, and its model.
    pub player_body: Option<(usize, String)>,
    /// The gameplay database, which characters' `archetype` names their health and sight from.
    pub gameplay: std::rc::Rc<crate::arena::gameplay::Gameplay>,
}

/// A view mode's entry in `global/viewmodes.txt`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewModeDef {
    /// `useFullBright`: the world is drawn without its lighting, at full brightness.
    pub full_bright: bool,
    /// `sendWhenNotInMode`: what is marked for the mode shows outside it too.
    pub shown_outside: bool,
}

/// The view mode an entity's keys say it shows in, if any.
pub(super) fn view_mode_of(keys: &BTreeMap<String, String>) -> Option<String> {
    let mode = keys.get("viewmode")?.trim().to_ascii_lowercase();
    (!matches!(mode.as_str(), "" | "none" | "normal")).then_some(mode)
}

/// `global/viewmodes.txt`: `begin <mode>`, then `key value` lines, then `end`.
pub fn parse_view_modes(text: &str) -> BTreeMap<String, ViewModeDef> {
    let mut out = BTreeMap::new();
    let mut current: Option<(String, ViewModeDef)> = None;
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let (Some(key), value) = (words.next(), words.next()) else { continue };
        match (key.to_ascii_lowercase().as_str(), &mut current) {
            ("begin", _) => current = value.map(|v| (v.to_ascii_lowercase(), ViewModeDef::default())),
            ("end", _) => {
                if let Some((name, def)) = current.take() {
                    out.insert(name, def);
                }
            }
            ("usefullbright", Some((_, def))) => def.full_bright = value == Some("1"),
            ("sendwhennotinmode", Some((_, def))) => def.shown_outside = value == Some("1"),
            _ => {}
        }
    }
    out
}

/// One `branchdialog` from a `dialog/*.blg` file: the question, and each option's text and the
/// level thread it runs. Texts are usually `$$Key$$` strings.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Branch {
    pub name: String,
    pub question: String,
    pub options: Vec<(String, String)>,
}

/// Every `branchdialog` block in a `.blg` file, by lower-case name.
pub fn parse_branches(text: &str) -> BTreeMap<String, Branch> {
    let mut out = BTreeMap::new();
    let mut current: Option<Branch> = None;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("");
        let words = crate::bsp::tokens(line).unwrap_or_default();
        let Some(first) = words.first() else { continue };
        match first.to_ascii_lowercase().as_str() {
            "branchdialog" if words.len() > 1 => {
                current = Some(Branch { name: words[1].to_ascii_lowercase(), ..Default::default() });
            }
            "question" if words.len() > 1 => {
                if let Some(b) = &mut current {
                    b.question = words[1].clone();
                }
            }
            "option" if words.len() > 2 => {
                if let Some(b) = &mut current {
                    b.options.push((words[1].clone(), words[2].clone()));
                }
            }
            "}" => {
                if let Some(b) = current.take() {
                    out.insert(b.name.clone(), b);
                }
            }
            _ => {}
        }
    }
    out
}

/// A branch dialog by name, from whichever `dialog/*.blg` defines it: visits to a deck share the
/// deck's file, so the level's own name isn't enough.
fn find_branch(assets: &mut Assets, name: &str) -> Option<Branch> {
    let key = name.to_ascii_lowercase();
    let files = assets.names().filter(|n| n.starts_with("dialog/") && n.ends_with(".blg")).map(str::to_owned).collect::<Vec<_>>();
    files.into_iter().find_map(|file| {
        let text = String::from_utf8_lossy(&assets.read(&file).ok()?).into_owned();
        parse_branches(&text).remove(&key)
    })
}

/// Commands that belong to later phases. Scripts expect them to succeed.
const LATER: &[&str] = &[
    // Actors: Phase 6.
    "follow_actor", "attack", "aggressive", "immortal",
    "followpath",
    "setactorflag", "archetype",
    "immobilize", "health", "gethealth", "pushable",
    "fuzzyengine", "maxdist", "enablepain", "disablepain",
    // Player, weapons, objectives and menus: Phase 7.
    "setobjectiveshow", "setobjectivecomplete", "setobjectivefailed", "missionobjective", "loadobjectives",
    "give", "use", "ammo", "viewmode", "playerdeaththread", "sendclientcommand",
    "allowmusicducking", "dontsaveorientation", "spawneffectname",
    "surface", "rendereffects",
    "entity_fade_dist", "contents", "pushable", "model",
    "flags", "farplane", "farplane_color", "weather", "wind_direction", "wind_intensity", "playerviewangles", "physicsvar", "useentity", "watercolor", "dialog", "stopdialog", "alias",
    "precache", "cache", "force_music", "setplayerusable",
];

impl World {
    /// The variables a script name belongs to, and its key there: `game.` names are kept for the
    /// whole game, `level.` names and bare names for this level. Names are case-insensitive.
    pub(super) fn vars(&mut self, name: &str) -> (&mut BTreeMap<String, Value>, String) {
        let key = name.trim().to_ascii_lowercase();
        if let Some(rest) = key.strip_prefix("game.") {
            (&mut self.game_vars, rest.to_owned())
        } else {
            let rest = key.strip_prefix("level.").unwrap_or(&key).to_owned();
            (&mut self.level_vars, rest)
        }
    }
    /// The number in a `level.` or `game.` variable named in full; nothing when the name says
    /// neither, or when there is no such variable (gamex86.dll `0x100e2aa6`).
    pub(super) fn script_number(&self, name: &str) -> Option<f32> {
        let key = name.trim().to_ascii_lowercase();
        let value = match key.split_once('.')? {
            ("game", rest) => self.game_vars.get(rest),
            ("level", rest) => self.level_vars.get(rest),
            _ => None,
        };
        value.map(|v| float(Some(v)))
    }
    #[cfg(test)]
    pub(super) fn set_level_number(&mut self, name: &str, value: f32) {
        self.level_vars.insert(name.into(), Value::Float(value));
    }
}

impl Ent {
    /// An entity with a name and nothing else, for tests.
    #[cfg(test)]
    pub(crate) fn fixture(name: &str) -> Self {
        Self { name: name.into(), class: name.into(), ..Default::default() }
    }
    /// Saying anything, a script's line or a remark of its own.
    pub(super) fn talking(&self, now: f32) -> bool {
        self.speaking_until > now || self.remark_until > now
    }
    /// Whether using it does something: a script's thread, or an answer of its own.
    fn answers_use(&self) -> bool {
        !self.on_use.is_empty() || (self.actor.as_ref().is_some_and(|a| a.health > 0.) && self.lines.as_ref().is_some_and(|l| l.answers()))
    }
    /// Hidden, and out of the player's reach with it. `hide` only stops a thing being drawn (gamex86.dll
    /// `0x101f1d00`), so one still solid is used all the same: m7l1a's power switch is hidden till it has
    /// been used, with a dead twin showing in its place. Scripts add `notsolid` to put a panel out of use.
    fn hidden_from_use(&self) -> bool {
        self.hidden && !(self.solid && self.actor.is_none())
    }
    /// A brush that breaks apart when fired (`func_explodeobject`, `func_explodingwall`), as
    /// the grates of m4l1a's lurker cubbies do when a lurker reaches them.
    pub fn breaks_when_fired(&self, classes: &crate::games::Classes) -> bool {
        classes.breaking.contains(&self.class.as_str())
    }
    /// Does it slide along a path it is told to follow, as things do? Characters walk theirs; a
    /// character's model put up as a prop (`script_model`: m4l2b's flying chewers) is a thing.
    pub(super) fn on_rails(&self) -> bool {
        self.class.starts_with("script_") || self.actor.as_ref().is_none_or(|a| !a.rig.is_actor())
    }
    /// Whom a trigger answers to, as `PLAYERS`, `CHARACTERS` and `SCRIPT_OBJECTS` bits: each class
    /// has its own usual ones, and the map's `spawnflags` turn each over, so 4 on an ordinary
    /// trigger keeps the player out and 8 lets characters in (gamex86.dll `0x1031422c`; 16,
    /// projectiles, isn't read). Bit 1 on a touch trigger leaves nothing to touch, so only
    /// scripts and damage set it off.
    pub fn answers_to(&self, classes: &crate::games::Classes) -> u32 {
        // Some maps write it as `2.000000`.
        let flags = self.key("spawnflags").and_then(|f| f.trim().parse::<f32>().ok()).unwrap_or(0.) as u32;
        let usual = match self.class.as_str() {
            "trigger_once" | "trigger_multiple" if flags & 1 != 0 => return 0,
            "trigger_hurt" | "trigger_damagetargets" | "trigger_push" => PLAYERS | CHARACTERS,
            other if classes.push_any.contains(&other) => PLAYERS | CHARACTERS,
            // Its bits 32 and 64 are its own.
            "trigger_teleport" => return PLAYERS,
            _ => PLAYERS,
        };
        (usual ^ flags) & (PLAYERS | CHARACTERS | SCRIPT_OBJECTS)
    }
    /// An object scripts run (`script_object`, `script_model`…): what harm does to it is theirs
    /// to say, and it stays at no health until they remove it.
    pub fn is_script_object(&self) -> bool {
        self.class.starts_with("script_")
    }
    /// A trigger that goes off when it is destroyed (`triggerondeath`), not when touched.
    pub fn triggers_on_death(&self) -> bool {
        self.key("triggerondeath").is_some_and(|v| v.trim() != "0") && self.durability.is_some()
    }
    /// A key it was given, by the map or a script; map keys are written in any case.
    pub fn key(&self, name: &str) -> Option<&str> {
        self.keys.get(name).or_else(|| self.keys.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v)).map(String::as_str)
    }
    /// Who must stand in a call volume with the player before it goes off: the map's
    /// `requiredentity` key and each name a script's `requiredentity` adds.
    pub fn required(&self) -> Vec<String> {
        self.key("requiredentity").map_or(Vec::new(), |v| v.split_whitespace().map(|n| n.trim_start_matches('$').to_ascii_lowercase()).collect())
    }
    fn require(&mut self, name: &str) {
        let mut list = self.required();
        let name = name.trim().trim_start_matches('$').to_ascii_lowercase();
        if !name.is_empty() && !list.contains(&name) {
            list.push(name);
        }
        self.keys.retain(|k, _| !k.eq_ignore_ascii_case("requiredentity"));
        self.keys.insert("requiredentity".into(), list.join(" "));
    }
    pub fn is_call_volume(&self, classes: &crate::games::Classes) -> bool {
        classes.call_volumes.contains(&self.class.as_str())
    }
    pub fn clear_alpha(&mut self) {
        self.alpha = None;
        self.alpha_fade = None;
    }
    /// Where it stands once any motion under way has finished.
    pub(super) fn destination(&self) -> Vec3 {
        self.motion.map_or(self.origin, |m| m.to)
    }
}

impl Ent {
    /// Its solid shape where it stands now, turned as it is turned.
    pub(super) fn solid_shape(&self) -> Option<Collider> {
        Some(self.placed(self.collider.as_ref()?, self.origin))
    }
    /// A shape of this entity moved so its starting point is at `at`. One bound to something
    /// that turns (a lift's cab on its pivot), or a brush a script turned (m4l1a's fallen
    /// braces, `rotateZdown`), is turned too; spinning props keep their shape unturned, as
    /// turning it every frame is too slow. A brush starts unturned, so its turn is all the
    /// script's; other unbound things keep their shape as it was made.
    fn placed(&self, shape: &Collider, at: Vec3) -> Collider {
        let turnable = self.bound.is_some() || self.model.is_some();
        if !turnable || self.spin != Vec3::ZERO || self.rotation.angle_between(Quat::IDENTITY) < 1e-4 {
            return shape.translated(at - self.start_origin);
        }
        let mut cache = self.turned.borrow_mut();
        if cache.as_ref().is_none_or(|(r, _)| r.angle_between(self.rotation) > 1e-5) {
            *cache = Some((self.rotation, shape.placed(self.start_origin, Vec3::ZERO, self.rotation)));
        }
        cache.as_ref().map(|(_, c)| c.translated(at)).unwrap()
    }
}

impl World {
    pub fn new(map: &Bsp) -> Self {
        let mut world = Self {
            nav: crate::arena::actors::nav::Nav::from_entities(&map.entities),
            player_health: 100.,
            letterbox: (0., 0., 0., 0.),
            model_bounds: std::sync::Arc::new(map.models.iter().map(|m| (m.min, m.max)).collect()),
            lights: super::lights::Lights::new(&map.light_groups.names),
            ..Default::default()
        };
        for (index, e) in map.entities.iter().enumerate() {
            world.add_map_entity(map, index, e);
        }
        world.player = world.add(Ent { name: "player".into(), class: "player".into(), solid: true, ..Default::default() });
        world.cam_object = world.add(Ent { name: "cam".into(), class: "cam".into(), ..Default::default() });
        // Scripts address the map itself as `$world`; the map entity has no target name.
        world.world_object = world.add(Ent { name: "world".into(), class: "worldspawn".into(), ..Default::default() });
        world
    }
    fn add_map_entity(&mut self, map: &Bsp, index: usize, e: &BTreeMap<String, String>) {
        let class = e.get("classname").cloned().unwrap_or_default();
        let origin = e.get("origin").and_then(|s| crate::bsp::vector(s)).unwrap_or(Vec3::ZERO);
        let model = e
            .get("model")
            .and_then(|m| m.strip_prefix('*'))
            .and_then(|m| m.parse::<usize>().ok())
            .filter(|&i| i < map.models.len());
        let trigger = class.starts_with("trigger_");
        let collider = model
            .filter(|_| !trigger && class != "func_door")
            .and_then(|i| Collider::model_and_patches(map, i).ok());
        let flag = |key: &str| e.get(key).and_then(|v| v.parse::<f32>().ok());
        let ent = Ent {
            name: e.get("targetname").map(|n| n.to_ascii_lowercase()).unwrap_or_default(),
            class: class.clone(),
            origin,
            // A script origin is a pivot the scripts turn things about (a lift cab's), so it
            // starts turned as the map's `angles` give it; other entities' are read elsewhere. Its
            // `angle` is only which way it goes forward (gamex86.dll 0x102dfd48): m2l0's fleet hangs
            // from origins with one, and flew backwards when that turned them.
            rotation: match e.get("angles").and_then(|s| crate::bsp::vector(s)) {
                Some(angles) if class == "script_origin" => turn(angles),
                _ => Quat::IDENTITY,
            },
            start_origin: origin,
            model,
            map_index: Some(index),
            // Flag 1 says `notsolid` to a script_object or script_model once it has spawned
            // (gamex86.dll 0x102de6c7, in the constructor both classes share).
            // A map's `notsolid` key is the command said on spawning (m3l1a's airlock clip,
            // made solid only once the team is inside).
            solid: !(matches!(class.as_str(), "script_object" | "script_model") && flag("spawnflags").is_some_and(|f| f as u32 & 1 != 0))
                && flag("notsolid").is_none_or(|v| v == 0.),
            // So is `hide` (a light panel shown only once its door unlocks).
            hidden: flag("hide").is_some_and(|v| v != 0.),
            triggerable: flag("nottriggerable").is_none_or(|v| v == 0.),
            view_mode: view_mode_of(e),
            volume: model.filter(|_| trigger).map(|i| (map.models[i].min, map.models[i].max)),
            thread: e.get("thread").cloned().unwrap_or_default(),
            target: e.get("target").map(|t| t.to_ascii_lowercase()).unwrap_or_default(),
            once: class == "trigger_once" || self.rules.classes.once.contains(&class.as_str()),
            // A hurt trigger's harm comes every 0.2 s without a `wait` (gamex86.dll `0x10313e9f`).
            delay: flag("wait").unwrap_or(if class == "trigger_hurt" { 0.2 } else { 0.5 }),
            keys: e.clone(),
            platform: model.and_then(|i| super::platforms::Platform::of(&class, e, origin, map.models[i].max - map.models[i].min)),
            move_time: 1.,
            collider,
            fov: 75.,
            ..Default::default()
        };
        self.add(ent);
    }
    fn add(&mut self, mut ent: Ent) -> usize {
        let id = self.ents.len();
        if ent.class == GRAVITY_POINT {
            ent.keys.entry(ACTIVE.into()).or_insert_with(|| "1".into());
        }
        if !ent.name.is_empty() {
            self.by_name.entry(ent.name.clone()).or_default().push(id);
        }
        self.ents.push(ent);
        id
    }
    /// Where a named entity stands, for checks that look at it.
    pub fn origin_of(&self, name: &str) -> Option<Vec3> {
        self.lookup(name).map(|id| self.ents[id].origin)
    }
    /// Whether a named trigger is switched on (`triggerable`), for a drive that waits for it.
    pub fn trigger_on(&self, name: &str) -> Option<bool> {
        self.lookup(name).map(|id| self.ents[id].triggerable)
    }
    fn lookup(&self, name: &str) -> Option<usize> {
        let key = name.trim_start_matches('$').to_ascii_lowercase();
        self.by_name.get(&key)?.iter().copied().find(|&i| !self.ents[i].removed)
    }
    pub(super) fn all_named(&self, name: &str) -> Vec<usize> {
        let key = name.trim_start_matches('$').to_ascii_lowercase();
        self.by_name
            .get(&key)
            .map(|list| list.iter().copied().filter(|&i| !self.ents[i].removed).collect())
            .unwrap_or_default()
    }

    /// Characters standing on something solid that moved go with it, as a lift carries whoever
    /// rides it. Walking characters follow the floor themselves; standing ones would be left
    /// in the air.
    fn carry_riders(&mut self, previous: &[Vec3]) {
        let before = self
            .ents
            .iter()
            .enumerate()
            .filter(|(id, e)| e.origin != previous[*id] && e.solid && !e.removed && !e.hidden && e.collider.is_some() && e.actor.is_none())
            .map(|(id, e)| (id, previous[id], e.rotation))
            .collect::<Vec<_>>();
        if before.is_empty() {
            return;
        }
        for rider in 0..self.ents.len() {
            let r = &self.ents[rider];
            if r.removed || r.bound.is_some() || r.motion.is_some() || !r.actor.as_ref().is_some_and(|a| a.rig.is_actor()) {
                continue;
            }
            let carried = self.carried_as(&before, r.origin, 12.);
            self.ents[rider].origin += carried;
        }
    }
    /// The call volume the player stands in that wants this character on board, if any
    /// (`PLAYER_IN_CALL_VOLUME`): one that names it, or names no one.
    pub fn call_volume_for(&self, who: usize) -> Option<usize> {
        let name = &self.ents.get(who)?.name;
        self.ents.iter().position(|e| {
            e.is_call_volume(self.rules.classes) && e.inside && e.triggerable && !e.removed && {
                let required = e.required();
                required.is_empty() || required.contains(name)
            }
        })
    }

    /// What the renderer needs, sorted by id: every inline model that is showing, and every
    /// placed model a script can reach. Doors add their own slide on top.
    pub fn transforms(&self, door_offset: &dyn Fn(usize) -> Vec3) -> Vec<(usize, Vec3, Quat)> {
        let mut out = Vec::new();
        for (index, e) in self.ents.iter().enumerate() {
            let Some(id) = self.render_id(index) else { continue };
            // A character's vertices are in its own space, so this is where it stands.
            if e.actor.is_some() {
                out.push((id, e.origin, e.rotation));
                continue;
            }
            let slide = e.model.map_or(Vec3::ZERO, door_offset);
            out.push((id, e.origin - e.rotation * e.start_origin + slide, e.rotation));
        }
        out.sort_by_key(|t| t.0);
        out
    }
    /// Where the sky is seen from, if a script has chosen a sky camera, and the renderer's id for
    /// what the camera entity itself draws: its marker brush is not part of the sky.
    pub fn sky_view(&self) -> Option<(Vec3, Option<usize>)> {
        // A `script_skyorigin` is the sky camera until a script chooses another.
        let id = self.sky_origin.or_else(|| self.ents.iter().position(|e| e.class == "script_skyorigin"))?;
        let e = self.ents.get(id).filter(|e| !e.removed)?;
        let drawn = e.model.or_else(|| e.map_index.map(|index| PLACED_BASE + index));
        Some((e.origin, drawn))
    }
    /// What each `portal_surface` (a viewscreen) shows: its place, and the place and direction of the
    /// `portal_camera` it targets now. A camera looks at its own target, or else along its angles.
    pub fn portal_links(&self) -> Vec<(Vec3, Vec3, Vec3)> {
        let named = |name: &str, camera: bool| self.ents.iter().find(|e| !e.removed && !name.is_empty() && e.name.eq_ignore_ascii_case(name) && (!camera || e.class == "portal_camera"));
        let link = |e: &Ent| {
            let camera = named(&e.target, true)?;
            let aim = named(&camera.target, false).map(|t| t.origin - camera.origin).and_then(Vec3::try_normalize);
            // A direction can lack its last figure (m8l2a's is `0 90.180`).
            let angles = camera.key("angles").map(|a| a.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>());
            let along = match angles.as_deref() {
                Some([pitch, yaw]) => Quat::from_rotation_z(yaw.to_radians()) * Quat::from_rotation_y(pitch.to_radians()) * Vec3::X,
                _ => camera.rotation * Vec3::X,
            };
            Some((e.start_origin, camera.origin, aim.unwrap_or(along)))
        };
        self.ents.iter().filter(|e| e.class == "portal_surface").filter_map(link).collect()
    }
    /// The view mode showing: night vision, or else the tricorder's.
    pub fn shown_view_mode(&self) -> &str {
        match self.rules.clips.night_vision {
            Some(mode) if self.night_vision => mode,
            _ => &self.view_mode,
        }
    }
    /// The view mode showing draws the world at full brightness.
    pub fn full_bright(&self) -> bool {
        self.view_mode_defs.get(self.shown_view_mode()).is_some_and(|d| d.full_bright)
    }
    /// The night vision action. Night vision and a tricorder mode don't show together.
    pub fn toggle_night_vision(&mut self) {
        self.night_vision = !self.night_vision;
        if self.night_vision {
            self.view_mode.clear();
        }
    }
    /// The renderer's id for what an entity draws, if it is showing.
    pub(super) fn render_id(&self, index: usize) -> Option<usize> {
        let e = &self.ents[index];
        if e.hidden || e.removed || e.class.starts_with("trigger_") || e.alpha.is_some_and(|a| a < 0.05) {
            return None;
        }
        // Shown only in its view mode, unless the mode's definition shows it outside too.
        if e.view_mode.as_ref().is_some_and(|m| m.as_str() != self.shown_view_mode() && !self.view_mode_defs.get(m).is_some_and(|d| d.shown_outside)) {
            return None;
        }
        if e.actor.is_some() {
            return Some(PLACED_BASE + index);
        }
        match (e.model, e.map_index) {
            (Some(model), _) => Some(model),
            (None, None) if e.prop => Some(PLACED_BASE + index),
            (None, Some(index)) if !e.name.is_empty() || e.pickup.is_some() => Some(PLACED_BASE + index),
            _ => None,
        }
    }
    /// Transporter beams under way: the character's renderer id, where it stands, the beam's
    /// shader and how strong it is now (rising and falling over the effect).
    pub fn beams(&self) -> Vec<(usize, Vec3, Quat, String, f32)> {
        let mut out = Vec::new();
        for (index, e) in self.ents.iter().enumerate() {
            let Some(beam) = &e.beam else { continue };
            let t = beam.strength(self.time);
            if e.actor.is_none() || e.removed || t <= 0. {
                continue;
            }
            out.push((PLACED_BASE + index, e.origin, e.rotation, beam.shader.clone(), t));
        }
        out
    }
    /// What is showing but not fully opaque, sorted by renderer id, with its opacity. A
    /// character's weapon fades with it.
    pub fn fades(&self) -> Vec<(usize, f32)> {
        let mut out = Vec::new();
        for (index, e) in self.ents.iter().enumerate() {
            let Some(alpha) = e.alpha.filter(|a| *a < 1.) else { continue };
            if let Some(id) = self.render_id(index) {
                out.push((id, alpha));
            }
            if let Some(held) = e.actor.as_ref().and_then(|a| a.carried) {
                if let Some(id) = self.render_id(held) {
                    out.push((id, alpha));
                }
            }
        }
        out.sort_by_key(|t| t.0);
        out.dedup_by_key(|t| t.0);
        out
    }
    /// Everything solid and showing, as it stands now, doors excepted.
    /// What a push trigger (`trigger_push`, `trigger_pushany`) does to a body with its feet at
    /// `at`, `height` tall, standing in it. One with a `target` throws it there: in an arc that
    /// tops out at the target when the target is higher (as Quake 3's jump pads do), else
    /// straight at it. One without blows it the way its `angles` (or `angle`) face. Both at
    /// the trigger's `speed`, 1000 without one (assumed). `who` is the kind of body
    /// (`PLAYERS` or `CHARACTERS`): some push only characters, others all but them.
    pub fn push_at(&self, at: Vec3, height: f32, who: u32) -> Option<Push> {
        self.ents.iter().find_map(|e| {
            if e.removed || !e.triggerable || !(e.class == "trigger_push" || self.rules.classes.push_any.contains(&e.class.as_str())) || e.answers_to(self.rules.classes) & who == 0 {
                return None;
            }
            let (min, max) = e.volume?;
            let shift = e.origin - e.start_origin;
            let (min, max) = (min + shift, max + shift);
            // Any part of the body will do, as for other triggers: m5l1b's bugs drop onto ledges with
            // only their edge over the trigger that blows them off.
            let half = if who & PLAYERS != 0 { crate::games::active().half_width } else { 15. };
            let side = Vec3::new(half, half, 0.);
            if (at + side + Vec3::Z * height).cmplt(min).any() || (at - side).cmpgt(max).any() {
                return None;
            }
            let speed = e.key("speed").and_then(|s| s.trim().parse::<f32>().ok()).filter(|s| *s > 0.).unwrap_or(1000.);
            if let Some(target) = e.key("target").filter(|t| !t.is_empty()).and_then(|t| self.lookup(t)) {
                let goal = self.ents[target].origin;
                let rise = goal.z - at.z;
                let gravity = self.gravity.filter(|g| *g > 0.).unwrap_or(crate::movement::GRAVITY);
                if rise > 1. && e.key("speed").is_none() {
                    let time = (rise / (0.5 * gravity)).sqrt();
                    let flat = (goal - at).truncate();
                    return Some(Push::Throw((flat / time).extend(time * gravity)));
                }
                return Some(Push::Throw((goal - at).normalize_or_zero() * speed));
            }
            let (pitch, yaw) = match (e.key("angles").and_then(crate::bsp::vector), e.key("angle").and_then(|a| a.trim().parse::<f32>().ok())) {
                (Some(a), _) => (a.x, a.y),
                (None, Some(yaw)) => (0., yaw),
                _ => (0., 0.),
            };
            let (pitch, yaw) = (pitch.to_radians(), yaw.to_radians());
            Some(Push::Blow(vec3(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), -pitch.sin()) * speed))
        })
    }

    /// A point of a gravity path and those it leads to.
    fn gravity_chain(&self, head: usize) -> Vec<usize> {
        let mut chain = vec![head];
        while let Some(next) = self.ents[chain[chain.len() - 1]].key("target").filter(|t| !t.is_empty()).and_then(|t| self.lookup(t)) {
            if self.ents[next].class != GRAVITY_POINT || chain.contains(&next) {
                break;
            }
            chain.push(next);
        }
        chain
    }
    /// The gravity paths as they stand: air rushing out of a torn hull (m6-deck8), a great fan's
    /// draught (m7l1b). They pull the player alone (gamex86.dll `0x10298f08`).
    pub fn gravity_paths(&self, wet: impl Fn(Vec3) -> bool) -> Vec<crate::traversal::current::Path> {
        use crate::traversal::current::{Node, Path};
        let number = |id: usize, key: &str, default: f32| self.ents[id].key(key).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(default);
        let heads = (0..self.ents.len()).filter(|&id| self.ents[id].class == GRAVITY_POINT && !self.ents[id].removed);
        heads
            .filter(|&id| number(id, "spawnflags", 0.) as u32 & 1 != 0)
            .map(|head| Path {
                oppose: number(head, "spawnflags", 0.) as u32 & 2 != 0,
                water: wet(self.ents[head].origin),
                nodes: self
                    .gravity_chain(head)
                    .into_iter()
                    .map(|id| Node {
                        position: self.ents[id].origin,
                        speed: number(id, "speed", 100.),
                        radius: number(id, "radius", 256.),
                        maxspeed: number(id, "maxspeed", 200.),
                        active: number(id, ACTIVE, 0.) != 0.,
                    })
                    .collect(),
            })
            .collect()
    }

    /// A brush that breaks: it is gone, solid no more, and its `doexplosion` effect plays at
    /// its middle. Its debris, `dmg` and earthquake aren't done.
    pub(super) fn break_apart(&mut self, id: usize) {
        let e = &self.ents[id];
        if let Some(effect) = e.key("doexplosion").filter(|f| !f.is_empty()) {
            let middle = e.model.and_then(|m| self.model_bounds.get(m)).map_or(Vec3::ZERO, |(lo, hi)| (*lo + *hi) * 0.5);
            // A brush model's bounds are about its origin (none: the world's).
            let at = e.origin + middle;
            self.bursts.push((effect.replace('\\', "/"), at));
        }
        self.ents[id].removed = true;
        self.collision_dirty = true;
    }

    /// The door a brush model belongs to. How it slides is `Movers`' business; whether it is
    /// still there and solid is a script's (m11l1a's barricade is shot away, doors and all).
    pub fn door(&self, model: usize) -> Option<&Ent> {
        self.ents.iter().find(|e| e.class == "func_door" && e.model == Some(model))
    }
    pub fn colliders(&self) -> Vec<Collider> {
        self.solid_shapes(|_| true)
    }
    /// The solid things that never move by themselves, only break.
    pub fn obstacles(&self) -> Vec<Collider> {
        self.solid_shapes(|e| e.breaks_when_fired(self.rules.classes))
    }
    fn solid_shapes(&self, wanted: impl Fn(&Ent) -> bool) -> Vec<Collider> {
        self.ents
            .iter()
            .filter(|e| wanted(e))
            .filter(|e| e.solid && !e.hidden && !e.removed && e.alpha.is_none_or(|a| a >= 0.05))
            .filter_map(|e| {
                e.solid_shape()
            })
            .collect()
    }
    /// Whether a character hasn't moved since the level began, and began on top of a script's brush.
    /// The original looks for the ground under a character only when it has none, and one at rest
    /// keeps what it has (gamex86.dll `0x10211130`), so m11l1a's snipers stay up on towers that spawn
    /// flag 1 makes `notsolid`. That they get their footing before the towers lose their solidity is
    /// inferred from the map.
    pub fn held_since_the_start(&self, id: usize) -> bool {
        let at = self.ents[id].origin;
        at.distance_squared(self.ents[id].start_origin) < 1.
            && self.ents.iter().filter(|e| e.class == "script_object" && !e.removed).any(|e| {
                let (from, to) = (at + Vec3::Z * 20., at - Vec3::Z * 8.);
                e.collider.as_ref().is_some_and(|c| c.trace(from, to, vec3(15., 15., 1.)).fraction < 1.)
            })
    }
    /// For drives: whether a player standing there would be in a `trigger_hurt` that is on now.
    pub fn harmful_at(&self, feet: Vec3) -> bool {
        let height = crate::games::active().body;
        self.ents.iter().filter(|e| e.class == "trigger_hurt" && !e.removed && e.triggerable && e.answers_to(self.rules.classes) & PLAYERS != 0).any(|e| {
            let Some((min, max)) = e.volume else { return false };
            let at = feet - (e.origin - e.start_origin);
            at.x + 15. >= min.x && at.x - 15. <= max.x && at.y + 15. >= min.y && at.y - 15. <= max.y && at.z + height >= min.z && at.z <= max.z
        })
    }

    /// The solid entities that take up any of these points, by class, name and model.
    pub fn solid_at(&self, points: &[Vec3]) -> Vec<String> {
        self.ents
            .iter()
            .filter(|e| e.solid && !e.hidden && !e.removed && e.alpha.is_none_or(|a| a >= 0.05))
            .filter(|e| e.collider.as_ref().is_some_and(|c| {
                let c = e.placed(c, e.origin);
                points.iter().any(|p| c.contains(*p))
            }))
            .map(|e| format!("{} {} (model {:?})", e.class, e.name, e.model))
            .collect()
    }

    /// Where each solid moving thing is now, to see afterwards which moved under the player.
    pub fn solid_places(&self) -> Vec<(usize, Vec3, Quat)> {
        self.ents.iter().enumerate().filter(|(_, e)| e.solid && !e.removed && !e.hidden && e.collider.is_some()).map(|(i, e)| (i, e.origin, e.rotation)).collect()
    }
    /// How far the thing the player stands on moved since `before`: lifts and platforms carry
    /// whoever is on top. Standing means solid just under the feet before it moved, or solid that
    /// has risen into them since. Its real shape is tested, not its box: a lift is often a cage.
    pub fn carried(&self, before: &[(usize, Vec3, Quat)], feet: Vec3) -> Vec3 {
        self.carried_as(before, feet, crate::games::active().half_width - 3.)
    }
    /// The same for a body whose base reaches `out` to each side.
    fn carried_as(&self, before: &[(usize, Vec3, Quat)], feet: Vec3, out: f32) -> Vec3 {
        // The centre of the feet and four points round them, as a body stands on its whole base.
        let base = [vec2(0., 0.), vec2(out, 0.), vec2(-out, 0.), vec2(0., out), vec2(0., -out)];
        for &(id, was, faced) in before {
            let Some(e) = self.ents.get(id) else { continue };
            // One that tips takes them round with it, and its slope meets them at an edge.
            if e.platform.is_some() && e.rotation != faced && e.solid && !e.removed {
                let Some(shape) = e.collider.as_ref() else { continue };
                if !super::platforms::rests_on(&shape.placed(e.start_origin, was, faced), feet) {
                    continue;
                }
                let now = e.placed(shape, e.origin);
                let mut lift = super::platforms::taken(e, (was, faced), feet);
                for _ in 0..80 {
                    if !super::platforms::under(&now, feet + lift) {
                        break;
                    }
                    lift.z += 0.1;
                }
                return lift;
            }
            let moved = e.origin - was;
            if moved.length_squared() < 1e-6 || e.removed || !e.solid {
                continue;
            }
            let Some(shape) = e.collider.as_ref() else { continue };
            let then = e.placed(shape, was);
            let now = e.placed(shape, e.origin);
            let at = |c: &crate::collision::Collider, dz: f32| base.iter().any(|o| c.contains(feet + o.extend(dz)));
            // Standing on it: its top anywhere up to RIDE_GAP below the feet. Characters a script
            // places stand a little over the floor (m1l1a's lift scene warps Chang and Munro to
            // nodes 2 units up, and with their AI off they don't fall), so a probe at one depth
            // lands on the top face itself, and rounding as the lift moves left them behind.
            let standing = (1..=RIDE_GAP as i32).any(|d| at(&then, -(d as f32)));
            if !(standing || at(&now, 0.5)) {
                continue;
            }
            // Ride along, then come up out of anything that rose faster than that.
            let mut lift = moved;
            let mut steps = 0;
            while steps < 64 && base.iter().any(|o| now.contains(feet + lift + o.extend(0.5))) {
                lift.z += 1.;
                steps += 1;
            }
            return lift;
        }
        Vec3::ZERO
    }
    /// Whether a curve of something that moved since `before` has come face first into a body at
    /// `feet`. Other curves let it walk out of them (`collision::World::held_at`).
    pub fn curve_moved_into(&self, before: &[(usize, Vec3, Quat)], feet: Vec3, height: f32) -> bool {
        before.iter().any(|&(id, was, _)| {
            let Some(e) = self.ents.get(id).filter(|e| !e.removed && e.solid) else { return false };
            let moved = e.origin - was;
            moved.length_squared() > 1e-6 && e.collider.as_ref().is_some_and(|c| e.placed(c, e.origin).curve_moved_into(feet, height, moved))
        })
    }
    /// Where a body at `feet` that something solid has moved into, or turned solid around, is pushed
    /// to: out of it the shortest way there is `room`. Without this it would be stuck there for good.
    pub fn pushed_out(&self, feet: Vec3, room: impl Fn(Vec3) -> bool) -> Option<Vec3> {
        let ways = self.colliders().into_iter().filter_map(|c| c.separate_body(feet, PUSH_OUT));
        ways.filter(|to| *to != feet && room(*to)).min_by(|a, b| a.distance(feet).total_cmp(&b.distance(feet)))
    }
    /// The point a scripted projectile is sent at: a body's middle, or a thing's origin (assumed;
    /// the DLL's field at `+0xf4` could be either).
    pub(super) fn middle_of(&self, id: usize) -> Vec3 {
        let e = &self.ents[id];
        if id == self.player || e.actor.as_ref().is_some_and(|a| a.rig.is_actor()) { e.origin + Vec3::Z * 48. } else { e.origin }
    }
    /// Everyone in the same group as `id` (`setgroupid`, `groupnumber`), itself included; just
    /// itself when it has no group.
    pub(super) fn group_of(&self, id: usize) -> Vec<usize> {
        let Some(group) = self.ents[id].key("setgroupid").filter(|g| !g.is_empty()) else { return vec![id] };
        self.ents.iter().enumerate().filter(|(_, e)| !e.removed && e.key("setgroupid") == Some(group)).map(|(i, _)| i).collect()
    }
    /// A character's part by name (`attachactor`): the Klingon boss rig's `left_arm`.
    pub(super) fn part_of(&self, whole: usize, name: &str) -> Option<usize> {
        self.ents.iter().position(|e| !e.removed && e.bound_bone.is_some() && e.bound.is_some_and(|(p, _)| p == whole) && e.name.eq_ignore_ascii_case(name))
    }
    /// Whether two are one body, as a character and a part hanging from it, or two of its parts:
    /// what one fires passes the other by.
    pub(super) fn one_body(&self, a: usize, b: usize) -> bool {
        let whole = |id: usize| self.ents.get(id).filter(|e| e.bound_bone.is_some()).and_then(|e| e.bound).map_or(id, |(p, _)| p);
        whole(a) == whole(b)
    }
    /// A character has just died: its own death thread runs (`killthread`), and when it was the
    /// last of its group alive (`setgroupid`), the group's (`groupdeaththread`).
    pub fn died(&mut self, id: usize) {
        self.tell_others_of_death(id);
        let thread = self.ents[id].key("killthread").unwrap_or_default().to_owned();
        self.start_thread(&thread, Some(id));
        let Some(group) = self.ents[id].key("setgroupid").map(str::to_owned).filter(|g| !g.is_empty()) else { return };
        let members = self.ents.iter().filter(|e| e.key("setgroupid") == Some(group.as_str()) && e.actor.is_some()).collect::<Vec<_>>();
        if members.iter().any(|e| !e.removed && e.actor.as_ref().is_some_and(|a| a.health > 0.)) {
            return;
        }
        // Told to the group by a script, or else given to a member by its spawner.
        let given = || members.iter().rev().find_map(|e| e.key("groupdeaththread").filter(|t| !t.is_empty())).map(str::to_owned);
        let thread = self.group_threads.get(&group).cloned().or_else(given).unwrap_or_default();
        self.start_thread(&thread, Some(id));
    }
    /// `notifyothersatdeath`: a character dying with that flag tells every other living character
    /// of its kind (the same definition `name`), whose `OTHER_DIED` then holds (gamex86.dll
    /// `0x100e7968`, called from the death handler `0x100d6f2e`). Matching on the definition's
    /// `name` rather than `actortype` is read from the data (the Attrexians that set the flag are
    /// all `actortype "Friend"` but share one `name`), not from the DLL.
    fn tell_others_of_death(&mut self, id: usize) {
        let Some(dead) = &self.ents[id].actor else { return };
        if !dead.flag("notifyothersatdeath") || dead.type_name.is_empty() {
            return;
        }
        let kind = dead.type_name.clone();
        for (other, e) in self.ents.iter_mut().enumerate() {
            if other == id || e.removed {
                continue;
            }
            let Some(actor) = e.actor.as_mut().filter(|a| a.health > 0. && a.type_name == kind) else { continue };
            if let Some(brain) = actor.brain.as_mut() {
                brain.other_died = true;
            }
        }
    }
    /// The player arriving: at the `info_player_start` named `spot` when there is one, otherwise
    /// at the map's default start (the one with no name, as `Bsp::spawn` picks). The start's own
    /// `thread` runs, as the game runs it when the player appears there. Gives the eye position
    /// and facing, or nothing when the map has no start.
    pub fn arrive(&mut self, spot: &str) -> Option<(Vec3, f32)> {
        let spot = spot.trim().to_ascii_lowercase();
        let starts = self.ents.iter().enumerate().filter(|(_, e)| e.class == "info_player_start").collect::<Vec<_>>();
        let (id, e) = starts
            .iter()
            .find(|(_, e)| !spot.is_empty() && e.name == spot)
            .or_else(|| starts.iter().min_by_key(|(_, e)| e.keys.get("targetname").map(String::as_str).unwrap_or("")))
            .copied()?;
        let yaw = e.keys.get("angle").and_then(|a| a.parse::<f32>().ok()).filter(|a| a.is_finite()).unwrap_or(0.).to_radians();
        let (eye, thread) = (e.origin + Vec3::Z * 48., e.thread.clone());
        self.start_thread(&thread, Some(id));
        Some((eye, yaw))
    }
    /// Run a thread from the next script step, as a player start's thread is.
    pub fn start_thread_public(&mut self, name: &str, current: Option<usize>) {
        self.start_thread(name, current);
    }
    pub(super) fn start_thread(&mut self, name: &str, current: Option<usize>) {
        if !name.is_empty() {
            self.start_threads.push((name.to_owned(), current));
        }
    }
    /// The use trigger a press works, as the box it fills now: of those the player can reach, the one
    /// looked at, or else the nearest to that. Others set in the same place answer with it, but not
    /// the ones round about: m3l2's bridge door has a button on either side, within reach at once,
    /// and both together would open and shut it.
    fn switch_faced(&self, feet: Vec3) -> Option<(Vec3, Vec3)> {
        let sizes = crate::games::active();
        let eye = feet + Vec3::Z * sizes.eye;
        let facing = self.arsenal.forward.normalize_or_zero();
        let ahead = eye + facing * (SWITCH_REACH - sizes.half_width);
        let aim = |(lo, hi): (Vec3, Vec3)| {
            if let Some(far) = super::arsenal::ray_box(eye, facing, lo, hi).filter(|_| facing != Vec3::ZERO) {
                return 2. + 1. / (1. + far);
            }
            let at = eye.clamp(lo, hi) - eye;
            // Through its middle or its nearest side, whichever is the nearer to the line of sight.
            let middle = (lo + hi) * 0.5 - eye;
            if at == Vec3::ZERO { 1. } else { at.normalize().dot(facing).max(middle.normalize_or_zero().dot(facing)) }
        };
        self.ents
            .iter()
            .filter(|e| self.rules.classes.used.contains(&e.class.as_str()) && !e.removed && e.triggerable && self.time >= e.next_fire && e.answers_to(self.rules.classes) & PLAYERS != 0)
            .filter_map(|e| e.volume.map(|(lo, hi)| (lo + e.origin - e.start_origin, hi + e.origin - e.start_origin)))
            .filter(|(lo, hi)| {
                let r = vec3(SWITCH_REACH, SWITCH_REACH, 0.);
                let beside = (feet + r + Vec3::Z * sizes.body).cmpge(*lo).all() && (feet - r).cmple(*hi).all();
                beside || facing != Vec3::ZERO && (ahead + SWITCH_AROUND).cmpge(*lo).all() && (ahead - SWITCH_AROUND).cmple(*hi).all()
            })
            .max_by(|a, b| aim(*a).total_cmp(&aim(*b)))
    }
    /// A trigger going off, or a script firing an entity: run its thread and fire its targets.
    pub fn fire(&mut self, id: usize) {
        let Some(e) = self.ents.get(id) else { return };
        // A chain of targets that comes back round to something already firing stops there:
        // some maps have entities that target their own name, directly or through others.
        if e.removed || !e.triggerable || self.firing.contains(&id) {
            return;
        }
        self.firing.push(id);
        self.fire_one(id);
        self.firing.pop();
    }
    fn fire_one(&mut self, id: usize) {
        let e = &self.ents[id];
        let thread = e.thread.clone();
        let target = e.target.clone();
        let class = e.class.clone();
        let once = e.once;
        // ARENAVM_TRACE_FIRES: print each trigger, door or relay as it goes off, and what set it off.
        if std::env::var_os("ARENAVM_TRACE_FIRES").is_some() {
            let by = self.firing.iter().rev().nth(1).map_or(String::new(), |&f| format!(" by #{f} {}", self.ents[f].class));
            println!("fires {:.2} #{id} {class} '{}' target {target:?}{by}", self.time, e.name);
        }
        // A level change can name where the player arrives: `map$spot`, or the `spawnspot` key.
        let spot = e.keys.get("spawnspot").filter(|s| !s.is_empty());
        let next = e.keys.get("map").filter(|m| !m.is_empty()).map(|m| match spot {
            Some(spot) if !m.contains('$') => format!("{m}${spot}"),
            _ => m.clone(),
        });
        self.start_thread(&thread, Some(id));
        if class == "trigger_changelevel" {
            self.next_level = next;
        }
        if self.rules.classes.secrets.contains(&class.as_str()) {
            self.secret_areas += 1;
        }
        if class == "func_spawn" || self.rules.classes.spawn_unseen.contains(&class.as_str()) {
            self.spawn_requests.push(id);
        }
        if class == "func_earthquake" {
            self.fire_quake(id);
        }
        if self.ents[id].breaks_when_fired(self.rules.classes) {
            self.break_apart(id);
        }
        if let Some(explosive) = self.ents[id].explosive.clone() {
            self.blow_up(id, &explosive);
        }
        if class == "func_door" {
            // A door's leaves share its name and open together, as linked doors do, unless the
            // fired one has spawnflag 4 (assumed: Quake's "don't link"). m3l2's turbolift door is
            // opened by `triggerentity` on one leaf.
            let flags = self.ents[id].key("spawnflags").and_then(|f| f.trim().parse::<u32>().ok()).unwrap_or(0);
            let name = self.ents[id].name.clone();
            let leaves = if flags & 4 == 0 && !name.is_empty() {
                self.all_named(&name).into_iter().filter(|&o| self.ents[o].class == "func_door").collect::<Vec<_>>()
            } else {
                vec![id]
            };
            for leaf in leaves {
                if let Some(model) = self.ents[leaf].model {
                    self.events.push(Event::FireDoor(model));
                }
            }
        }
        if once {
            self.ents[id].removed = true;
        }
        // A spawner's `target` is for the one it makes (a flight path, as a rule): firing it only
        // spawns (gamex86.dll: "activate" on these classes goes to `DoSpawn` alone, which fires
        // nothing). m11l3a chains spawners to one another and counts on just the first going off.
        let spawner = self.ents[id].class == "func_spawn" || self.rules.classes.spawn_unseen.contains(&self.ents[id].class.as_str());
        if !target.is_empty() && !spawner {
            for other in self.all_named(&target) {
                self.fire(other);
            }
        }
        // `killtarget` removes what it names.
        if let Some(kill) = self.ents[id].key("killtarget").map(str::to_owned).filter(|k| !k.is_empty()) {
            for other in self.all_named(&kill) {
                self.ents[other].removed = true;
                self.collision_dirty = true;
            }
        }
    }

    /// A ladder the body is against, if any.
    pub fn on_ladder(&self, feet: Vec3, height: f32) -> bool {
        let center = feet + Vec3::Z * height * 0.5;
        // A little beyond the body: its rungs may stand out in front of the trigger.
        let near = crate::games::active().half_width + 5.;
        self.ents.iter().any(|e| {
            self.rules.classes.ladders.contains(&e.class.as_str())
                && !e.removed
                && e.volume.is_some_and(|(min, max)| {
                    center.x >= min.x - near && center.x <= max.x + near && center.y >= min.y - near && center.y <= max.y + near && feet.z <= max.z && feet.z + height >= min.z
                })
        })
    }
    /// The player changing weapon, by the next or previous key (`by`) or a slot: not while in a
    /// vehicle that keeps the player to its weapon.
    pub fn player_switch_weapon(&mut self, by: i32, slot: Option<usize>) {
        if self.vehicle.as_ref().is_some_and(|v| v.no_inventory) {
            return;
        }
        match slot {
            Some(slot) if slot < self.arsenal.weapons.len() => self.arsenal.choose(slot),
            Some(_) => {}
            None => self.arsenal.cycle(by),
        }
    }
    /// Get out of the vehicle the player is in: its weapon is put back and the one held before
    /// taken up again.
    pub fn leave_vehicle(&mut self) {
        let Some(vehicle) = self.vehicle.take() else { return };
        if let Some(name) = &vehicle.given {
            self.arsenal.weapons.retain(|w| &w.name != name);
        }
        let back = vehicle.held_before.and_then(|h| self.arsenal.weapons.iter().position(|w| w.name == h));
        self.arsenal.current = back.or((!self.arsenal.weapons.is_empty()).then_some(0));
    }
    /// The state of play as text, for the developer overlay (short) and the debug dump (full):
    /// enough to tell where a level's story is and what it waits for.
    pub fn report(&self, feet: Vec3, full: bool) -> Vec<String> {
        let mut out = Vec::new();
        let near = |at: Vec3| at.distance(feet);
        out.push(format!(
            "time {:.1}  frozen {}  cinematic {}  letterbox {:.2}  fade {}  camera {}",
            self.time,
            self.frozen,
            self.cinematic,
            self.letterbox(),
            self.fade().map_or("none".to_owned(), |(a, _)| format!("{a:.2}")),
            self.active_camera.and_then(|c| self.ents.get(c)).map_or("player".to_owned(), |e| e.name.clone()),
        ));
        let arsenal = &self.arsenal;
        let weapon = arsenal.weapon().map_or("none".to_owned(), |w| {
            let pool = arsenal.ammo.get(&w.modes[0].ammo).copied().unwrap_or(0);
            format!("{} (clip {}, {} {})", w.name, arsenal.loaded(), w.modes[0].ammo, pool)
        });
        out.push(format!("health {:.0}  armor {:.0}  weapon {}  of {}", self.player_health, arsenal.armor, weapon, arsenal.weapons.len()));
        if let Some(g) = self.gravity {
            out.push(format!("gravity {g:.0} (set by the level)"));
        }
        if let Some(v) = &self.vehicle {
            let name = self.ents.get(v.ent).map_or("?", |e| e.name.as_str());
            out.push(format!("in vehicle {name}{}, weapon {}", if v.locked { " (locked)" } else { "" }, v.given.as_deref().unwrap_or("none")));
        }
        if let Some((text, until)) = &self.centerprint {
            if *until > self.time {
                out.push(format!("centerprint: {text}"));
            }
        }
        if !self.shown_view_mode().is_empty() {
            out.push(format!("view mode: {}", self.shown_view_mode()));
        }
        if let Some(next) = &self.next_level {
            out.push(format!("next level: {next}"));
        }
        if self.mission_failed {
            out.push("mission failed".to_owned());
        }
        if let Some((id, held)) = self.puzzle {
            out.push(format!("puzzle: {} held {held:.1} s", self.ents.get(id).map_or("?", |e| e.name.as_str())));
        }
        out.push("objectives:".to_owned());
        for o in &self.objectives.list {
            let state = if o.failed { "failed" } else if o.complete { "done" } else if o.shown { "shown" } else { "hidden" };
            if full || o.shown {
                out.push(format!("  {:<28} {state}", o.name));
            }
        }
        if full || !self.level_vars.is_empty() {
            out.push(format!("level variables: {}", self.level_vars.len()));
            for (name, value) in self.level_vars.iter().take(if full { usize::MAX } else { 8 }) {
                out.push(format!("  {name} = {value:?}"));
            }
        }
        if full || !self.game_vars.is_empty() {
            out.push(format!("game variables: {}", self.game_vars.len()));
            for (name, value) in self.game_vars.iter().take(if full { usize::MAX } else { 8 }) {
                out.push(format!("  {name} = {value:?}"));
            }
        }
        let reach = if full { f32::INFINITY } else { 600. };
        let mut triggers = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && e.volume.is_some() && e.class.starts_with("trigger"))
            .map(|(id, e)| {
                let (min, max) = e.volume.unwrap();
                (near((min + max) * 0.5 + e.origin - e.start_origin), id, e)
            })
            .filter(|(d, _, _)| *d <= reach)
            .collect::<Vec<_>>();
        triggers.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.push(format!("triggers{}:", if full { "" } else { " within 600" }));
        for (d, id, e) in triggers.iter().take(if full { usize::MAX } else { 6 }) {
            let required = e.required();
            out.push(format!(
                "  #{id} {} {} thread {} {} {:.0} away{}",
                e.class,
                if e.name.is_empty() { "-" } else { &e.name },
                if e.thread.is_empty() { "-" } else { &e.thread },
                if e.triggerable { "armed" } else { "off" },
                d,
                if e.is_call_volume(self.rules.classes) && !required.is_empty() { format!(", needs {}", required.join(" ")) } else { String::new() }
            ));
        }
        let reach = if full { f32::INFINITY } else { 1500. };
        let mut actors = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && e.actor.is_some() && near(e.origin) <= reach)
            .collect::<Vec<_>>();
        actors.sort_by(|a, b| near(a.1.origin).total_cmp(&near(b.1.origin)));
        out.push(format!("characters{}:", if full { "" } else { " within 1500" }));
        for (id, e) in actors.iter().take(if full { usize::MAX } else { 6 }) {
            let a = e.actor.as_ref().unwrap();
            let state = a.brain.as_ref().map_or(String::new(), |b| {
                let name = |l: &Option<super::brain::Layer>| l.as_ref().and_then(|l| l.map.states.get(l.state)).map_or("-".to_owned(), |s| s.name.clone());
                format!(" state {}/{}", name(&b.master), name(&b.package))
            });
            out.push(format!(
                "  #{id} {} ({}) clip {} health {:.0}{}{}{} {:.0} away at {:.0} {:.0} {:.0}, mesh z {:.0} to {:.0}",
                if e.name.is_empty() { "-" } else { &e.name },
                e.class,
                a.body.as_ref().map_or("-", |t| t.name.as_str()),
                a.health,
                if e.hidden { " hidden" } else { "" },
                if a.ai { " ai" } else { "" },
                state,
                near(e.origin),
                e.origin.x,
                e.origin.y,
                e.origin.z,
                a.live.iter().map(|l| l.borrow().min.z).fold(f32::INFINITY, f32::min),
                a.live.iter().map(|l| l.borrow().max.z).fold(f32::NEG_INFINITY, f32::max)
            ));
        }
        if full {
            out.push(format!("commands not implemented: {}", self.unknown.len()));
            for (name, count) in &self.unknown {
                out.push(format!("  {name} x{count}"));
            }
            out.push(format!("commands aimed at absent entities: {}", self.missing_targets));
        }
        out
    }
    /// Volumes the player can walk into: for checks that want to go everywhere.
    pub fn trigger_spots(&self) -> Vec<(usize, Vec3, String)> {
        self.ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && e.triggerable && e.volume.is_some() && !e.triggers_on_death())
            .filter(|(_, e)| matches!(e.class.as_str(), "trigger_once" | "trigger_multiple") || self.rules.classes.used.contains(&e.class.as_str()))
            .map(|(id, e)| {
                let (min, max) = e.volume.unwrap();
                let shift = e.origin - e.start_origin;
                (id, (min + max) * 0.5 + shift, e.thread.clone())
            })
            // Things a script hooked a use thread to, such as doors and consoles; not characters.
            .chain(self.ents.iter().enumerate().filter(|(_, e)| !e.on_use.is_empty() && !e.removed && !e.hidden_from_use() && e.volume.is_none() && e.actor.is_none()).map(|(id, e)| (id, e.origin, e.on_use.clone())))
            // Puzzles waiting to be solved, which a player holds Use or the tricorder to.
            .chain((0..self.ents.len()).filter(|&id| self.puzzle_open(id)).map(|id| {
                let e = &self.ents[id];
                (id, e.origin, e.key("puzzleobject_solvedthread").unwrap_or("puzzle").to_owned())
            }))
            .collect()
    }
    /// Level exits a player walks into (`trigger_changelevel` volumes), for the visit check.
    pub fn exit_spots(&self) -> Vec<(usize, Vec3, String)> {
        self.ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && e.triggerable && e.class == "trigger_changelevel")
            .filter_map(|(id, e)| e.volume.map(|(min, max)| (id, (min + max) * 0.5 + e.origin - e.start_origin, format!("exit to {}", e.key("map").unwrap_or("")))))
            .collect()
    }
    /// A puzzle is solved by holding its item to it for its time (`puzzleobject_timetouse`):
    /// holding Use near it, or aiming the tricorder at it and holding its scan (`scanned`, the
    /// puzzle in the scan's sights). Letting go cancels it. A puzzle that runs a minigame in the
    /// original is solved by holding on all the same unless `plays_puzzles`.
    pub fn tick_puzzle(&mut self, dt: f32, feet: Vec3, using: bool, held: bool, scanned: Option<usize>) {
        let body = feet + Vec3::Z * 28.;
        if self.puzzle.is_none() {
            let found = scanned.filter(|&id| self.puzzle_open(id)).or_else(|| {
                if !using {
                    return None;
                }
                (0..self.ents.len()).find(|&id| self.puzzle_open(id) && self.ents[id].origin.distance(body) < 128.)
            });
            if let Some(id) = found {
                let thread = self.ents[id].key("puzzleobject_itemusedthread").unwrap_or_default().to_owned();
                self.start_thread(&thread, Some(id));
                // One with no time to hold for is worked on its own screen, which its thread puts
                // up; the script then says how it went.
                if self.plays_puzzles && !thread.is_empty() && self.held_for(id).is_none() {
                    self.ents[id].keys.insert("puzzle_done".into(), "playing".into());
                    return;
                }
                self.puzzle = Some((id, 0.));
            }
        }
        let Some((id, mut progress)) = self.puzzle else { return };
        if !(held || scanned == Some(id)) {
            let thread = self.ents[id].key("puzzleobject_canceledthread").unwrap_or_default().to_owned();
            self.start_thread(&thread, Some(id));
            self.puzzle = None;
            return;
        }
        progress += dt;
        if progress >= self.puzzle_time(id) {
            let thread = self.ents[id].key("puzzleobject_solvedthread").unwrap_or_default().to_owned();
            self.ents[id].keys.insert("puzzle_done".into(), "1".into());
            self.puzzle = None;
            self.start_thread(&thread, Some(id));
        } else {
            self.puzzle = Some((id, progress));
        }
    }
    /// Who has the health bar, and how full it is, 0 to 1. Each character told to
    /// (`updatebosshealth`) fills it while its AI runs, or always if forced, with its health over
    /// `maxbosshealth` (gamex86.dll `0x100d6edb`). Assumed: an enemy's shows once it has someone
    /// to fight, and the bar goes when it is empty, as nothing in the game's files says when.
    pub fn boss(&self) -> Option<(String, f32)> {
        self.ents.iter().rev().filter(|e| !e.removed).find_map(|e| {
            let actor = e.actor.as_ref()?;
            if actor.boss_health <= 0. || actor.health <= 0. || !actor.flag("updatebosshealth") {
                return None;
            }
            let fights = !actor.actor_type.contains("enemy") || actor.brain.as_ref().is_some_and(|b| b.enemy.is_some());
            if !(actor.flag("forceupdatebosshealth") || actor.ai && fights) {
                return None;
            }
            let name = actor.rig.server.iter().rev().find(|(c, _)| c == "name").and_then(|(_, a)| a.first()).cloned();
            Some((name.unwrap_or_default(), (actor.health / actor.boss_health).min(1.)))
        })
    }
    /// A puzzle that is there, not yet solved, and has been told what item solves it.
    pub(super) fn puzzle_open(&self, id: usize) -> bool {
        let e = &self.ents[id];
        self.rules.classes.puzzles.contains(&e.class.as_str()) && !e.removed && !e.hidden && e.keys.get("puzzle_done").is_none_or(|d| d == "0")
            && e.key("puzzleobject_itemtouse").is_some_and(|i| !i.trim().is_empty())
    }
    /// A puzzle is up on its own screen, waiting for the player to work it.
    pub fn playing_puzzle(&self) -> bool {
        !self.huds.is_empty() && self.ents.iter().any(|e| !e.removed && e.keys.get("puzzle_done").is_some_and(|d| d == "playing"))
    }
    fn puzzle_time(&self, id: usize) -> f32 {
        self.held_for(id).unwrap_or(3.)
    }
    /// How long a puzzle has to be held to be solved, if holding is all it asks. `becomeModBarInSkill`
    /// makes that so up to a skill, for 2 seconds if it had no time (gamex86.dll `0x102d4b7c`):
    /// m7l1b's script puts up no screen on Easy.
    fn held_for(&self, id: usize) -> Option<f32> {
        let number = |key: &str| self.ents[id].key(key).and_then(|t| t.trim().parse::<f32>().ok());
        let easy = number("becomemodbarinskill").is_some_and(|s| self.skill <= s);
        number("puzzleobject_timetouse").filter(|t| *t > 0.).or(easy.then_some(2.))
    }
    /// Set the skill level (0 easy to 3 very hard, the setting `skill` the New Game screen sets):
    /// the gameplay database's `SkillLevel-PlayerDamage` scales the harm the player takes.
    pub fn set_skill(&mut self, skill: f32) {
        self.skill = skill;
        let name = ["easy", "normal", "hard", "veryhard"][(skill.round().max(0.) as usize).min(3)];
        self.player_damage_scale = self.rules.files.skill_damage.and_then(|object| self.gameplay.object(object)).and_then(|o| o.number(name));
    }
    /// What a scan of this thing shows: the string-table keys of its archetype's descriptions.
    pub fn scan_lines(&self, id: usize) -> Vec<String> {
        let Some(object) = self.ents.get(id).and_then(|e| e.key("archetype")).and_then(|a| self.gameplay.object(a)) else { return Vec::new() };
        ["description1", "description2", "description3"].iter().filter_map(|k| object.text(k)).map(str::to_owned).collect()
    }
    /// The puzzle's progress shows unless its timer screen is `emptyhud`, as scans' are.
    pub fn puzzle_shows_timer(&self) -> bool {
        self.puzzle.is_some_and(|(id, _)| !self.ents[id].key("puzzleobject_timerhudname").is_some_and(|h| self.rules.screens.no_timer.is_some_and(|none| h.eq_ignore_ascii_case(none))))
    }
    /// How far through the current puzzle: 0 to 1.
    pub fn puzzle_progress(&self) -> Option<f32> {
        let (id, progress) = self.puzzle?;
        Some((progress / self.puzzle_time(id)).min(1.))
    }
    /// Advance motion, then test what the player is standing in.
    pub fn tick(&mut self, dt: f32, feet: Vec3, using: bool) {
        let previous_time = self.time;
        self.time += dt;
        self.lights.tick(self.time);
        if self.fails_at.is_some_and(|at| self.time >= at) {
            self.fails_at = None;
            self.mission_failed = true;
        }
        if dt > 0. {
            self.player_velocity = (feet - self.ents[self.player].origin) / dt;
        }
        self.ents[self.player].origin = feet;
        let now = self.time;
        let mut moved = false;
        let previous = self.ents.iter().map(|e| e.origin).collect::<Vec<_>>();
        for id in 0..self.ents.len() {
            if let Some(mut rig) = self.ents[id].camera {
                rig.advance(&self.ents[rig.path].path, dt, self.ents[id].camera_speed.unwrap_or(1.), rig.about.is_some());
                self.ents[id].camera = Some(rig);
                self.reach_camera_nodes(id);
            }
        }
        // Things following a path move along it, at the speeds its nodes give, and stop at its end.
        for id in 0..self.ents.len() {
            let Some(Following { rig, turning, round }) = self.ents[id].follow else { continue };
            let nodes = &self.ents[rig.path].path;
            let mut rig = rig;
            rig.advance(nodes, dt, 1., round);
            let (position, angles, _) = sample(nodes, rig.at, round);
            let went = position - self.ents[id].origin;
            let reached = if round { rig.reached() } else { rig.reached().min(nodes.len()) };
            let ends = !round && rig.at > nodes.len() as f32 - 2.;
            let threads = (rig.passed..reached).map(|n| nodes[n % nodes.len()].thread.clone()).filter(|t| !t.is_empty()).collect::<Vec<_>>();
            // (The game keeps the heading of a thing that hardly moves; how slow that is isn't
            // read, 1 unit a second assumed.)
            match turning {
                Turning::Path => self.ents[id].rotation = turn(angles),
                Turning::Ahead if went.length() > dt && rig.passed > 0 => {
                    let up = went.z.atan2(went.truncate().length()).to_degrees();
                    self.ents[id].rotation = turn(vec3(-up, went.y.atan2(went.x).to_degrees(), 0.));
                }
                _ => {}
            }
            let e = &mut self.ents[id];
            e.origin = position;
            if dt > 0. {
                e.velocity = went / dt;
            }
            if let Some(actor) = &mut e.actor {
                let ahead = e.rotation * Vec3::X;
                actor.facing = ahead.y.atan2(ahead.x).to_degrees();
            }
            if let Some(follow) = &mut e.follow {
                // On the path from its first step, which may be a jump to where it starts.
                follow.rig = CameraRig { passed: reached, ..rig };
            }
            for thread in threads {
                self.start_thread(&thread, Some(id));
            }
            let e = &mut self.ents[id];
            if ends {
                e.follow = None;
            }
        }
        for e in &mut self.ents {
            if let Some((from, to, start, time)) = e.alpha_fade {
                let t = if time > 0. { ((now - start) / time).clamp(0., 1.) } else { 1. };
                let was_gone = e.alpha.is_some_and(|a| a < 0.05);
                e.alpha = Some(from + (to - from) * t);
                moved |= was_gone != e.alpha.is_some_and(|a| a < 0.05);
                if t >= 1. {
                    e.alpha_fade = None;
                }
            }
            if e.motion.is_none() {
                if let Some((offset, spin)) = e.pending.take() {
                    if let Some(speed) = e.pending_speed.take() {
                        e.move_time = offset.length() / speed;
                    }
                    // Straight after another move, it takes up from when that one was due to end.
                    let before = now - dt;
                    let start = e.move_ended.take().filter(|&(_, found)| found == previous_time).map_or(now, |(due, _)| due.max(before - CARRY));
                    e.motion = Some(Motion {
                        from: e.origin,
                        to: e.origin + offset,
                        from_rot: e.rotation,
                        to_rot: turned_by(e.rotation, spin),
                        start,
                        time: e.move_time.max(0.001),
                        bound_from: e.bound.map(|(_, offset)| offset),
                    });
                }
            }
            if let Some(m) = e.motion {
                let t = ((now - m.start) / m.time).clamp(0., 1.);
                e.rotation = m.from_rot.slerp(m.to_rot, t);
                moved = true;
                // A bound thing's place is worked out with what it is bound to, below.
                if m.bound_from.is_none() || e.bound.is_none() {
                    e.origin = m.from.lerp(m.to, t);
                    if t >= 1. {
                        e.move_ended = Some((m.start + m.time, now));
                        e.motion = None;
                    }
                }
            }
            if e.spin != Vec3::ZERO {
                let s = e.spin * dt;
                e.rotation = (Quat::from_rotation_z(s.y.to_radians())
                    * Quat::from_rotation_y(s.x.to_radians())
                    * Quat::from_rotation_x(s.z.to_radians())
                    * e.rotation)
                    .normalize();
            }
        }
        moved |= self.platforms_tick(dt, feet);
        // Bound entities keep their offset from what they are bound to.
        for index in 0..self.ents.len() {
            if let Some((parent, offset)) = self.ents[index].bound {
                if parent < self.ents.len() && self.ents[index].bound_bone.is_none() {
                    let (origin, rotation) = (self.ents[parent].origin, self.ents[parent].rotation);
                    if let Some(m) = self.ents[index].motion.filter(|m| m.bound_from.is_some()) {
                        // Moved by a script while bound (doors on a lift's cab, m4l1a's cart
                        // tipping over as it runs): the move is made from where it was on what
                        // it is bound to, which goes on carrying it, and it stays bound where
                        // the move ends.
                        let t = ((now - m.start) / m.time).clamp(0., 1.);
                        let held = m.bound_from.unwrap_or(offset) + rotation.inverse() * (m.to - m.from) * t;
                        self.ents[index].origin = origin + rotation * held;
                        if t >= 1. {
                            self.ents[index].bound = Some((parent, held));
                            self.ents[index].move_ended = Some((m.start + m.time, now));
                            self.ents[index].motion = None;
                        }
                    } else if self.ents[index].motion.is_some() {
                        // Bound after its move began: it goes where the move takes it.
                        let held = rotation.inverse() * (self.ents[index].origin - origin);
                        self.ents[index].bound = Some((parent, held));
                    } else {
                        self.ents[index].origin = origin + rotation * offset;
                    }
                    // It turns as what it is bound to turns.
                    let was = self.ents[index].bound_turn;
                    if rotation.angle_between(was) > 1e-5 {
                        self.ents[index].rotation = (rotation * was.inverse() * self.ents[index].rotation).normalize();
                        self.ents[index].bound_turn = rotation;
                    }
                }
            }
            if self.ents[index].origin != previous[index] {
                moved = true;
            }
        }
        if moved {
            self.collision_dirty = true;
            self.carry_riders(&previous);
        }
        let body = feet + Vec3::Z * 28.;
        // Characters on their feet, for the triggers that answer to them. One touches them only as it
        // moves (gamex86.dll `0x1011ab3c`, actor flag `havemoved`): m8l2b's Krindo stands all along in
        // the trigger the player is to set off.
        let walkers = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.removed && !e.hidden && !e.is_script_object() && e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.))
            .filter(|(_, e)| e.stood_at.is_some_and(|at| at != e.origin))
            .map(|(id, e)| (id, e.origin))
            .collect::<Vec<_>>();
        for e in self.ents.iter_mut().filter(|e| e.actor.is_some()) {
            e.stood_at = Some(e.origin);
        }
        // Script objects that were told to touch triggers, as boxes: their brushes, or 16 units
        // round a placed model (assumed).
        let objects = self
            .ents
            .iter()
            .enumerate()
            .filter(|(_, e)| e.touches_triggers && !e.removed && e.is_script_object())
            .map(|(id, e)| {
                let (lo, hi) = e.model.and_then(|m| self.model_bounds.get(m)).copied().unwrap_or((Vec3::splat(-16.), Vec3::splat(16.)));
                (id, e.origin + lo, e.origin + hi)
            })
            .collect::<Vec<_>>();
        let pressed = using.then(|| self.switch_faced(feet)).flatten();
        for id in 0..self.ents.len() {
            let e = &self.ents[id];
            let Some((min, max)) = e.volume else { continue };
            if e.removed || !e.triggerable {
                continue;
            }
            // A trigger moved by a script, or bound to something that moves (a lift's panel),
            // goes with it.
            let shift = e.origin - e.start_origin;
            let (min, max) = (min + shift, max + shift);
            // The whole body counts: feet to head, shoulder to shoulder.
            let height = crate::games::active().body;
            let uses = self.rules.classes.used.contains(&e.class.as_str());
            let reach = if uses { SWITCH_REACH } else { crate::games::active().half_width };
            let within = |at: Vec3, reach: f32| at.x + reach >= min.x && at.x - reach <= max.x && at.y + reach >= min.y && at.y - reach <= max.y && at.z + height >= min.z && at.z <= max.z;
            let answers = e.answers_to(self.rules.classes);
            let faced = uses && pressed.is_some_and(|(lo, hi)| min.cmple(hi).all() && max.cmpge(lo).all());
            let player_in = answers & PLAYERS != 0 && (within(feet, reach) || faced);
            // A character's whole body counts too, as the player's does (a lurker thrown out of
            // its cubby crosses the thin trigger that breaks the cubby's grate in a frame or two).
            let touches = matches!(e.class.as_str(), "trigger_once" | "trigger_multiple" | "trigger_hurt");
            let walker = if touches && answers & CHARACTERS != 0 { walkers.iter().find(|(_, at)| within(*at, 15.)).map(|(w, _)| *w) } else { None };
            let object = if touches && answers & SCRIPT_OBJECTS != 0 {
                objects.iter().find(|(_, lo, hi)| lo.cmple(max).all() && hi.cmpge(min).all()).map(|(o, ..)| *o)
            } else {
                None
            };
            let walker = walker.or(object);
            let inside = player_in || walker.is_some();
            let was_inside = e.inside;
            let in_and_out = self.rules.classes.entry_and_exit.iter().any(|class| e.class.eq_ignore_ascii_case(class));
            let ready = now >= e.next_fire;
            // A call volume (a lift's floor) waits until everyone it names stands in it too.
            let gathered = !e.is_call_volume(self.rules.classes)
                || e.required().iter().all(|name| self.all_named(name).iter().all(|&r| within(self.ents[r].origin, 0.)));
            let fire = inside
                && ready
                && gathered
                && !e.triggers_on_death()
                && if uses { faced } else { !(matches!(e.class.as_str(), "trigger_push" | "trigger_teleport") || self.rules.classes.push_any.contains(&e.class.as_str()) || self.rules.classes.ladders.contains(&e.class.as_str())) };
            self.ents[id].inside = inside;
            if inside && !was_inside {
                let touch = self.ents[id].on_touch.clone();
                self.start_thread(&touch, Some(id));
            }
            if in_and_out {
                // One thread as the player comes in and another as they leave; touching it does
                // nothing else (gamex86.dll `0x1031f6b0`, `0x1031f730`).
                if inside != was_inside {
                    self.ents[id].activator = Some(self.player);
                    let key = if inside { "entrythread" } else { "exitthread" };
                    let thread = self.ents[id].key(key).unwrap_or_default().to_owned();
                    self.start_thread(&thread, Some(id));
                }
                continue;
            }
            if fire {
                self.ents[id].next_fire = now + self.ents[id].delay.max(0.05);
                self.ents[id].activator = Some(if player_in { self.player } else { walker.unwrap_or(self.player) });
                if uses {
                    let thread = self.ents[id].on_use.clone();
                    self.start_thread(&thread, Some(id));
                }
                if self.ents[id].class == "trigger_hurt" {
                    // One body each time, whichever touches it first; the player, when several
                    // do (assumed). Its `dmg` key means nothing (gamex86.dll `0x10319c00`).
                    let victim = if player_in && self.player_health > 0. { Some(self.player) } else { walker };
                    if let Some(victim) = victim {
                        let amount = self.ents[id].key("damage").and_then(|d| d.trim().parse::<f32>().ok()).unwrap_or(10.);
                        let means = self.ents[id].key("damagetype").unwrap_or("crush").to_owned();
                        if amount != 0. {
                            self.hurt_at(victim, amount, None, &means, None);
                        }
                    }
                }
                self.fire(id);
            }
        }
        // A thing with no volume that a script gave a touch thread (`ontouch`), such as a weapon on
        // a stand: the player touches it by standing against its box, its `setsize` or 16 units
        // round it (assumed), as a trigger is touched.
        let height = crate::games::active().body;
        for id in 0..self.ents.len() {
            let e = &self.ents[id];
            if e.on_touch.is_empty() || e.volume.is_some() || e.removed || e.hidden || id == self.player {
                continue;
            }
            let (lo, hi) = e.size.map_or((Vec3::splat(-16.), Vec3::splat(16.)), |(lo, hi)| (lo, hi));
            let (min, max) = (e.origin + lo, e.origin + hi);
            let inside = feet.x + 15. >= min.x && feet.x - 15. <= max.x && feet.y + 15. >= min.y && feet.y - 15. <= max.y && feet.z + height >= min.z && feet.z <= max.z;
            let was_inside = e.inside;
            self.ents[id].inside = inside;
            if inside && !was_inside {
                let touch = self.ents[id].on_touch.clone();
                self.ents[id].activator = Some(self.player);
                self.start_thread(&touch, Some(id));
            }
        }
        // Anything with a use hook, such as a character or a console, answers from close by: only
        // the one the player faces, so a crowd doesn't all start talking at once.
        if using {
            let eye = feet + Vec3::Z * crate::games::active().eye;
            let facing = self.arsenal.forward.normalize_or_zero();
            let mut best: Option<(f32, usize)> = None;
            for (id, e) in self.ents.iter().enumerate() {
                if !e.answers_use() || e.removed || e.hidden_from_use() || e.volume.is_some() || e.origin.distance(body) >= 128. {
                    continue;
                }
                // `setactorflag cannotuse 1`: a script has said this character can't be used now.
                if e.actor.as_ref().is_some_and(|a| a.flag("cannotuse")) {
                    continue;
                }
                // Aim at the middle of a character, not its feet.
                let middle = e.origin + Vec3::Z * if e.actor.is_some() { 48. } else { 0. };
                let toward = (middle - eye).normalize_or_zero();
                let aim = if facing == Vec3::ZERO { 1. } else { toward.dot(facing) };
                if aim > 0.6 && best.is_none_or(|(b, _)| aim > b) {
                    best = Some((aim, id));
                }
            }
            if let Some((_, id)) = best {
                let thread = self.ents[id].on_use.clone();
                if thread.is_empty() {
                    self.talk_to = Some(id);
                }
                self.start_thread(&thread, Some(id));
            }
        }
    }

    pub fn view(&self) -> Option<View> {
        if let Some(view) = self.cin_run.as_ref().and_then(|run| run.view(self.time)) {
            return Some(view);
        }
        let camera = &self.ents[self.active_camera?];
        let (position, angles) = match camera.camera.filter(|_| !camera.path.is_empty() || true) {
            Some(rig) => {
                let (position, angles, _) = sample(&self.ents[rig.path].path, rig.at, rig.about.is_some());
                (position + rig.about.map_or(Vec3::ZERO, |about| self.ents[about].origin), angles)
            }
            None => (camera.origin, camera.keys.get("angles").map_or(Vec3::ZERO, |a| vector(Some(&Value::Str(a.clone()))))),
        };
        let (yaw, pitch, roll) = match camera.watch.and_then(|t| self.ents.get(t)) {
            Some(target) => {
                // Towards the middle of a body, or the thing itself.
                let middle = if camera.watch == Some(self.player) || target.actor.is_some() { crate::games::active().body * 0.5 } else { 0. };
                let to = target.origin + Vec3::Z * middle - position;
                (to.y.atan2(to.x), to.z.atan2(to.truncate().length()), 0.)
            }
            None => (angles.y.to_radians(), (-angles.x).to_radians(), angles.z.to_radians()),
        };
        Some(View {
            position,
            yaw,
            pitch,
            roll,
            fov: match camera.fov_blend {
                Some((from, to, start, time)) if time > 0. => {
                    from + (to - from) * ((self.time - start) / time).clamp(0., 1.)
                }
                Some((_, to, ..)) => to,
                None => camera.fov,
            },
        })
    }
    /// A camera is cued but the player still has control: no cinematic, no freeze, no letterbox,
    /// no `.cin` running. A level played from fixed cameras (`ef2_minigame2`) works this way; the
    /// player is then drawn, and fights, as in first person.
    pub fn played_through_camera(&self) -> bool {
        self.active_camera.is_some() && self.cin_run.is_none() && !self.cinematic && !self.frozen && self.letterbox() <= 0.
    }
    /// Screen darkness now, 0 clear to 1 solid, and its colour.
    pub fn fade(&self) -> Option<(f32, Vec3)> {
        let f = self.fade?;
        let t = if f.time > 0. { ((self.time - f.start) / f.time).clamp(0., 1.) } else { 1. };
        Some((f.from + (f.to - f.from) * t, f.colour))
    }
    /// Letterbox bar height, as a fraction of the screen.
    pub fn letterbox(&self) -> f32 {
        let (from, to, start, time) = self.letterbox;
        let t = if time > 0. { ((self.time - start) / time).clamp(0., 1.) } else { 1. };
        from + (to - from) * t
    }
    /// A script is moving it (`moveto`, `rotate`...).
    pub(super) fn moved_by_script(&self, id: usize) -> bool {
        self.ents.get(id).is_some_and(|e| e.motion.is_some() || e.pending.is_some())
    }
    pub fn busy(&self, id: usize) -> bool {
        self.ents.get(id).is_some_and(|e| e.motion.is_some() || e.pending.is_some() || e.follow.is_some_and(|f| !f.round) || super::acting::busy(e))
    }
    fn take_pending(&mut self, id: usize) -> &mut (Vec3, Vec3) {
        self.ents[id].pending.get_or_insert((Vec3::ZERO, Vec3::ZERO))
    }
    /// The player skips the scene: its script's skip thread runs, once. False when there is
    /// nothing to skip.
    pub fn skip_scene(&mut self) -> bool {
        if self.skip_thread.is_empty() || !(self.cinematic || self.frozen) {
            return false;
        }
        let thread = std::mem::take(&mut self.skip_thread);
        self.run_thread(&thread);
        true
    }
    pub fn run_thread(&mut self, name: &str) {
        // Running one of a waiting choice's threads is making that choice.
        if self.branch.as_ref().is_some_and(|b| b.options.iter().any(|o| o.1.eq_ignore_ascii_case(name))) {
            self.branch = None;
        }
        self.start_thread(name, None);
    }
    /// Make choice `n` (from 1) of the waiting conversation choice: run its thread.
    pub fn choose(&mut self, n: usize) -> Option<String> {
        let branch = self.branch.take()?;
        let (_, thread) = branch.options.get(n.clamp(1, branch.options.len().max(1)) - 1)?.clone();
        self.start_thread(&thread, None);
        Some(thread)
    }
    pub(crate) fn add_named(&mut self, ent: Ent) -> usize {
        self.add(ent)
    }
    pub(super) fn lookup_public(&self, name: &str) -> Option<usize> {
        self.lookup(name)
    }
    pub(super) fn entity_arg(&self, value: Option<&Value>) -> Option<usize> {
        entity_arg(self, value)
    }
    pub(super) fn set_fade(&mut self, fade: Option<Fade>) {
        self.fade = fade;
    }
    pub fn take_threads(&mut self) -> Vec<(String, Option<usize>)> {
        std::mem::take(&mut self.start_threads)
    }
}

/// Where a path starts for `sample`.
const PATH_START: f32 = -2.;

/// Position, angles and speed along a path, `at` steps from its third node: a cubic B-spline
/// (gamex86.dll `0x1018b204`), which bends towards its nodes without going through them. Each step
/// blends four nodes, the first and last standing in for those past the ends, so a path of n nodes
/// is n + 1 steps long, from `PATH_START`. A `round` one goes on to its first node. Headings blend
/// as directions, and the speed is how many steps a second.
fn sample(nodes: &[PathNode], at: f32, round: bool) -> (Vec3, Vec3, f32) {
    let Some(last) = nodes.len().checked_sub(1) else { return (Vec3::ZERO, Vec3::ZERO, 1.) };
    let t = at - at.floor();
    let (t2, t3) = (t * t, t * t * t);
    let weights = [(1. - t).powi(3), 3. * t3 - 6. * t2 + 4., -3. * t3 + 3. * t2 + 3. * t + 1., t3];
    let (mut position, mut ahead, mut roll, mut speed) = (Vec3::ZERO, Vec3::ZERO, 0., 0.);
    for (k, weight) in weights.into_iter().enumerate() {
        let i = at.floor() as i64 + k as i64;
        let node = &nodes[if round { i.rem_euclid(nodes.len() as i64) } else { i.clamp(0, last as i64) } as usize];
        let weight = weight / 6.;
        let (pitch, yaw) = (node.angles.x.to_radians(), node.angles.y.to_radians());
        position += node.origin * weight;
        ahead += vec3(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), -pitch.sin()) * weight;
        roll += node.angles.z * weight;
        speed += node.speed * weight;
    }
    let angles = vec3(-ahead.z.atan2(ahead.truncate().length()).to_degrees(), ahead.y.atan2(ahead.x).to_degrees(), roll);
    (position, angles, speed)
}

/// The nodes of a `.cam` file: one `spawn SplinePath` line each, already in order. Each is an
/// entity of its own, chained by `target`, so scripts can turn, move and remove a path node by
/// node (`globalCineFX_CameraPathRotate`).
fn parse_camera_path(text: &str) -> Vec<Ent> {
    let mut nodes = Vec::new();
    for line in text.lines() {
        if !line.trim_start().starts_with("spawn SplinePath") {
            continue;
        }
        let Ok(tokens) = crate::bsp::tokens(line) else { continue };
        let value = |key: &str| tokens.iter().position(|t| t == key).and_then(|i| tokens.get(i + 1));
        let name = |key: &str| value(key).map_or(String::new(), |v| v.to_ascii_lowercase());
        let origin = value("origin").map_or(Vec3::ZERO, |v| vector(Some(&Value::Str(v.clone()))));
        let mut node = Ent {
            name: name("targetname"),
            target: name("target"),
            class: "camera_path".into(),
            origin,
            start_origin: origin,
            ..Default::default()
        };
        for key in ["angles", "speed", "fov", "fadetime", "watch"] {
            if let Some(v) = value(key) {
                node.keys.insert(key.into(), v.clone());
            }
        }
        node.rotation = map_angles(&node.keys);
        nodes.push(node);
    }
    nodes
}

/// How long a sound file plays, from its header alone, so a long dialogue line never has to be
/// decoded just to learn when it ends.
pub fn sound_length(bytes: &[u8]) -> Option<f32> {
    if bytes.get(..4) == Some(b"RIFF") {
        let rate = u32::from_le_bytes(bytes.get(28..32)?.try_into().ok()?) as f32;
        let mut at = 12;
        while at + 8 <= bytes.len() {
            let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().ok()?) as usize;
            if &bytes[at..at + 4] == b"data" {
                return (rate > 0.).then(|| size as f32 / rate);
            }
            at += 8 + size + size % 2;
        }
        return None;
    }
    let mut at = 0;
    if bytes.get(..3) == Some(b"ID3") {
        let s = bytes.get(6..10)?;
        at = 10 + ((s[0] as usize) << 21 | (s[1] as usize) << 14 | (s[2] as usize) << 7 | s[3] as usize);
    }
    while at + 4 <= bytes.len() {
        if bytes[at] == 0xFF && bytes[at + 1] & 0xE0 == 0xE0 {
            let version = (bytes[at + 1] >> 3) & 3;
            let layer = (bytes[at + 1] >> 1) & 3;
            let index = (bytes[at + 2] >> 4) as usize;
            // Layer III bit rates, for MPEG 1 and for MPEG 2 and 2.5.
            const V1: [u32; 16] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0];
            const V2: [u32; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0];
            let rate = if version == 3 { V1[index] } else { V2[index] };
            if layer == 1 && rate > 0 {
                return Some((bytes.len() - at) as f32 * 8. / (rate as f32 * 1000.));
            }
        }
        at += 1;
    }
    None
}

/// Dialogue paths name a language-neutral folder; files live under the localised tree.
pub fn sound_path(path: &str) -> String {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    path.strip_prefix("localization/").map(str::to_owned).unwrap_or(path)
}

/// `world` for the length of one script step, with the game data at hand.
pub struct Binding<'a> {
    pub world: &'a mut World,
    pub assets: &'a mut Assets,
}

/// A rotation with pitch, yaw and roll (degrees) added to its angles, as a script's `rotateX`,
/// `rotateY` and `rotateZ` moves change an entity's `angles`.
fn turned_by(rotation: Quat, by: Vec3) -> Quat {
    if by == Vec3::ZERO {
        return rotation;
    }
    let (yaw, pitch, roll) = rotation.to_euler(EulerRot::ZYX);
    Quat::from_rotation_z(yaw + by.y.to_radians()) * Quat::from_rotation_y(pitch + by.x.to_radians()) * Quat::from_rotation_x(roll + by.z.to_radians())
}

/// A rotation as a script reads it with `getAngles`: pitch, yaw and roll in degrees from 0 to
/// 360. Scripts rely on the range: m4l1a's falling brace turns until its roll is below 350.
fn script_angles(rotation: Quat) -> Vec3 {
    let (z, y, x) = rotation.to_euler(EulerRot::ZYX);
    let wrap = |r: f32| {
        let d = r.to_degrees().rem_euclid(360.);
        if d >= 359.9995 { 0. } else { d }
    };
    vec3(wrap(y), wrap(z), wrap(x))
}

/// Forward, right and up for pitch-yaw-roll angles, in the engine's Z-up convention.
fn angle_vectors(angles: Vec3) -> (Vec3, Vec3, Vec3) {
    rotation_vectors(
        Quat::from_rotation_z(angles.y.to_radians())
            * Quat::from_rotation_y(angles.x.to_radians())
            * Quat::from_rotation_x(angles.z.to_radians()),
    )
}
/// An entity's `angles` (pitch yaw roll) or `angle` (yaw) key as a rotation.
pub(super) fn map_angles(e: &BTreeMap<String, String>) -> Quat {
    let angles = match (e.get("angles").and_then(|s| crate::bsp::vector(s)), e.get("angle").and_then(|s| s.trim().parse::<f32>().ok())) {
        (Some(a), _) => a,
        (None, Some(yaw)) => vec3(0., yaw, 0.),
        _ => return Quat::IDENTITY,
    };
    turn(angles)
}

/// The rotation of a pitch, yaw and roll in degrees.
pub(super) fn turn(angles: Vec3) -> Quat {
    Quat::from_rotation_z(angles.y.to_radians()) * Quat::from_rotation_y(angles.x.to_radians()) * Quat::from_rotation_x(angles.z.to_radians())
}

fn rotation_vectors(rotation: Quat) -> (Vec3, Vec3, Vec3) {
    (rotation * Vec3::X, rotation * -Vec3::Y, rotation * Vec3::Z)
}

fn entity_arg(world: &World, value: Option<&Value>) -> Option<usize> {
    match value {
        Some(Value::Entity(e)) => Some(*e),
        Some(Value::Str(s)) => world.lookup(s),
        _ => None,
    }
}

impl Host for Binding<'_> {
    fn named(&mut self, name: &str) -> Value {
        self.world.lookup(name).map_or(Value::Null, Value::Entity)
    }
    fn waiting(&self, wake: &Wake) -> bool {
        match wake {
            Wake::Entity(id) => self.world.busy(*id),
            Wake::Dialog(id) => self.world.ents.get(*id).is_some_and(|e| e.speaking_until > self.world.time),
            Wake::Condition(what) if what == "dialog" => {
                self.world.ents.iter().any(|e| e.speaking_until > self.world.time)
            }
            Wake::Condition(what) if what == "player" => self.world.time <= 0.,
            _ => false,
        }
    }
    fn take_threads(&mut self) -> Vec<(String, Option<usize>)> {
        self.world.take_threads()
    }
    fn missing_target(&mut self, _name: &str) {
        self.world.missing_targets += 1;
    }
    fn command(&mut self, current: Option<usize>, target: Option<usize>, name: &str, args: &[Value]) -> Reply {
        let done = Reply::Value(Value::Float(0.));
        if let Some(id) = target {
            // Several entities can share a name, and a command to the name is to all of them:
            // scripts stage whole groups of props this way. What only makes sense once, or asks
            // a question, stays with the first.
            let reply = self.method(current, id, name, args);
            let once = name.starts_with("get") || name.starts_with("is") || matches!(name, "playsound" | "loopsound" | "stoploopsound" | "playdialog" | "simpleplaydialog" | "stopdialog" | "waitforanimation");
            if !once && !self.world.ents[id].name.is_empty() {
                let group = self.world.all_named(&self.world.ents[id].name.clone());
                for other in group.into_iter().filter(|o| *o != id) {
                    let _ = self.method(current, other, name, args);
                }
            }
            return reply;
        }
        let world = &mut *self.world;
        let a = args.first();
        match name {
            "waitfor" => match entity_arg(world, a) {
                Some(id) => Reply::Wait(Wake::Entity(id)),
                None => done,
            },
            "waitfordialog" => match entity_arg(world, a) {
                Some(id) => Reply::Wait(Wake::Dialog(id)),
                None => Reply::Wait(Wake::Condition("dialog".into())),
            },
            // The player appears once the level's first frame has run, so a thread the player's
            // start runs (Enterprise decks' `justLoadedDeckThread`) sees what `main` set up.
            "waitforplayer" => Reply::Wait(Wake::Condition("player".into())),
            // Settings scripts read: only the skill level is known to them.
            "getcvarfloat" | "getcvarint" | "getcvar" => {
                let skill = text(a).eq_ignore_ascii_case("skill");
                Reply::Value(match name {
                    "getcvar" => Value::Str(if skill { format!("{}", world.skill) } else { String::new() }),
                    _ => Value::Float(if skill { world.skill } else { 0. }),
                })
            }
            "cinematic" => {
                world.cinematic = true;
                done
            }
            "noncinematic" => {
                world.cinematic = false;
                done
            }
            "freezeplayer" => {
                world.frozen = true;
                done
            }
            // What skipping the scene now runs; the scripts clear it with "Null".
            "level_ai" => {
                world.ai_held = float(a) == 0.;
                done
            }
            "skipthread" => {
                let thread = text(a);
                world.skip_thread = if thread.is_empty() || thread.eq_ignore_ascii_case("null") { String::new() } else { thread };
                done
            }
            "releaseplayer" => {
                world.frozen = false;
                done
            }
            "cuecamera" => {
                world.active_camera = entity_arg(world, a);
                done
            }
            "cueplayer" => {
                world.active_camera = None;
                done
            }
            "letterbox" => {
                world.letterbox = (world.letterbox(), 0.14, world.time, float(a));
                done
            }
            "clearletterbox" => {
                world.letterbox = (world.letterbox(), 0., world.time, float(a));
                done
            }
            "cam_fadeout" | "cam_fadein" => {
                let colour = vec3(float(args.get(1)), float(args.get(2)), float(args.get(3)));
                let current = world.fade().map_or(if name == "cam_fadein" { 1. } else { 0. }, |f| f.0);
                let to = if name == "cam_fadeout" { 1. } else { 0. };
                world.fade = Some(Fade { from: current, to, start: world.time, time: float(a), colour });
                done
            }
            "trigger" | "triggerentity" => {
                match a {
                    Some(Value::Entity(id)) => world.fire(*id),
                    other => {
                        for id in world.all_named(&text(other)) {
                            world.fire(id);
                        }
                    }
                }
                done
            }
            "doesvarexist" => {
                let (vars, key) = world.vars(&text(a));
                Reply::Value(Value::Float(vars.contains_key(&key) as i32 as f32))
            }
            "runthreadnamed" => {
                world.start_threads.push((text(a), current));
                done
            }
            "sqrt" => Reply::Value(Value::Float(float(a).max(0.).sqrt())),
            "vectortostring" => Reply::Value(Value::Str(text(a))),
            "vectorforward" => {
                let angles = vector(a);
                Reply::Value(Value::Vector(angle_vectors(angles).0))
            }
            "vectorright" => Reply::Value(Value::Vector(angle_vectors(vector(a)).1)),
            "vectorup" => Reply::Value(Value::Vector(angle_vectors(vector(a)).2)),
            "vectorscale" => Reply::Value(Value::Vector(vector(a) * float(args.get(1)))),
            "vectornormalize" => Reply::Value(Value::Vector(vector(a).normalize_or_zero())),
            "vectorlength" => Reply::Value(Value::Float(vector(a).length())),
            "vectordot" => Reply::Value(Value::Float(vector(a).dot(vector(args.get(1))))),
            "vectorcross" => Reply::Value(Value::Vector(vector(a).cross(vector(args.get(1))))),
            "getentity" => Reply::Value(world.lookup(&text(a)).map_or(Value::Null, Value::Entity)),
            // The next entity with the same name, or nothing after the last (gamex86.dll
            // `0x1022e760`; m10's door scripts walk a door's triggers with it).
            "getnextentity" => {
                let next = world.entity_arg(a).and_then(|current| {
                    let name = world.ents[current].name.clone();
                    world.all_named(&name).into_iter().find(|&other| other > current)
                });
                Reply::Value(next.map_or(Value::Null, Value::Entity))
            }
            "doesentityexist" => {
                let exists = match a {
                    Some(Value::Entity(id)) => world.ents.get(*id).is_some_and(|e| !e.removed),
                    Some(Value::Str(s)) => world.lookup(s).is_some(),
                    _ => false,
                };
                Reply::Value(Value::Float(exists as i32 as f32))
            }
            "fakeplayer" => {
                super::acting::make_player_stand_in(world, self.assets);
                done
            }
            "removefakeplayer" => {
                super::acting::end_player_stand_in(world);
                done
            }
            "spawn" => {
                let id = world.spawn(args);
                super::acting::spawned(world, self.assets, id);
                if text(a).to_ascii_lowercase().ends_with(".tik") {
                    super::acting::spawned_by_file(world, id);
                }
                Reply::Value(Value::Entity(id))
            }
            "createcinematic" => Reply::Value(Value::Entity(world.create_cinematic(self.assets, &text(a)))),
            "setfloatvar" | "setstringvar" | "setvectorvar" => {
                let (vars, key) = world.vars(&text(a));
                vars.insert(key, args.get(1).cloned().unwrap_or(Value::Null));
                done
            }
            "getfloatvar" | "getstringvar" | "getvectorvar" => {
                let fallback = match name {
                    "getstringvar" => Value::Str(String::new()),
                    "getvectorvar" => Value::Vector(Vec3::ZERO),
                    _ => Value::Float(0.),
                };
                let (vars, key) = world.vars(&text(a));
                Reply::Value(vars.get(&key).cloned().unwrap_or(fallback))
            }
            "removevar" => {
                let (vars, key) = world.vars(&text(a));
                vars.remove(&key);
                done
            }
            "centerprint" => {
                world.centerprint = Some((text(a), world.time + 4.));
                done
            }
            // The level's soundtrack was chosen when it loaded; these pick a mood within it.
            "music" | "forcemusic" => {
                world.events.push(Event::Music(text(a).to_ascii_lowercase()));
                done
            }
            "soundtrack" => done,
            // The one console command of these with something to do in the world: m11l3b clears its
            // shots away before a scene.
            "stuffcmd" => {
                let command = text(a);
                if command.trim().eq_ignore_ascii_case("removeclass projectile") {
                    world.flying.clear();
                }
                world.ui_commands.push(command);
                done
            }
            // `killclass class except`, `removeclass class except`: only these two are asked for.
            "killclass" if text(a).eq_ignore_ascii_case("actor") => {
                let except = world.entity_arg(args.get(1));
                for id in 0..world.ents.len() {
                    let e = &world.ents[id];
                    let living = !e.is_script_object() && e.actor.as_ref().is_some_and(|actor| actor.rig.is_actor() && actor.health > 0.);
                    if living && !e.removed && id != world.player && Some(id) != except {
                        world.hurt_at(id, 100_000., None, "script", None);
                    }
                }
                done
            }
            "removeclass" if text(a).eq_ignore_ascii_case("projectile") => {
                world.flying.clear();
                done
            }
            // By its own name, without the `$` (gamex86.dll `0x10231cd0`: there, not dead, and with
            // health left).
            "isactoralive" => {
                let actor = world.lookup(&text(a)).and_then(|id| world.ents[id].actor.as_ref());
                Reply::Value(Value::Float(f32::from(actor.is_some_and(|actor| actor.health > 0.))))
            }
            "connectpathnodes" | "disconnectpathnodes" => {
                world.nav.link(&text(a), &text(args.get(1)), name == "connectpathnodes");
                done
            }
            // Every character of a kind, by its definition's `name` (gamex86.dll `0x1022e220`).
            // Scenes clear the level's creatures away with it.
            "removeactorsnamed" => {
                let kind = text(a);
                for e in &mut world.ents {
                    if e.actor.as_ref().is_some_and(|actor| actor.type_name.eq_ignore_ascii_case(&kind)) {
                        e.removed = true;
                        world.collision_dirty = true;
                    }
                }
                done
            }
            // `sendclientcommand player command`.
            "sendclientcommand" => {
                world.ui_commands.push(text(args.get(1)));
                done
            }
            // Nothing here runs out, so scripts needn't wait.
            "getnumfreereliableservercommands" => Reply::Value(Value::Float(128.)),
            "nointermission" => {
                world.no_intermission = true;
                done
            }
            "missionfailed" => {
                world.mission_failed = true;
                done
            }
            "waitforanimation" => super::acting::clip_wait(world, self.assets, a, &text(args.get(1))),
            "useactorweapon" => done,
            "waitdialoglength" => Reply::Wait(Wake::Time(f32::INFINITY.min(world.time + float(a)))),
            _ => self.other(name),
        }
    }
}

impl World {
    /// Give a camera the field of view and target of each node it has reached since last time
    /// (gamex86.dll 0x1018e5d4).
    fn reach_camera_nodes(&mut self, id: usize) {
        /// How long a camera takes to change if the node doesn't say (gamex86.dll 0x10190766).
        const FADE: f32 = 0.2;
        let Some(rig) = self.ents[id].camera else { return };
        if rig.about.is_some() {
            return;
        }
        let reached = self.ents[rig.path].path.iter().take(rig.reached()).skip(rig.passed).cloned().collect::<Vec<_>>();
        for node in reached {
            if node.watch == "node" {
                self.ents[id].watch = None;
            } else if !node.watch.is_empty() {
                self.ents[id].watch = self.lookup(&node.watch);
            }
            if node.fov > 0. {
                // It changes from what is on screen. With no scene showing yet there is nothing to
                // change from, so it starts out right (assumed; the game starts from the player's).
                let from = self.view().map(|v| v.fov);
                let camera = &mut self.ents[id];
                camera.fov = node.fov;
                camera.fov_blend = from.map(|from| (from, node.fov, self.time, node.fade.unwrap_or(FADE)));
            }
            if let Some(rig) = &mut self.ents[id].camera {
                rig.passed += 1;
            }
        }
    }
    /// A path built in the map editor: entities linked one to the next by `target`.
    /// Lay out again the paths that things follow, which a save doesn't hold.
    pub(super) fn relay_paths(&mut self) {
        let count = self.ents.len();
        for id in 0..self.ents.len() {
            let e = &mut self.ents[id];
            e.follow = e.follow.filter(|f| f.rig.path < count);
            e.camera = e.camera.filter(|rig| rig.path < count);
            let laid_out = [e.follow.map(|f| f.rig.path), e.camera.filter(|rig| !rig.circles()).map(|rig| rig.path)];
            for path in laid_out.into_iter().flatten() {
                if self.ents[path].path.is_empty() {
                    self.ents[path].path = self.chain_nodes(path);
                }
            }
        }
    }
    pub(super) fn chain_nodes(&self, first: usize) -> Vec<PathNode> {
        let mut nodes = Vec::new();
        let mut seen = Vec::new();
        let mut at = Some(first);
        while let Some(id) = at {
            if seen.contains(&id) {
                break;
            }
            seen.push(id);
            let e = &self.ents[id];
            let angles = e.keys.get("angles").map_or_else(
                || vec3(0., e.keys.get("angle").and_then(|a| a.parse().ok()).unwrap_or(0.), 0.),
                |a| vector(Some(&Value::Str(a.clone()))),
            );
            let number = |key: &str| e.keys.get(key).and_then(|v| v.parse::<f32>().ok());
            nodes.push(PathNode {
                // A camera path's nodes are where a script last put them.
                origin: if e.class == "camera_path" { e.origin } else { e.start_origin },
                angles,
                speed: number("speed").unwrap_or(1.),
                fov: number("fov").unwrap_or(0.),
                fade: number("fadetime").filter(|t| *t >= 0.),
                thread: e.keys.get("thread").cloned().unwrap_or_default(),
                watch: e.keys.get("watch").map_or_else(String::new, |w| w.trim_start_matches('$').to_ascii_lowercase()),
            });
            at = if e.target.is_empty() { None } else { self.lookup(&e.target) };
        }
        nodes
    }
    fn spawn(&mut self, args: &[Value]) -> usize {
        let mut ent = Ent {
            class: text(args.first()),
            solid: true,
            triggerable: true,
            move_time: 1.,
            fov: 75.,
            delay: 0.5,
            ..Default::default()
        };
        let mut i = 1;
        while i + 1 < args.len() {
            let key = text(args.get(i)).to_ascii_lowercase();
            let value = text(args.get(i + 1));
            match key.as_str() {
                "targetname" => ent.name = value.to_ascii_lowercase(),
                "origin" => {
                    ent.origin = vector(args.get(i + 1));
                    ent.start_origin = ent.origin;
                }
                "thread" => ent.thread = value.clone(),
                "target" => ent.target = value.to_ascii_lowercase(),
                _ => {}
            }
            ent.keys.insert(key, value);
            i += 2;
        }
        // A model may stand where the kind of entity goes: `spawn( "fx/fx-dummy.tik", … )`.
        if ent.class.to_ascii_lowercase().ends_with(".tik") {
            ent.keys.insert("model".into(), std::mem::replace(&mut ent.class, "script_model".into()));
        }
        if ent.keys.contains_key("model") {
            if let Some(angles) = ent.key("angles").and_then(crate::bsp::vector) {
                ent.rotation = turn(angles);
            }
        }
        self.add(ent)
    }
}

impl Binding<'_> {
    fn other(&mut self, name: &str) -> Reply {
        let bucket = if LATER.contains(&name) { &mut self.world.deferred } else { &mut self.world.unknown };
        *bucket.entry(name.to_owned()).or_default() += 1;
        Reply::Value(Value::Float(0.))
    }
    fn method(&mut self, current: Option<usize>, id: usize, name: &str, args: &[Value]) -> Reply {
        let done = Reply::Value(Value::Float(0.));
        let a = args.first();
        let now = self.world.time;
        if id >= self.world.ents.len() {
            return done;
        }
        if let Some(reply) = super::arsenal::player_command(self, id, name, args) {
            return reply;
        }
        if super::talk::command(self.world, id, name, args) {
            return done;
        }
        if let Some(reply) = super::acting::command(self, id, name, args) {
            return reply;
        }
        match name {
            "forcealpha" => return done,
            "addhud" | "removehud" => {
                let hud = text(a).to_ascii_lowercase();
                self.world.huds.retain(|h| *h != hud);
                if name == "addhud" && !hud.is_empty() {
                    self.world.huds.push(hud);
                }
                return done;
            }
            "setstat" => {
                self.world.stats.insert(text(a).to_ascii_lowercase(), float(args.get(1)));
                return done;
            }
            "killalldialog" => {
                for e in &mut self.world.ents {
                    if let Some(actor) = &mut e.actor {
                        actor.speak(None);
                    }
                    e.speaking_until = 0.;
                    e.remark_until = 0.;
                }
                self.world.events.push(Event::StopVoices);
                return done;
            }
            // From origin to origin, height too (gamex86.dll `0x101eb8b4`).
            "iswithindistanceof" => {
                let near = entity_arg(self.world, a).is_some_and(|other| {
                    let (from, to) = (self.world.ents[id].origin, self.world.ents[other].origin);
                    let within = |at: Vec3| at.distance_squared(to) < float(args.get(1)).powi(2);
                    // gamex86.dll (`0x101eb8b4`) measures between the origins. m5l2c has Chell come
                    // within 64 of a point 68 over the floor they stand on, or the level waits for
                    // ever, so the middle of a character counts too (assumed; why the original's
                    // passes isn't known).
                    let middle = self.world.ents[id].actor.as_ref().filter(|a| a.rig.is_actor()).map(|_| from + vec3(0., 0., 40.));
                    within(from) || middle.is_some_and(within)
                });
                return Reply::Value(Value::Float(near as i32 as f32));
            }
            // More health, or less, up to a most; at the most already, nothing changes, not even
            // downwards (gamex86.dll `0x102fe8c8`), so scripts set `maxhealth` one above it.
            "addhealth" => {
                let most = float(args.get(1));
                let world = &mut *self.world;
                let (health, own) = if id == world.player {
                    (&mut world.player_health, 100.)
                } else if let Some(actor) = &mut world.ents[id].actor {
                    (&mut actor.health, actor.max_health)
                } else {
                    return done;
                };
                let most = if most != 0. { most } else { own };
                if *health < most {
                    *health = (*health + float(a)).min(most);
                }
                return done;
            }
            "maxhealth" | "maxbosshealth" | "updatebosshealth" => {
                if let Some(actor) = &mut self.world.ents[id].actor {
                    match name {
                        "maxhealth" => actor.max_health = float(a),
                        "maxbosshealth" => actor.boss_health = float(a),
                        _ => {
                            actor.set_flag("updatebosshealth", a.is_none() || float(a) != 0.);
                            actor.set_flag("forceupdatebosshealth", float(args.get(1)) != 0.);
                        }
                    }
                }
                return done;
            }
            "model" if id != self.world.player && self.world.ents[id].actor.is_some() => {
                super::acting::change_body(self.world, self.assets, id, &text(a));
                return done;
            }
            "branchdialog" => {
                let name = text(a);
                match find_branch(self.assets, &name) {
                    Some(branch) => self.world.branch = Some(branch),
                    None => println!("Branch dialog {name} isn't in the data"),
                }
                return done;
            }
            // What a spawner's spawns arrive with: an effect and its kind, for `displayeffect`.
            "spawneffectname" => {
                let words = args.iter().map(|v| text(Some(v))).collect::<Vec<_>>().join(" ");
                self.world.ents[id].keys.insert("spawneffect".into(), words);
                return done;
            }
            "displayeffect" => {
                super::fx::display_effect(self.world, self.assets, id, &text(a), &text(args.get(1)));
                return done;
            }
            "alpha" => {
                self.world.ents[id].alpha = Some(float(a).clamp(0., 1.));
                self.world.ents[id].alpha_fade = None;
                self.world.collision_dirty = true;
                return done;
            }
            "fadein" | "fade" | "fadeout" => {
                let e = &mut self.world.ents[id];
                let time = float(a).max(0.);
                let to = match args.get(1) {
                    Some(v) => float(Some(v)).clamp(0., 1.),
                    None if name == "fadein" => 1.,
                    None => 0.,
                };
                e.alpha_fade = Some((e.alpha.unwrap_or(1.), to, now, time));
                return done;
            }
            "anim" | "animonce" => {
                self.world.events.push(Event::VertexClip(id, text(a), name == "anim"));
                return done;
            }
            "simpleplaydialog" => {
                super::acting::say_from(self.world, self.assets, id, &text(a));
                return done;
            }
            "begincinematic" => {
                self.world.begin_cinematic(self.assets, id, &text(a));
                return done;
            }
            "endcinematic" => {
                self.world.end_cinematic(false);
                return done;
            }
            "setendthread" => {
                self.world.ents[id].on_end = text(a);
                return done;
            }
            // Kept under the names the map's own keys use, so placed puzzles read the same.
            "becomemodbarinskill" | "puzzleobject_itemtouse" | "puzzleobject_timetouse" | "puzzleobject_solvedthread" | "puzzleobject_itemusedthread"
            | "puzzleobject_canceledthread" | "puzzleobject_failedthread" | "puzzleobject_timerhudname" => {
                let e = &mut self.world.ents[id];
                e.keys.retain(|k, _| !k.eq_ignore_ascii_case(name));
                e.keys.insert(name.to_owned(), text(a));
                return done;
            }
            // A size makes a thing with no shape of its own something the tricorder can find.
            "setsize" => {
                let (min, max) = (super::vm::vector(a), super::vm::vector(args.get(1)));
                self.world.ents[id].size = (max.cmpgt(min).all()).then_some((min, max));
                return done;
            }
            // How large it is drawn, on top of its definition's own scale; the box it collides
            // with stays (gamex86.dll `0x101f1ae0`). A spawner hands its size on.
            "scale" => {
                let size = float(a);
                let e = &mut self.world.ents[id];
                e.keys.insert("scale".into(), size.to_string());
                if let Some(actor) = &mut e.actor {
                    actor.scale = actor.rig.scale * size.max(0.);
                }
                return done;
            }
            // What a scan says of it: its object in the gameplay database.
            "archetype" if self.world.ents[id].actor.as_ref().is_none_or(|a| !a.rig.is_actor()) => {
                self.world.ents[id].keys.insert("archetype".into(), text(a));
                return done;
            }
            "puzzleobject_deactivate" | "puzzleobject_activate" | "puzzleobject_reset" => {
                self.world.ents[id].keys.insert("puzzle_done".into(), if name == "puzzleobject_deactivate" { "1".into() } else { "0".into() });
                return done;
            }
            // A minigame's own end: solved runs the solved thread, failed and canceled theirs.
            "puzzleobject_solved" | "puzzleobject_failed" | "puzzleobject_canceled" => {
                let key = format!("{name}thread");
                let thread = self.world.ents[id].key(&key).unwrap_or_default().to_owned();
                // Lost or given up, it can be tried again (assumed: most levels' threads reset it).
                let state = if name == "puzzleobject_solved" { "1" } else { "0" };
                self.world.ents[id].keys.insert("puzzle_done".into(), state.into());
                if self.world.puzzle.is_some_and(|(p, _)| p == id) {
                    self.world.puzzle = None;
                }
                self.world.start_thread(&thread, Some(id));
                return done;
            }
            // On a script object (`script_object`, `script_model`…) `nodamage` and `notouch`
            // take away its `ondamage` and `ontouch` threads (gamex86.dll ScriptSlave events
            // `0x103e5ca0`, `0x103e59a0`); on anything else `nodamage` stops harm (Entity,
            // `0x104d5d40`).
            "nodamage" | "takedamage" | "notouch" => {
                let e = &mut self.world.ents[id];
                let script_object = e.is_script_object();
                match name {
                    "nodamage" if script_object => e.on_damage.clear(),
                    "nodamage" => e.no_damage = true,
                    "takedamage" => e.no_damage = false,
                    _ => {
                        if script_object {
                            e.on_touch.clear();
                        }
                    }
                }
                return done;
            }
            "addrequireddamagemod" => {
                let means = text(a).to_ascii_lowercase();
                let list = &mut self.world.ents[id].required_means;
                if !means.is_empty() && !list.contains(&means) {
                    list.push(means);
                }
                return done;
            }
            "allowattackfromotherscriptobjects" => {
                let keys = &mut self.world.ents[id].keys;
                if float(a) != 0. {
                    keys.remove(super::acting::NO_SCRIPT_HARM);
                } else {
                    keys.insert(super::acting::NO_SCRIPT_HARM.into(), "1".into());
                }
                return done;
            }
            // How much more, or less, those looking for an enemy want this one (sentient `+0x264`).
            "sethatemodifier" => {
                self.world.ents[id].keys.insert(super::brain::HATE.into(), float(a).to_string());
                self.world.hate_changes += 1;
                return done;
            }
            "settargettype" => {
                self.world.ents[id].keys.insert(super::brain::TARGETS.into(), float(a).to_string());
                self.world.hate_changes += 1;
                return done;
            }
            // A blow all round it, from a script (m6's flyers as they crash).
            "doradiusdamage" => {
                let harm = super::quake::Harm { at: self.world.ents[id].origin, by: Some(id), damage: float(a), radius: float(args.get(2)), means: text(args.get(1)).to_ascii_lowercase(), flat: false };
                self.world.harms.push(harm);
                return done;
            }
            "endpath" => {
                self.world.ents[id].follow = None;
                return done;
            }
            // One frame of a clip, the one playing if none is named, held.
            "setframe" => {
                if let Some(actor) = &mut self.world.ents[id].actor {
                    if args.len() > 1 {
                        actor.play(self.assets, &text(args.get(1)), false);
                    }
                    actor.hold_at(float(a));
                }
                return done;
            }
            "ondamage" => {
                self.world.ents[id].keys.remove(super::acting::WENT_OFF);
                self.world.ents[id].on_damage = text(a);
                return done;
            }
            "health" => {
                self.world.ents[id].durability = Some(float(a));
                return done;
            }
            "gethealth" => return Reply::Value(Value::Float(self.world.ents[id].durability.unwrap_or(0.))),
            "handlesdamage" => {
                self.world.ents[id].handles_damage = float(a) != 0.;
                return done;
            }
            // A trigger set off by any damage: one with no health of its own goes at the first hit.
            "triggerondamage" => {
                let e = &mut self.world.ents[id];
                if float(a) != 0. && e.volume.is_some() && e.durability.is_none() {
                    e.durability = Some(f32::MIN_POSITIVE);
                }
                return done;
            }
            _ => {}
        }
        if id == self.world.cam_object && name == "load" {
            let file = text(a);
            let path = format!("cams/{}.cam", file.to_ascii_lowercase());
            let nodes = self
                .assets
                .read(&path)
                .map(|b| parse_camera_path(&String::from_utf8_lossy(&b)))
                .unwrap_or_default();
            if nodes.is_empty() {
                *self.world.unknown.entry(format!("missing camera path {file}")).or_default() += 1;
            }
            for node in nodes {
                self.world.add(node);
            }
            return done;
        }
        let bounds = self.world.model_bounds.clone();
        let world = &mut *self.world;
        let moves = |d: f32, axis: Vec3| axis * d;
        match name {
            "time_scale" => {
                world.time_scale = Some(float(a).clamp(0.05, 10.));
                done
            }
            "canshakecamera" => {
                world.camera_shakes = float(a) != 0.;
                done
            }
            "farplane" => {
                world.farplane.0 = float(a).max(0.);
                done
            }
            // Only gravity is set by the data (low gravity on the Dallas, none outside the
            // Enterprise); other physics variables are taken and ignored.
            "physicsvar" => {
                if text(a).eq_ignore_ascii_case("gravity") {
                    world.gravity = Some(float(args.get(1)));
                }
                done
            }
            // Tricorder view modes: which the player may use, and what shows only in one.
            "addbroken" => {
                world.broken.insert(text(a).to_ascii_lowercase());
                done
            }
            "removebroken" => {
                world.broken.remove(&text(a).to_ascii_lowercase());
                done
            }
            "addavailableviewmode" => {
                let mode = text(a).to_ascii_lowercase();
                if !world.view_modes.contains(&mode) {
                    world.view_modes.push(mode);
                }
                done
            }
            "removeavailableviewmode" => {
                let mode = text(a).to_ascii_lowercase();
                world.view_modes.retain(|m| *m != mode);
                done
            }
            "clearavailableviewmodes" => {
                world.view_modes.clear();
                done
            }
            "viewmode" if id != world.player => {
                let mode = text(a).to_ascii_lowercase();
                // Kept among its keys, where the map may have set it and a save keeps it.
                let e = &mut world.ents[id];
                e.keys.insert("viewmode".into(), mode);
                e.view_mode = view_mode_of(&e.keys);
                done
            }
            "weather" => {
                world.weather.set(&text(a), float(args.get(1)));
                done
            }
            "wind_direction" => {
                world.weather.wind = vector(a);
                done
            }
            "wind_intensity" => {
                world.weather.wind_speed = float(a);
                done
            }
            "playerviewangles" => {
                let angles = vector(a);
                world.player_turn = Some((angles.x, angles.y));
                done
            }
            "farplane_color" => {
                world.farplane.1 = vector(a);
                done
            }
            "rendereffects" => {
                // Only the sky camera is acted on; other render effects are counted as later work.
                let effects = text(a).to_ascii_lowercase();
                if effects.contains("+skyorigin") {
                    world.sky_origin = Some(id);
                } else if effects.contains("-skyorigin") && world.sky_origin == Some(id) {
                    world.sky_origin = None;
                }
                if !effects.contains("skyorigin") {
                    *world.deferred.entry(name.to_owned()).or_default() += 1;
                }
                done
            }
            "hide" => {
                world.ents[id].hidden = true;
                world.collision_dirty = true;
                done
            }
            "show" => {
                world.ents[id].hidden = false;
                world.collision_dirty = true;
                done
            }
            // `hurt <amount>` and `kill`: damage from the script itself, as m4l1a's air supply
            // running out hurts the player in growing steps and then kills them.
            "hurt" | "kill" => {
                let amount = if name == "kill" { 100_000. } else { float(a) };
                if amount > 0. {
                    world.hurt_at(id, amount, None, "script", None);
                }
                done
            }
            "remove" => {
                world.ents[id].removed = true;
                world.collision_dirty = true;
                done
            }
            // `ghost` leaves it hidden if it was (gamex86.dll `0x101f1650`).
            "notsolid" | "ghost" => {
                world.ents[id].solid = false;
                world.collision_dirty = true;
                done
            }
            "solid" => {
                world.ents[id].solid = true;
                world.collision_dirty = true;
                done
            }
            "triggerable" => {
                world.ents[id].triggerable = true;
                done
            }
            "nottriggerable" => {
                world.ents[id].triggerable = false;
                done
            }
            // A light the entity carries, hidden or not. Its colour until a script sets one is assumed.
            "lighton" | "lightoff" => {
                world.ents[id].light.on = name == "lighton";
                done
            }
            "lightradius" => {
                world.ents[id].light.radius = float(a);
                done
            }
            "lightred" | "lightgreen" | "lightblue" => {
                let channel = ["lightred", "lightgreen", "lightblue"].iter().position(|n| *n == name).unwrap_or(0);
                world.ents[id].light.color[channel] = float(a);
                done
            }
            "light" if args.len() >= 4 => {
                world.ents[id].light = Lamp { on: true, color: vec3(float(a), float(args.get(1)), float(args.get(2))), radius: float(args.get(3)) };
                done
            }
            // Players and characters touch triggers without being told; that one told not to
            // stops isn't done (only m11l3b's boss is).
            "touchtriggers" => {
                world.ents[id].touches_triggers = a.is_none_or(|v| float(Some(v)) != 0.);
                done
            }
            "requiredentity" => {
                world.ents[id].require(&text(a));
                done
            }
            "thread" => {
                world.ents[id].thread = text(a);
                done
            }
            "onuse" => {
                world.ents[id].on_use = text(a);
                done
            }
            "nouse" => {
                world.ents[id].on_use.clear();
                done
            }
            "ontouch" => {
                world.ents[id].on_touch = text(a);
                done
            }
            "ontrigger" => {
                world.ents[id].thread = text(a);
                done
            }
            "time" => {
                world.ents[id].move_time = float(a).max(0.);
                done
            }
            "moveup" | "movedown" | "movenorth" | "movesouth" | "moveeast" | "movewest" => {
                let axis = match name {
                    "moveup" => Vec3::Z,
                    "movedown" => -Vec3::Z,
                    "movenorth" => Vec3::Y,
                    "movesouth" => -Vec3::Y,
                    "moveeast" => Vec3::X,
                    _ => -Vec3::X,
                };
                let distance = float(a);
                world.take_pending(id).0 += moves(distance, axis);
                done
            }
            "moveforward" | "movebackward" | "moveleft" | "moveright" => {
                let (forward, right, _) = rotation_vectors(world.ents[id].rotation);
                let direction = match name {
                    "moveforward" => forward,
                    "movebackward" => -forward,
                    "moveright" => right,
                    _ => -right,
                };
                let distance = float(a);
                world.take_pending(id).0 += direction * distance;
                done
            }
            "speed" | "radius" | "maxspeed" if world.ents[id].class == GRAVITY_POINT => {
                let keys = &mut world.ents[id].keys;
                keys.insert(name.to_owned(), float(a).to_string());
                keys.entry(ACTIVE.into()).or_insert_with(|| "1".into());
                done
            }
            // With every point after it on the path (gamex86.dll `0x10238fe0`, `0x10239060`).
            "activate" | "deactivate" if world.ents[id].class == GRAVITY_POINT => {
                for point in world.gravity_chain(id) {
                    world.ents[point].keys.insert(ACTIVE.into(), if name == "activate" { "1" } else { "0" }.into());
                }
                done
            }
            "speed" if world.ents[id].camera.is_some() => {
                world.ents[id].camera_speed = Some(float(a));
                done
            }
            "speed" => {
                // Sets a motion's duration from the distance it is about to cover.
                let speed = float(a).max(0.001);
                let distance = world.ents[id].pending.map_or(0., |p| p.0.length());
                if distance > 0. {
                    world.ents[id].move_time = distance / speed;
                } else {
                    world.ents[id].pending_speed = Some(speed);
                }
                done
            }
            "doesvarexist" => {
                Reply::Value(Value::Float(world.ents[id].vars.contains_key(&text(a).to_ascii_lowercase()) as i32 as f32))
            }
            "getmins" | "getmaxs" if world.ents[id].size.is_some() => {
                let (min, max) = world.ents[id].size.unwrap_or_default();
                Reply::Value(Value::Vector(if name == "getmins" { min } else { max }))
            }
            "getmins" | "getmaxs" => {
                let (min, max) = world.ents[id]
                    .model
                    .and_then(|m| bounds.get(m).copied())
                    .unwrap_or((Vec3::splat(-16.), Vec3::splat(16.)));
                let origin = world.ents[id].start_origin;
                Reply::Value(Value::Vector(if name == "getmins" { min - origin } else { max - origin }))
            }
            "gettarget" => Reply::Value(Value::Str(world.ents[id].target.clone())),
            "gettargetentity" => {
                let target = world.ents[id].target.clone();
                Reply::Value(world.lookup(&target).map_or(Value::Null, Value::Entity))
            }
            "interpolatefov" => {
                world.ents[id].fov_blend = Some((world.ents[id].fov, float(a), now, float(args.get(1)).max(0.)));
                done
            }
            // The map's light groups, by name; a name no light in the map has is ignored.
            "light_lightstyle" => {
                world.lights.set_style(&text(a), &text(args.get(1)), float(args.get(2)) != 0.);
                done
            }
            "light_intensity" => {
                world.lights.set_level(&text(a), float(args.get(1)));
                done
            }
            "light_fade" => {
                let now = world.time;
                world.lights.fade(&text(a), float(args.get(1)), float(args.get(2)), now);
                done
            }
            // `earthquake ( magnitude , duration [, distance] )` about this entity.
            "earthquake" => {
                let at = world.ents[id].origin;
                world.quake_at(at, float(a), float(args.get(1)), float(args.get(2)));
                done
            }
            "earthquake_deactivate" => {
                world.quakes.retain(|q| q.from != Some(id));
                done
            }
            "duration" | "magnitude" | "distance" if world.ents[id].class == "func_earthquake" => {
                world.ents[id].keys.insert(name.to_owned(), float(a).to_string());
                done
            }
            "ondamage" | "ontrigger2" | "onblock" | "mass" | "dmg" | "destructible"
            | "triggerondeath" | "setmovetype" | "fade" | "duration" | "magnitude"
            | "visiondistance" | "blink"
            | "farplane_cull" => {
                *world.deferred.entry(name.to_owned()).or_default() += 1;
                done
            }
            // Nothing to do. Distance fog is on wherever a far plane is set (levels only ever turn
            // it on), nothing in the game reads the strict path flag, and characters here already
            // take any drop on their way (gamex86.dll refuses more than 33 units, 1,000 with
            // `allowfall`: `0x101172dc`).
            "farplane_fog" | "strictlyfollowpath" | "allowfall" => done,
            "moveto" | "movetopos" => {
                let goal = match a {
                    Some(Value::Entity(other)) => world.ents.get(*other).map_or(Vec3::ZERO, |e| e.origin),
                    other => vector(other),
                };
                // From where any move under way ends: a lift told again to go where it is going
                // doesn't go past.
                let origin = world.ents[id].destination();
                world.take_pending(id).0 = goal - origin;
                done
            }
            "rotatexup" | "rotatexdown" | "rotateyup" | "rotateydown" | "rotatezup" | "rotatezdown" => {
                // The entity's own angles change, as its `angles` key would: pitch (x) and roll
                // (z) turn it about its own axes, not the world's.
                let degrees = float(a) * if name.ends_with("up") { 1. } else { -1. };
                let pending = world.take_pending(id);
                match &name[6..7] {
                    "x" => pending.1.x += degrees,
                    "y" => pending.1.y += degrees,
                    _ => pending.1.z += degrees,
                }
                done
            }
            // To an angle, the short way round (assumed).
            "rotateyupto" | "rotateto" => {
                let now = script_angles(turned_by(world.ents[id].rotation, Vec3::ZERO));
                let goal = if name == "rotateto" { vector(a) } else { vec3(now.x, float(a), now.z) };
                let short = |d: f32| (d + 180.).rem_euclid(360.) - 180.;
                let by = goal - now;
                world.take_pending(id).1 += vec3(short(by.x), short(by.y), short(by.z));
                done
            }
            "rotatex" => {
                world.ents[id].spin.x = float(a);
                done
            }
            "rotatey" => {
                world.ents[id].spin.y = float(a);
                done
            }
            "rotatez" => {
                world.ents[id].spin.z = float(a);
                done
            }
            "origin" | "warp" => {
                if name == "origin" && args.is_empty() {
                    return Reply::Value(Value::Vector(world.ents[id].origin));
                }
                let goal = vector(a);
                if id == world.player {
                    world.player_warp = Some(goal);
                } else {
                    world.ents[id].origin = goal;
                    world.collision_dirty = true;
                }
                done
            }
            // At once, whatever move is under way (gamex86.dll `0x102e0388`). Only the tripwire
            // script asks for it, at the end of a track; the game's own tracks are all loops.
            "jumpto" => {
                let goal = match a {
                    Some(Value::Vector(at)) => Some(*at),
                    other => entity_arg(world, other).map(|e| world.ents[e].origin),
                };
                if let Some(goal) = goal {
                    let ent = &mut world.ents[id];
                    (ent.origin, ent.motion, ent.pending) = (goal, None, None);
                    world.collision_dirty = true;
                }
                done
            }
            "warpto" => {
                if let Some(goal) = entity_arg(world, a).map(|other| world.ents[other].origin) {
                    if id == world.player {
                        world.player_warp = Some(goal);
                    } else {
                        world.ents[id].origin = goal;
                        world.collision_dirty = true;
                    }
                }
                done
            }
            "angles" | "angle" => {
                let angles = if name == "angle" { vec3(0., float(a), 0.) } else { vector(a) };
                if !matches!(world.ents[id].class.as_str(), "player" | "cam") {
                    world.ents[id].rotation = Quat::from_rotation_z(angles.y.to_radians())
                        * Quat::from_rotation_y(angles.x.to_radians())
                        * Quat::from_rotation_x(angles.z.to_radians());
                }
                if world.ents[id].class == "camera_path" {
                    world.ents[id].keys.insert("angles".into(), format!("{} {} {}", angles.x, angles.y, angles.z));
                }
                done
            }
            "getorigin" => Reply::Value(Value::Vector(world.ents[id].origin)),
            // The player's body is turned as they look, but doesn't tilt.
            "getangles" if id == world.player => {
                let ahead = world.arsenal.forward;
                Reply::Value(Value::Vector(vec3(0., ahead.y.atan2(ahead.x).to_degrees().rem_euclid(360.), 0.)))
            }
            // `turn yaw time`: by this much. Every script gives no time, so it's done at once.
            "turn" if id == world.player => {
                let ahead = world.arsenal.forward;
                let pitch = -ahead.z.clamp(-1., 1.).asin().to_degrees();
                world.player_turn = Some((pitch, ahead.y.atan2(ahead.x).to_degrees() + float(a)));
                done
            }
            // `tag length entity`: whether a line that long ahead of the tag meets the entity
            // before anything else (gamex86.dll `0x101ee52c`).
            "tracehitsentity" => {
                let Some(target) = world.entity_arg(args.get(2)) else { return done };
                let now = world.time;
                let key = (id, text(a).to_ascii_lowercase());
                let beam = world.beams.entry(key).or_insert(Beam { length: 0., target, hits: false, asked: now });
                (beam.length, beam.target, beam.asked) = (float(args.get(1)), target, now);
                Reply::Value(Value::Float(f32::from(beam.hits)))
            }
            "getmodelname" => Reply::Value(Value::Str(world.ents[id].key("model").unwrap_or_default().to_owned())),
            "getvelocity" => {
                let e = &world.ents[id];
                Reply::Value(Value::Vector(e.actor.as_ref().and_then(|a| a.thrown).unwrap_or(e.velocity)))
            }
            // A living character flies off at it until it lands.
            "setvelocity" => {
                if let Some(actor) = &mut world.ents[id].actor {
                    actor.thrown = Some(vector(a));
                }
                done
            }
            "getangles" => Reply::Value(Value::Vector(script_angles(world.ents[id].rotation))),
            // Scripts compare `getTargetName()` with "$name"; the raw form has no `$`.
            "gettargetname" => Reply::Value(Value::Str(format!("${}", world.ents[id].name))),
            "getrawtargetname" => Reply::Value(Value::Str(world.ents[id].name.clone())),
            "getlastactivatingentity" => Reply::Value(world.ents[id].activator.map_or(Value::Null, Value::Entity)),
            "targetname" => {
                let new = text(a).to_ascii_lowercase();
                let old = std::mem::replace(&mut world.ents[id].name, new.clone());
                if let Some(list) = world.by_name.get_mut(&old) {
                    list.retain(|&i| i != id);
                }
                world.by_name.entry(new).or_default().push(id);
                done
            }
            "setfloatvar" | "setstringvar" | "setvectorvar" => {
                world.ents[id].vars.insert(text(a).to_ascii_lowercase(), args.get(1).cloned().unwrap_or(Value::Null));
                done
            }
            "getfloatvar" | "getstringvar" | "getvectorvar" => {
                let fallback = match name {
                    "getstringvar" => Value::Str(String::new()),
                    "getvectorvar" => Value::Vector(Vec3::ZERO),
                    _ => Value::Float(0.),
                };
                // A variable not set by a script comes from the map's key of that name, as the
                // `uservar1`..`4` keys the scripts read (a lift door's direction, say).
                let key = text(a).to_ascii_lowercase();
                let from_map = world.ents[id].keys.get(&key).map(|v| match &fallback {
                    Value::Str(_) => Value::Str(v.clone()),
                    Value::Vector(_) => {
                        let n = v.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>();
                        Value::Vector(if n.len() == 3 { Vec3::new(n[0], n[1], n[2]) } else { Vec3::ZERO })
                    }
                    _ => Value::Float(v.trim().parse().unwrap_or(0.)),
                });
                Reply::Value(world.ents[id].vars.get(&key).cloned().or(from_map).unwrap_or(fallback))
            }
            "bind" => {
                if let Some(parent) = entity_arg(world, a) {
                    let offset = world.ents[parent].rotation.inverse() * (world.ents[id].origin - world.ents[parent].origin);
                    world.ents[id].bound = Some((parent, offset));
                    world.ents[id].bound_turn = world.ents[parent].rotation;
                }
                done
            }
            // `attach parent bone`: it hangs from the bone, turning with it, and shows only while the
            // parent does (gamex86.dll `0x101d66c0`; the offsets, which no script gives, aren't
            // read). It stops being solid.
            "attach" => {
                if let Some(parent) = entity_arg(world, a) {
                    world.ents[id].bound = Some((parent, Vec3::ZERO));
                    world.ents[id].bound_bone = Some(text(args.get(1)));
                    world.ents[id].solid = false;
                    world.collision_dirty = true;
                }
                done
            }
            "setbloodmodel" | "bloodmodel" => {
                world.ents[id].keys.insert("bloodmodel".into(), text(a));
                done
            }
            "unbind" => {
                world.ents[id].bound = None;
                done
            }
            "lock" | "unlock" if world.vehicle.as_ref().is_some_and(|v| v.ent == id) => {
                if let Some(v) = &mut world.vehicle {
                    v.locked = name == "lock";
                }
                done
            }
            // `wait` on a trigger is the time between triggerings; on a door, how long it stays
            // open, -1 for good (gamex86.dll Door `0x10322a78`; m2's turbolift panels and the
            // crew quarters' doors). `noise` on a door is the sound it makes when used.
            "wait" if world.ents[id].volume.is_some() => {
                world.ents[id].delay = float(a).max(0.);
                done
            }
            "wait" | "noise" | "sound_locked" if world.ents[id].model.is_some() => {
                let model = world.ents[id].model.unwrap_or_default();
                world.events.push(if name == "wait" { Event::DoorWait(model, float(a)) } else { Event::DoorNoise(model, text(a).trim().to_owned()) });
                done
            }
            "lock" | "unlock" | "open" | "close" => {
                if let Some(model) = world.ents[id].model {
                    world.events.push(match name {
                        "lock" => Event::LockDoor(model, true),
                        "unlock" => Event::LockDoor(model, false),
                        "open" => Event::OpenDoor(model),
                        _ => Event::CloseDoor(model),
                    });
                }
                done
            }
            // `secret` and `3rdPerson` play through a script's camera, the player's body in view;
            // `none` ends it (gamex86.dll `0x102b35e6`). Kept where a save finds it.
            "forcemovetype" if id == world.player => {
                let kind = text(a).to_ascii_lowercase();
                if kind == "none" {
                    world.ents[id].keys.remove(MOVE_TYPE);
                } else {
                    world.ents[id].keys.insert(MOVE_TYPE.into(), kind);
                }
                done
            }
            // The player's model gives the sounds their body makes: pain, landing.
            "model" if id == world.player => {
                world.player_model = text(a);
                done
            }
            "playsound" => {
                let origin = world.ents[id].origin;
                world.events.push(Event::Sound(sound_path(&text(a)), origin));
                done
            }
            "loopsound" => {
                world.loops.insert(id, sound_path(&text(a)));
                done
            }
            // A one-shot sound can't be stopped once queued; `stopsound` ends a loop, as a lift's.
            "stoploopsound" | "stopsound" => {
                world.loops.remove(&id);
                done
            }
            "playdialog" => {
                let path = sound_path(&text(a));
                let length = self.assets.read(&path).ok().and_then(|b| sound_length(&b)).unwrap_or(2.);
                let world = &mut *self.world;
                world.ents[id].speaking_until = now + length;
                let origin = world.ents[id].origin;
                world.events.push(Event::Dialog(path, origin));
                done
            }
            "followpath" if world.ents[id].on_rails() => {
                if let Some(path) = entity_arg(world, a) {
                    if world.ents[path].path.is_empty() {
                        world.ents[path].path = world.chain_nodes(path);
                    }
                    // The other word it takes, a time to start from, no script gives.
                    let said = |word: &str| args.iter().skip(1).any(|v| text(Some(v)).eq_ignore_ascii_case(word));
                    let turning = if said("ignoreangles") {
                        Turning::Kept
                    } else if said("normalangles") {
                        Turning::Ahead
                    } else {
                        Turning::Path
                    };
                    world.ents[id].follow = Some(Following { rig: CameraRig::new(path), turning, round: said("loop") });
                }
                done
            }
            "watch" => {
                world.ents[id].watch = entity_arg(world, a);
                done
            }
            "follow" => {
                if let Some(path) = entity_arg(world, a) {
                    if world.ents[path].path.is_empty() || world.ents[path].class == "camera_path" {
                        world.ents[path].path = world.chain_nodes(path);
                    }
                    world.ents[id].camera = Some(CameraRig::new(path));
                    world.reach_camera_nodes(id);
                }
                done
            }
            // `orbit ( what [, watch] )`: round and round it. The ring is four points 128 units out, the
            // first ahead of what it watches, and 128 above unless `orbit_height` came before
            // (gamex86.dll `0x101914d8`, `0x1018f204`; both scripts that give a height give it
            // after, where it does nothing). (The game also keeps it from going through walls.)
            "orbit" => {
                const RING: f32 = 128.;
                if let Some(about) = entity_arg(world, a) {
                    let watch = entity_arg(world, args.get(1));
                    let facing = world.ents[watch.unwrap_or(about)].rotation;
                    let up = Vec3::Z * world.ents[id].orbit_height.unwrap_or(RING);
                    let node = |out: Vec3| PathNode { origin: facing * out * RING + up, angles: Vec3::ZERO, speed: 1., fov: 0., fade: None, thread: String::new(), watch: String::new() };
                    let e = &mut world.ents[id];
                    e.path = [Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y].map(node).to_vec();
                    e.camera = Some(CameraRig { about: Some(about), ..CameraRig::new(id) });
                    e.watch = watch;
                }
                done
            }
            "orbit_height" => {
                world.ents[id].orbit_height = Some(float(a));
                done
            }
            "useactorweapon" => {
                world.ents[id].weapon = Some(text(a));
                done
            }
            "getactiveweaponname" => {
                Reply::Value(Value::Str(world.ents[id].weapon.clone().unwrap_or_else(|| "None".into())))
            }
            "cut" => {
                if let Some(rig) = &mut world.ents[id].camera {
                    rig.at = PATH_START;
                    rig.passed = rig.passed.min(1);
                }
                done
            }
            "fov" => {
                if let Some(brain) = world.ents[id].actor.as_mut().and_then(|a| a.brain.as_mut()) {
                    brain.fov = float(a);
                }
                world.ents[id].fov = float(a);
                world.ents[id].fov_blend = None;
                done
            }
            "trigger" => {
                world.fire(id);
                done
            }
            // What a character's death sets off, kept as keys as the map would give them.
            "killthread" | "setgroupid" | "setnodeid" => {
                let value = if name == "setgroupid" || name == "setnodeid" { text(a).trim().parse::<f32>().map_or(text(a), |n| (n as i64).to_string()) } else { text(a) };
                world.ents[id].keys.insert(name.to_owned(), value);
                done
            }
            // The group keeps it, whoever of it is told and wherever that one goes after
            // (gamex86.dll `0x100bb4a0`, `0x1023d4ec`).
            "groupdeaththread" => {
                if let Some(group) = world.ents[id].key("setgroupid").filter(|g| !g.is_empty()).map(str::to_owned) {
                    world.group_threads.insert(group, text(a));
                }
                done
            }
            // `projectileattackentity ( tiki , target [, angle , life] )`: a projectile straight at
            // the target or, given an angle, lobbed at it (gamex86.dll `0x101ddfcc`).
            "projectileattackentity" => {
                let Some(target) = entity_arg(world, args.get(1)).filter(|t| *t != id && !world.ents[*t].removed) else { return done };
                let (from, to) = (world.ents[id].origin, world.middle_of(target));
                let ahead = (to - from).normalize_or_zero();
                match args.get(2).map(|v| float(Some(v))) {
                    Some(angle) => super::arsenal::launch_lobbed(world, self.assets, &text(a), from, to, id, angle, args.get(3).map(|v| float(Some(v)))),
                    None if ahead != Vec3::ZERO => super::arsenal::launch(world, self.assets, &text(a), from, ahead, id),
                    None => {}
                }
                done
            }
            // The same group as `setgroupid` (one handler, gamex86.dll `0x10102ca8`). Definitions
            // give -1 for no group (assumed).
            "groupnumber" => {
                let group = float(a) as i64;
                if group < 0 {
                    world.ents[id].keys.remove("setgroupid");
                } else {
                    world.ents[id].keys.insert("setgroupid".into(), group.to_string());
                }
                done
            }
            // The rest of the line is a command for everyone in its group (gamex86.dll
            // `0x100ed470`), itself included (assumed).
            "sendeventtogroup" => {
                let command = text(a).to_ascii_lowercase();
                // One passing it on again would never end.
                if command.is_empty() || command == "sendeventtogroup" {
                    return done;
                }
                for member in world.group_of(id) {
                    let _ = self.method(current, member, &command, args.get(1..).unwrap_or_default());
                }
                done
            }
            // Its whole group changes sides (gamex86.dll `0x100bc5d8`): m10l1's alarm.
            "groupactortype" => {
                for member in world.group_of(id) {
                    if let Some(actor) = &mut world.ents[member].actor {
                        actor.actor_type = text(a).to_ascii_lowercase();
                    }
                }
                done
            }
            // From now on this spawner gives nothing while someone stands in its spot
            // (gamex86.dll `0x1030c1dc` only sets the flag).
            "checkforspace" => {
                world.ents[id].keys.insert("checkforspace".into(), "1".into());
                done
            }
            // A spawner is told what to spawn and what to say to it on spawning.
            "modelname" | "spawntargetname" => {
                world.ents[id].keys.insert(name.to_owned(), text(a));
                done
            }
            "setspawnkeyvalue" | "setspawngroupid" | "setspawngroupdeaththread" | "setspawnmasterstatemap" => {
                let (key, value) = match name {
                    "setspawnkeyvalue" => (text(a).to_ascii_lowercase(), text(args.get(1))),
                    "setspawngroupid" => ("setgroupid".to_owned(), text(a)),
                    "setspawngroupdeaththread" => ("groupdeaththread".to_owned(), text(a)),
                    _ => ("statemap".to_owned(), text(a)),
                };
                world.ents[id].keys.insert(format!("{}{key}", super::acting::SPAWN_KEY), value);
                done
            }
            "spawnnow" => Reply::Value(super::acting::spawn_from(world, self.assets, id).map_or(Value::Null, Value::Entity)),
            "spawnspot" => {
                world.ents[id].keys.insert("spawnspot".into(), text(a));
                done
            }
            // A level change's map, set by a script (the turbolift points its deck's
            // `trigger_changelevel` at the next deck).
            "map" => {
                world.ents[id].keys.insert("map".into(), text(a));
                done
            }
            _ => {
                let _ = current;
                self.other(name)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn branch_dialogs_give_their_question_and_options_and_a_choice_clears_them() {
        let text = "BRANCHDIALOG\r\n// option \"x\" y\r\nbranchdialog Talk\r\n{\r\n\tquestion \"$$Q$$\"\r\n\toption \"$$A$$\"  threadA\r\n\toption\t\"$$B$$\" threadB // note\r\n}\r\n";
        let found = parse_branches(text);
        let b = &found["talk"];
        assert_eq!(b.question, "$$Q$$");
        assert_eq!(b.options, [("$$A$$".to_owned(), "threadA".to_owned()), ("$$B$$".to_owned(), "threadB".to_owned())]);
        let mut w = World { branch: Some(b.clone()), ..Default::default() };
        assert_eq!(w.choose(2).as_deref(), Some("threadB"));
        assert!(w.branch.is_none());
        w.branch = Some(b.clone());
        w.run_thread("threada");
        assert!(w.branch.is_none(), "the player's click runs the thread, which makes the choice");
    }
    fn ent(name: &str) -> Ent {
        Ent { name: name.into(), solid: true, triggerable: true, move_time: 1., rotation: Quat::IDENTITY, ..Default::default() }
    }
    fn world() -> World {
        let mut w = World::default();
        w.player = w.add(ent("player"));
        w
    }
    #[test]
    fn a_viewscreen_shows_the_camera_it_was_last_given() {
        let mut w = World::default();
        let ent = |name: &str, class: &str, target: &str, origin: Vec3| Ent { name: name.into(), class: class.into(), target: target.into(), origin, start_origin: origin, rotation: Quat::IDENTITY, ..Default::default() };
        w.add_named(ent("screen", "portal_surface", "ships", vec3(1., 0., 0.)));
        w.add_named(ent("ships", "portal_camera", "mark", vec3(0., 100., 0.)));
        w.add_named(ent("mark", "info_notnull", "", vec3(0., 50., 0.)));
        let krindo = w.add_named(ent("krindo", "portal_camera", "", vec3(9., 9., 9.)));
        w.ents[krindo].keys.insert("angles".into(), "0 90.180".into());
        assert_eq!(w.portal_links(), [(vec3(1., 0., 0.), vec3(0., 100., 0.), vec3(0., -1., 0.))]);
        w.ents[0].target = "krindo".into();
        let (_, at, way) = w.portal_links()[0];
        assert_eq!(at, vec3(9., 9., 9.));
        assert!(way.distance(Vec3::Y) < 0.01, "{way}");
    }

    #[test]
    fn a_bound_thing_turned_by_a_script_keeps_following_what_it_is_bound_to() {
        let mut w = world();
        let cart = w.add(ent("cart"));
        let body = w.add(ent("body"));
        w.ents[body].origin = vec3(10., 0., 0.);
        w.ents[body].bound = Some((cart, vec3(10., 0., 0.)));
        w.ents[cart].move_time = 2.;
        w.take_pending(cart).0 += Vec3::Y * 100.;
        // The body tips over (a turn, no move) while the cart runs on.
        w.ents[body].move_time = 0.5;
        w.take_pending(body).1 += vec3(0., 0., -30.);
        for _ in 0..25 {
            w.tick(0.1, Vec3::ZERO, false);
        }
        assert!((w.ents[body].origin - vec3(10., 100., 0.)).length() < 0.5, "{}", w.ents[body].origin);
        assert!(w.ents[body].motion.is_none());
    }
    /// m3l1a's gravity unit slid over the player in one long frame, who then never got out.
    #[test]
    fn a_body_something_solid_has_moved_into_is_pushed_out_where_there_is_room() {
        let mut w = world();
        let unit = w.add(ent("unit"));
        w.ents[unit].solid = true;
        w.ents[unit].collider = Some(Collider::box_bounds(vec3(-40., -40., -60.), vec3(40., 0., 60.)));
        let inside = vec3(0., 7., -36.);
        let to = w.pushed_out(inside, |_| true).unwrap();
        assert!((to.y - 15.).abs() < 0.1 && to.x == 0. && to.z == -36., "{to}");
        assert_eq!(w.pushed_out(inside, |_| false), None, "never into a wall");
        assert_eq!(w.pushed_out(vec3(0., 20., -36.), |_| true), None, "clear of it already");
        w.ents[unit].solid = false;
        assert_eq!(w.pushed_out(inside, |_| true), None);
    }
    #[test]
    fn queued_moves_add_up_and_take_the_set_time() {
        let mut w = world();
        let id = w.add(ent("lift"));
        w.ents[id].move_time = 2.;
        w.take_pending(id).0 += Vec3::Z * 10.;
        w.take_pending(id).0 += Vec3::X * 4.;
        assert!(w.busy(id));
        w.tick(0.001, Vec3::ZERO, false);
        w.tick(1., Vec3::ZERO, false);
        assert!((w.ents[id].origin - vec3(2., 0., 5.)).length() < 0.1);
        w.tick(1.1, Vec3::ZERO, false);
        assert_eq!(w.ents[id].origin, vec3(4., 0., 10.));
        assert!(!w.busy(id));
    }
    #[test]
    fn a_long_move_made_of_short_ones_takes_as_long_at_any_frame_rate() {
        for rate in [100., 30., 14.] {
            let mut w = World::default();
            w.player = w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
            let lift = w.add_named(Ent { name: "lift".into(), class: "script_object".into(), move_time: 0.1, ..Default::default() });
            let (mut given, mut end) = (0, 0.);
            while given < 80 || w.moved_by_script(lift) {
                // As a script does: the next step once the last has ended.
                if !w.moved_by_script(lift) {
                    w.ents[lift].pending = Some((vec3(0., 0., -17.), Vec3::ZERO));
                    given += 1;
                }
                w.tick(1. / rate, Vec3::ZERO, false);
                end += 1. / rate;
            }
            assert!((w.ents[lift].origin.z + 1360.).abs() < 0.1);
            assert!((end - 8.).abs() < 0.2, "{end} s at {rate} frames a second");
        }
    }

    #[test]
    fn a_bound_entity_follows_its_parent() {
        let mut w = world();
        let parent = w.add(ent("p"));
        let child = w.add(ent("c"));
        w.ents[child].origin = vec3(5., 0., 0.);
        w.ents[child].bound = Some((parent, vec3(5., 0., 0.)));
        w.ents[parent].move_time = 0.5;
        w.take_pending(parent).0 = Vec3::Z * 8.;
        w.tick(0.001, Vec3::ZERO, false);
        w.tick(1., Vec3::ZERO, false);
        assert!((w.ents[child].origin - vec3(5., 0., 8.)).length() < 0.01);
    }
    #[test]
    fn a_place_in_a_hurt_trigger_is_known_as_harmful() {
        let mut w = world();
        let lava = volume(&mut w, "trigger_hurt", "");
        assert!(w.harmful_at(Vec3::ZERO) && !w.harmful_at(vec3(100., 0., 0.)));
        w.ents[lava].triggerable = false;
        assert!(!w.harmful_at(Vec3::ZERO), "a vent that is off");
        w.ents[lava].triggerable = true;
        w.ents[lava].keys.insert("spawnflags".into(), "4".into());
        assert!(!w.harmful_at(Vec3::ZERO), "characters only");
    }
    fn volume(w: &mut World, class: &str, thread: &str) -> usize {
        let mut e = ent("v");
        e.class = class.into();
        e.thread = thread.into();
        e.volume = Some((Vec3::splat(-40.), Vec3::splat(40.)));
        e.delay = 1.;
        e.once = class == "trigger_once";
        w.add(e)
    }
    #[test]
    fn push_triggers_throw_toward_their_target_or_blow_along_their_angles() {
        let mut w = world();
        let pad = volume(&mut w, "trigger_pushany", "");
        w.ents[pad].keys.insert("target".into(), "spot".into());
        let mut spot = ent("spot");
        spot.origin = vec3(0., 224., 12.);
        w.add_named(spot);
        let Some(Push::Throw(v)) = w.push_at(Vec3::ZERO, 92., PLAYERS) else { panic!("no throw") };
        // At the top of its arc over the target.
        let time = v.z / crate::movement::GRAVITY;
        assert!((v.y * time - 224.).abs() < 1. && v.x.abs() < 0.01, "{v}");
        assert!(w.push_at(vec3(0., 0., 200.), 92., PLAYERS).is_none(), "above it");
        let edge = w.ents[pad].volume.unwrap().1.x;
        assert!(w.push_at(vec3(edge + 10., 0., 0.), 92., PLAYERS).is_some(), "its edge over the pad");
        assert!(w.push_at(vec3(edge + 20., 0., 0.), 92., PLAYERS).is_none(), "beside it");
        w.ents[pad].keys.remove("target");
        w.ents[pad].keys.insert("angles".into(), "-15 270 0".into());
        w.ents[pad].keys.insert("speed".into(), "800".into());
        let Some(Push::Blow(v)) = w.push_at(Vec3::ZERO, 92., PLAYERS) else { panic!("no blow") };
        assert!((v.length() - 800.).abs() < 0.1 && v.y < -700. && v.z > 100., "{v}");
        w.ents[pad].keys.insert("spawnflags".into(), "20".into());
        assert!(w.push_at(Vec3::ZERO, 92., PLAYERS).is_none(), "only characters");
        assert!(w.push_at(Vec3::ZERO, 92., CHARACTERS).is_some());
    }
    #[test]
    fn a_triggers_spawnflags_say_whom_it_answers_to() {
        let who = |class: &str, flags: &str| {
            let mut e = ent("t");
            e.class = class.into();
            e.keys.insert("spawnflags".into(), flags.into());
            e.answers_to(crate::games::active().rules.classes)
        };
        assert_eq!(who("trigger_once", "0"), PLAYERS);
        assert_eq!(who("trigger_multiple", "12"), CHARACTERS, "4 keeps the player out");
        assert_eq!(who("trigger_multiple", "8.000000"), PLAYERS | CHARACTERS);
        assert_eq!(who("trigger_once", "44"), CHARACTERS | SCRIPT_OBJECTS);
        assert_eq!(who("trigger_multiple", "9"), 0, "1 leaves nothing to touch");
        assert_eq!(who("trigger_changelevel", "1"), PLAYERS);
        assert_eq!(who("trigger_hurt", "8"), PLAYERS);
        assert_eq!(who("trigger_hurt", "4"), CHARACTERS);
        assert_eq!(who("trigger_pushany", "4") & (PLAYERS | CHARACTERS), CHARACTERS);
    }
    #[test]
    fn script_objects_set_off_their_triggers_once_told_to() {
        let mut w = world();
        let bridge = volume(&mut w, "trigger_once", "blow");
        w.ents[bridge].keys.insert("spawnflags".into(), "36".into());
        let mut e = ent("chewer");
        e.class = "script_model".into();
        let chewer = w.add(e);
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "neither the player nor a thing not told to");
        w.ents[chewer].touches_triggers = true;
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.take_threads(), [("blow".to_string(), Some(bridge))]);
    }
    #[test]
    fn a_script_turns_on_the_light_an_entity_carries() {
        let mut w = World::default();
        w.time = 1.;
        w.ents.push(Ent { origin: vec3(1., 2., 3.), ..Default::default() });
        assert!(super::super::fx::lights(&w).is_empty());
        w.ents[0].light = Lamp { on: true, color: Vec3::X, radius: 128. };
        let lights = super::super::fx::lights(&w);
        assert_eq!((lights.len(), lights[0].position, lights[0].color, lights[0].radius), (1, vec3(1., 2., 3.), Vec3::X, 128.));
        w.ents[0].removed = true;
        assert!(super::super::fx::lights(&w).is_empty());
    }
    #[test]
    fn a_puzzle_with_no_time_waits_for_its_own_screen_unless_holding_solves_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = World { plays_puzzles: true, ..World::default() };
        let keys = [("puzzleobject_itemtouse", "Tricorder"), ("puzzleobject_itemusedthread", "used"), ("puzzleobject_canceledthread", "lost"), ("puzzleobject_solvedthread", "won")];
        let puzzle = Ent { class: "puzzle_object".into(), keys: keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), ..Default::default() };
        let id = w.add(puzzle);
        w.tick_puzzle(5., Vec3::ZERO, true, true, None);
        assert!(w.puzzle.is_none() && !w.puzzle_open(id));
        assert_eq!(w.start_threads.last().map(|t| t.0.as_str()), Some("used"));
        // Holding on does nothing more; giving up lets it be tried again.
        w.tick_puzzle(5., Vec3::ZERO, false, true, None);
        assert_eq!(w.start_threads.len(), 1);
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "puzzleobject_canceled", &[]);
        assert!(w.puzzle_open(id));
        // On a skill it is made easier in, holding is all it takes too.
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "becomemodbarinskill", &[Value::Float(0.)]);
        for (skill, held) in [(1., None), (0., Some(2.))] {
            w.skill = skill;
            assert_eq!(w.held_for(id), held);
        }
        w.ents[id].keys.remove("becomemodbarinskill");
        // With the setting off, holding solves it.
        w.plays_puzzles = false;
        w.tick_puzzle(1., Vec3::ZERO, true, true, None);
        w.tick_puzzle(9., Vec3::ZERO, false, true, None);
        assert_eq!(w.start_threads.last().map(|t| t.0.as_str()), Some("won"));
    }
    #[test]
    fn a_hurt_trigger_harms_whoever_stands_in_it() {
        let mut w = world();
        w.player_health = 100.;
        let steam = volume(&mut w, "trigger_hurt", "");
        w.ents[steam].delay = 0.2;
        w.tick(0.1, vec3(500., 0., 0.), false);
        assert_eq!(w.player_health, 100.);
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.player_health, 90., "10 without a `damage`");
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.player_health, 90., "not again within its wait");
        w.ents[steam].keys.insert("damage".into(), "5".into());
        w.tick(0.2, Vec3::ZERO, false);
        assert_eq!(w.player_health, 85.);
        w.ents[steam].keys.insert("spawnflags".into(), "4".into());
        w.tick(1., Vec3::ZERO, false);
        assert_eq!(w.player_health, 85., "for characters only");
    }
    #[test]
    fn scripts_read_angles_from_0_to_360() {
        let a = script_angles(Quat::from_rotation_x(-5f32.to_radians()));
        assert!((a.z - 355.).abs() < 0.01 && a.x == 0. && a.y == 0., "{a}");
        let a = script_angles(Quat::from_rotation_z(-90f32.to_radians()));
        assert!((a.y - 270.).abs() < 0.01, "{a}");
    }

    #[test]
    fn a_pitch_turn_is_about_the_entitys_own_axis() {
        // A ramp facing west (yaw 180 here, -90 in m3's shuttle) pitched down 18: its back end,
        // behind it, comes down, whichever way it faces.
        for yaw in [0f32, -90., 180.] {
            let start = Quat::from_rotation_z(yaw.to_radians());
            let turned = turned_by(start, vec3(-18., 0., 0.));
            let back = turned * vec3(-380., 0., 0.);
            assert!((back.z + 380. * 18f32.to_radians().sin()).abs() < 0.5, "yaw {yaw}: {back}");
            assert!(((turned * Vec3::X).truncate().normalize() - (start * Vec3::X).truncate()).length() < 1e-4, "still facing the same way");
        }
        assert_eq!(turned_by(Quat::IDENTITY, Vec3::ZERO), Quat::IDENTITY);
    }

    #[test]
    fn a_vehicle_with_no_inventory_keeps_the_player_to_its_weapon() {
        let mut w = World::default();
        w.arsenal.weapons = vec![std::rc::Rc::new(Default::default()), std::rc::Rc::new(Default::default())];
        w.arsenal.choose(1);
        w.vehicle = Some(super::super::vehicle::Vehicle { no_inventory: true, ..Default::default() });
        w.player_switch_weapon(1, None);
        w.player_switch_weapon(0, Some(0));
        assert_eq!(w.arsenal.current, Some(1));
        w.vehicle.as_mut().unwrap().no_inventory = false;
        w.player_switch_weapon(0, Some(0));
        assert_eq!(w.arsenal.current, Some(0));
        w.vehicle = None;
        w.player_switch_weapon(1, None);
        assert_eq!(w.arsenal.current, Some(1));
    }

    #[test]
    fn a_locked_vehicle_keeps_the_player_in_until_unlocked() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let turret = w.add(ent("turret"));
        w.vehicle = Some(super::super::vehicle::Vehicle { ent: turret, yaw: 180., ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(turret), "lock", &[]);
        assert!(w.vehicle.as_ref().unwrap().locked);
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(turret), "unlock", &[]);
        assert!(!w.vehicle.as_ref().unwrap().locked);
        w.leave_vehicle();
        assert!(w.vehicle.is_none());
    }
    #[test]
    fn firing_one_door_leaf_opens_the_others_of_its_name() {
        let mut w = world();
        let leaf = |w: &mut World, model: usize, flags: &str| {
            let mut e = ent("lift_doors");
            e.class = "func_door".into();
            e.model = Some(model);
            e.keys.insert("spawnflags".into(), flags.into());
            w.add(e)
        };
        let a = leaf(&mut w, 3, "0");
        leaf(&mut w, 4, "0");
        w.fire(a);
        let opened = w.events.iter().filter(|e| matches!(e, Event::FireDoor(_))).count();
        assert_eq!(opened, 2);
        w.events.clear();
        let c = leaf(&mut w, 5, "4");
        w.fire(c);
        assert_eq!(w.events.iter().filter(|e| matches!(e, Event::FireDoor(_))).count(), 1, "spawnflag 4 keeps a leaf alone");
    }
    #[test]
    fn a_spawner_does_not_set_off_what_it_targets() {
        let mut w = world();
        let mut spawner = |name: &str, target: &str| {
            w.add_named(Ent { name: name.into(), target: target.into(), class: "func_spawnoutofsight".into(), triggerable: true, ..Default::default() })
        };
        let first = spawner("first", "second");
        spawner("second", "");
        w.fire(first);
        assert_eq!(w.spawn_requests, vec![first]);
    }
    #[test]
    fn map_keys_notsolid_and_hide_start_a_brush_that_way() {
        let mut map = Bsp::two_boxes();
        let brush = |name: &str, key: Option<&str>| {
            let mut e = BTreeMap::from([
                ("classname".to_owned(), "script_object".to_owned()),
                ("model".to_owned(), "*1".to_owned()),
                ("targetname".to_owned(), name.to_owned()),
            ]);
            if let Some(k) = key {
                e.insert(k.to_owned(), "1".to_owned());
            }
            e
        };
        map.entities = vec![brush("clip", Some("notsolid")), brush("light", Some("hide")), brush("wall", None)];
        let w = World::new(&map);
        let get = |n: &str| &w.ents[w.all_named(n)[0]];
        assert!(!get("clip").solid && !get("clip").hidden);
        assert!(get("light").hidden && get("light").solid);
        assert!(get("wall").solid && !get("wall").hidden);
    }
    #[test]
    fn spawn_flag_1_starts_script_objects_and_models_not_solid() {
        let mut map = Bsp::two_boxes();
        let thing = |class: &str, flags: &str| {
            [("classname", class), ("targetname", "it"), ("spawnflags", flags)].map(|(k, v)| (k.to_owned(), v.to_owned())).into()
        };
        for (class, flags, solid) in [("script_object", "1", false), ("script_model", "3", false), ("script_model", "2", true), ("func_plat", "1", true)] {
            map.entities = vec![thing(class, flags)];
            let w = World::new(&map);
            assert_eq!(w.ents[w.all_named("it")[0]].solid, solid, "{class} {flags}");
        }
    }
    #[test]
    fn a_once_trigger_fires_once_and_a_multiple_waits_between_firings() {
        let mut w = world();
        let once = volume(&mut w, "trigger_once", "first");
        w.tick(0.1, Vec3::ZERO, false);
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.take_threads(), [("first".to_string(), Some(once))]);
        let many = volume(&mut w, "trigger_multiple", "again");
        w.ents[once].removed = true;
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.take_threads().len(), 1);
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "fired during its wait");
        w.tick(1., Vec3::ZERO, false);
        assert_eq!(w.take_threads(), [("again".to_string(), Some(many))]);
    }
    #[test]
    fn an_entry_and_exit_trigger_starts_one_thread_each_way() {
        let mut w = world();
        let room = volume(&mut w, "trigger_EntryAndExit", "never");
        w.ents[room].keys.insert("entryThread".into(), "arm".into());
        w.ents[room].keys.insert("exitthread".into(), "disarm".into());
        w.tick(0.1, vec3(500., 0., 0.), false);
        assert!(w.take_threads().is_empty(), "starting outside isn't leaving");
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.take_threads(), [("arm".to_string(), Some(room))]);
        w.tick(5., Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "staying does nothing");
        w.tick(0.1, vec3(500., 0., 0.), false);
        assert_eq!(w.take_threads(), [("disarm".to_string(), Some(room))]);
    }
    #[test]
    fn a_call_volume_waits_for_everyone_it_names() {
        let mut w = world();
        let lift = volume(&mut w, "trigger_volume_callvolume", "go");
        w.ents[lift].keys.insert("RequiredEntity".into(), "Chell".into());
        w.ents[lift].require("$telsia");
        w.ents[lift].require("chell");
        assert_eq!(w.ents[lift].required(), ["chell", "telsia"]);
        let chell = w.add(ent("chell"));
        let telsia = w.add(ent("telsia"));
        w.ents[chell].origin = vec3(500., 0., 0.);
        w.ents[telsia].origin = vec3(500., 0., 0.);
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "went with no one aboard");
        assert_eq!(w.call_volume_for(chell), Some(lift), "the player is aboard, so she is called");
        w.ents[chell].origin = Vec3::ZERO;
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "went without telsia");
        w.ents[telsia].origin = vec3(10., 10., 0.);
        w.tick(0.1, Vec3::ZERO, false);
        assert_eq!(w.take_threads(), [("go".to_string(), Some(lift))]);
        w.tick(0.1, vec3(500., 0., 0.), false);
        assert_eq!(w.call_volume_for(chell), None, "the player has left");
    }
    #[test]
    fn a_use_trigger_needs_the_use_key_and_nottriggerable_stops_everything() {
        let mut w = world();
        let id = volume(&mut w, "trigger_use", "press");
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty());
        w.ents[id].triggerable = false;
        w.tick(0.1, Vec3::ZERO, true);
        assert!(w.take_threads().is_empty());
        w.ents[id].triggerable = true;
        w.tick(0.1, Vec3::ZERO, true);
        assert_eq!(w.take_threads().len(), 1);
    }
    #[test]
    fn a_hidden_switch_works_while_it_is_solid() {
        let mut w = world();
        let id = w.add_named(Ent { name: "switch".into(), class: "script_object".into(), on_use: "press".into(), hidden: true, ..Default::default() });
        w.ents[id].origin = vec3(40., 0., 80.);
        for (solid, pressed) in [(true, 1), (false, 0)] {
            w.ents[id].solid = solid;
            w.tick(0.1, Vec3::ZERO, true);
            assert_eq!(w.take_threads().len(), pressed, "solid {solid}");
        }
    }
    #[test]
    fn of_two_switches_in_reach_only_the_one_faced_is_pressed() {
        // The buttons on either side of m3l2's bridge door.
        let mut w = world();
        let [west, south] = [vec3(-1408., 3868., 68.), vec3(-1356., 3784., 68.)].map(|at| {
            let id = volume(&mut w, "trigger_use", "press");
            let half = vec3(8., 8., 12.);
            w.ents[id].volume = Some((at - half, at + half));
            id
        });
        let feet = vec3(-1341., 3851., 0.);
        let eye = feet + Vec3::Z * crate::games::active().eye;
        for id in [west, south] {
            let (lo, hi) = w.ents[id].volume.unwrap();
            w.arsenal.forward = ((lo + hi) * 0.5 - eye).normalize();
            w.tick(2., feet, true);
            assert_eq!(w.take_threads(), [("press".to_string(), Some(id))]);
        }
    }
    #[test]
    fn a_switch_in_line_with_the_view_answers_from_as_far_as_the_original_lets_it() {
        // The panel that stops the air rushing out in m4l1a, from the wall beside it: 66 units off.
        let mut w = world();
        let id = volume(&mut w, "trigger_useonce", "stop");
        w.ents[id].volume = Some((vec3(-868., 9284., 104.), vec3(-844., 9340., 128.)));
        let feet = vec3(-934., 9295., 64.);
        let eye = feet + Vec3::Z * crate::games::active().eye;
        w.arsenal.forward = -Vec3::X;
        w.tick(0.1, feet, true);
        assert!(w.take_threads().is_empty(), "facing away, only what is close by answers");
        w.arsenal.forward = (vec3(-856., 9312., 116.) - eye).normalize();
        w.tick(0.1, feet - Vec3::X * 20., true);
        assert!(w.take_threads().is_empty(), "too far");
        w.tick(0.1, feet, true);
        assert_eq!(w.take_threads(), [("stop".to_string(), Some(id))]);
    }
    #[test]
    fn a_changelevel_names_its_spawn_spot_and_the_player_arrives_there() {
        let mut w = world();
        let mut b = ent("out");
        b.class = "trigger_changelevel".into();
        b.keys.insert("map".into(), "m2".into());
        let b = w.add(b);
        let mut assets = crate::assets::Assets::fixture();
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(b), "spawnspot", &[Value::Str("fromM1".into())]);
        // A script can point it at another map, as a turbolift does.
        binding.command(None, Some(b), "map", &[Value::Str("m3".into())]);
        w.fire(b);
        assert_eq!(w.next_level.as_deref(), Some("m3$fromM1"));
        // The next level: two starts, the default one and a named one with its own thread.
        let mut next = world();
        for (name, z, thread) in [("", 0., "plain"), ("fromm1", 100., "arrived")] {
            let mut s = ent(name);
            s.class = "info_player_start".into();
            s.origin = Vec3::Z * z;
            s.thread = thread.into();
            s.keys.insert("angle".into(), "90".into());
            if !name.is_empty() {
                s.keys.insert("targetname".into(), name.into());
            }
            next.add(s);
        }
        let (eye, yaw) = next.arrive("fromM1").unwrap();
        assert_eq!(eye.z, 148.);
        assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert_eq!(next.take_threads().iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["arrived"]);
        assert_eq!(next.arrive("nowhere").unwrap().0.z, 48., "an unknown spot is the default start");
        assert_eq!(next.take_threads()[0].0, "plain");
    }
    #[test]
    fn a_loop_lasts_until_stopped_and_target_names_carry_their_dollar() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let sparks = w.add(ent("sparks"));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(sparks), "loopsound", &[Value::Str("Sound\\Fritz.wav".into())]);
        assert_eq!(binding.world.loops.get(&sparks).map(String::as_str), Some("sound/fritz.wav"));
        let name = binding.command(None, Some(sparks), "gettargetname", &[]);
        assert!(matches!(name, Reply::Value(Value::Str(n)) if n == "$sparks"));
        binding.command(None, Some(sparks), "stopsound", &[]);
        assert!(binding.world.loops.is_empty());
    }
    #[test]
    fn a_second_moveto_on_the_way_does_not_overshoot() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let lift = w.add(ent("lift"));
        w.ents[lift].move_time = 2.;
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(lift), "moveto", &[Value::Vector(vec3(0., 0., -100.))]);
        w.tick(0.1, Vec3::ZERO, false);
        w.tick(1., Vec3::ZERO, false);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(lift), "moveto", &[Value::Vector(vec3(0., 0., -100.))]);
        for _ in 0..50 {
            w.tick(0.1, Vec3::ZERO, false);
        }
        assert_eq!(w.ents[lift].origin, vec3(0., 0., -100.));
    }
    #[test]
    fn a_forced_move_type_lasts_until_none() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let me = w.player;
        let mut force = |w: &mut World, kind: &str| {
            Binding { world: w, assets: &mut assets }.command(None, Some(me), "forcemovetype", &[Value::Str(kind.into())]);
        };
        force(&mut w, "3rdPerson");
        assert_eq!(w.ents[me].key(MOVE_TYPE), Some("3rdperson"));
        force(&mut w, "none");
        assert_eq!(w.ents[me].key(MOVE_TYPE), None);
    }
    #[test]
    fn a_gravity_point_draws_the_player_only_while_it_works() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut e = ent("sucker");
        e.class = GRAVITY_POINT.into();
        for (k, v) in [("spawnflags", "5"), ("speed", "100"), ("radius", "384")] {
            e.keys.insert(k.into(), v.into());
        }
        let hole = w.add(e);
        let empty = crate::collision::World::fixture(&[]);
        let pulled = |w: &World, from: f32| {
            let mut v = Vec3::ZERO;
            for _ in 0..20 {
                crate::traversal::current::draw(&w.gravity_paths(|_| false), &empty, vec3(from, 0., 0.), &mut v, 0.05);
            }
            v
        };
        let mut run = |w: &mut World, name: &str, a: &[Value]| {
            Binding { world: w, assets: &mut assets }.command(None, Some(hole), name, a);
        };
        assert_eq!(pulled(&w, 300.), vec3(-200., 0., 0.), "towards it, up to its top speed");
        assert_eq!(pulled(&w, 400.), Vec3::ZERO, "out of its reach");
        run(&mut w, "deactivate", &[]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "activate", &[]);
        run(&mut w, "radius", &[Value::Float(0.)]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "radius", &[Value::Float(1024.)]);
        assert_eq!(pulled(&w, 1000.), vec3(-200., 0., 0.));
        // As an older save has it, then as a script next sets it.
        w.ents[hole].keys.remove(ACTIVE);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "radius", &[Value::Float(666.)]);
        assert_eq!(pulled(&w, 300.), vec3(-200., 0., 0.));
        run(&mut w, "remove", &[]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
    }
    #[test]
    fn removing_a_door_by_name_takes_every_leaf_of_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let leaves = [7, 113].map(|model| w.add(Ent { class: "func_door".into(), model: Some(model), ..ent("doors") }));
        assert!([7, 113].iter().all(|&m| w.door(m).is_some_and(|e| e.solid && !e.removed)));
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(leaves[0]), "remove", &[]);
        assert!([7, 113].iter().all(|&m| w.door(m).is_some_and(|e| e.removed)));
        assert!(w.collision_dirty && w.door(8).is_none());
    }
    #[test]
    fn a_thing_told_to_jump_is_there_at_once_with_what_is_bound_to_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let track = w.add(ent("track"));
        let wire = w.add(ent("wire"));
        w.ents[wire].bound = Some((track, vec3(0., 0., 8.)));
        let start = w.add(ent("start"));
        w.ents[start].origin = vec3(100., 0., 0.);
        let mut run = |w: &mut World, name: &str, a: Value| {
            Binding { world: w, assets: &mut assets }.command(None, Some(track), name, &[a]);
            w.tick(0.05, Vec3::ZERO, false);
        };
        run(&mut w, "moveto", Value::Vector(vec3(-500., 0., 0.)));
        run(&mut w, "jumpto", Value::Str("$start".into()));
        assert_eq!((w.ents[track].origin, w.ents[wire].origin), (vec3(100., 0., 0.), vec3(100., 0., 8.)));
        assert!(!w.busy(track), "the move under way is over");
    }
    #[test]
    fn a_thing_follows_a_path_to_its_end_and_a_trigger_breaks_when_shot() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut a = ent("a");
        a.target = "b".into();
        let a = w.add(a);
        let mut b = ent("b");
        b.start_origin = vec3(100., 0., 0.);
        w.add(b);
        let skeet = w.add(ent("skeet"));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(skeet), "followpath", &[Value::Entity(a)]);
        w.tick(1.5, Vec3::ZERO, false);
        assert!((w.ents[skeet].origin.x - 50.).abs() < 1., "half way at 1.5 s: {}", w.ents[skeet].origin);
        assert!(w.busy(skeet));
        // It is done a step before the curve is, five sixths of the way into its last node.
        w.tick(0.55, Vec3::ZERO, false);
        assert!(!w.busy(skeet) && (w.ents[skeet].origin.x - 84.6).abs() < 2., "{}", w.ents[skeet].origin);
        // A crack: a trigger that goes off when destroyed, removing what it kills.
        let crack = w.add(ent("crack"));
        let mut t = ent("");
        t.class = "trigger_once".into();
        t.thread = "counted".into();
        t.volume = Some((Vec3::splat(-10.), Vec3::splat(10.)));
        t.durability = Some(25.);
        t.keys.insert("triggerondeath".into(), "1".into());
        t.keys.insert("killtarget".into(), "crack".into());
        let t = w.add(t);
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "standing in it does nothing");
        w.hurt(t, 30., Some(0));
        assert_eq!(w.take_threads()[0].0, "counted");
        assert!(w.ents[crack].removed && w.ents[t].removed);
    }
    #[test]
    fn a_thing_on_a_path_turns_as_its_script_asks() {
        let mut assets = crate::assets::Assets::fixture();
        // (words, heading half a second in and a second later, where it is after two and a half)
        for (words, first, later, end) in [(&[][..], 180., 180., 84.6), (&["normalangles"], 0., 0., 84.6), (&["ignoreangles"], 30., 30., 84.6), (&["loop", "normalangles"], 180., 0., 50.)] {
            let mut w = world();
            let mut nodes = [ent("a"), ent("b")];
            nodes[0].target = "b".into();
            nodes[1].start_origin = vec3(100., 0., 0.);
            nodes[1].keys.insert("thread".into(), "there".into());
            for n in &mut nodes {
                n.keys.insert("angles".into(), "0 180 0".into());
            }
            let [a, b] = nodes.map(|n| w.add(n));
            let mut ship = ent("ship");
            ship.class = "script_origin".into();
            ship.rotation = turn(vec3(0., 30., 0.));
            let ship = w.add(ship);
            let _ = b;
            let args = std::iter::once(Value::Entity(a)).chain(words.iter().map(|s| Value::Str((*s).into()))).collect::<Vec<_>>();
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(ship), "followpath", &args);
            let mut go = |w: &mut World, to: f32| {
                while w.time < to - 0.01 {
                    w.tick(0.05, Vec3::ZERO, false);
                }
                let ahead = w.ents[ship].rotation * Vec3::X;
                ahead.y.atan2(ahead.x).to_degrees()
            };
            let near = |a: f32, b: f32| ((a - b + 540.).rem_euclid(360.) - 180.).abs() < 1.;
            let (one, two) = (go(&mut w, 0.5), go(&mut w, 1.5));
            assert!(near(one, first) && near(two, later), "{words:?}: {one} {two}");
            go(&mut w, 2.5);
            assert!((w.ents[ship].origin.x - end).abs() < 6., "{words:?}: {}", w.ents[ship].origin);
            assert_eq!(w.take_threads().iter().filter(|t| t.0 == "there").count(), 1, "{words:?}");
        }
    }
    #[test]
    fn a_target_chain_that_loops_back_fires_each_entity_once() {
        let mut w = world();
        let mut ids = Vec::new();
        for thread in ["one", "two"] {
            let mut e = ent("crate");
            e.target = "crate".into();
            e.thread = thread.into();
            ids.push(w.add(e));
        }
        w.fire(ids[0]);
        let mut threads = w.take_threads().into_iter().map(|t| t.0).collect::<Vec<_>>();
        threads.sort();
        assert_eq!(threads, ["one", "two"]);
        w.fire(ids[1]);
        assert_eq!(w.take_threads().len(), 2, "and again next time");
    }
    #[test]
    fn firing_follows_targets_and_a_changelevel_asks_for_its_map() {
        let mut w = world();
        let mut a = ent("a");
        a.target = "b".into();
        let a = w.add(a);
        let mut b = ent("b");
        b.class = "trigger_changelevel".into();
        b.keys.insert("map".into(), "next".into());
        w.add(b);
        w.fire(a);
        assert_eq!(w.next_level.as_deref(), Some("next"));
    }
    #[test]
    fn a_map_path_follows_its_targets_and_survives_a_loop() {
        let mut w = world();
        let node = |name: &str, target: &str, x: f32| {
            let mut e = ent(name);
            e.target = target.into();
            e.start_origin = vec3(x, 0., 0.);
            e.keys.insert("angles".into(), "10 20 0".into());
            e
        };
        let first = w.add(node("a", "b", 1.));
        w.add(node("b", "c", 2.));
        w.add(node("c", "a", 3.));
        let nodes = w.chain_nodes(first);
        assert_eq!(nodes.iter().map(|n| n.origin.x).collect::<Vec<_>>(), [1., 2., 3.]);
        assert_eq!(nodes[0].angles, vec3(10., 20., 0.));
    }
    #[test]
    fn camera_paths_parse_and_interpolate() {
        let nodes = parse_camera_path(
            "// Camera Path\nspawn SplinePath targetname a target b origin \"0 0 0\" angles \"0 350 0\" speed 2.0 fadetime -1.0\nspawn SplinePath targetname b origin \"10 0 0\" angles \"0 10 0\" speed 1.0 fadetime -1.0\nend\n",
        );
        assert_eq!(nodes.len(), 2);
        let mut w = world();
        let first = nodes.into_iter().map(|n| w.add(n)).collect::<Vec<_>>()[0];
        let nodes = w.chain_nodes(first);
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].speed, 2.);
        // Two nodes are three steps: out of the first, across, into the second.
        assert_eq!(sample(&nodes, PATH_START, false).0, Vec3::ZERO);
        let (p, a, speed) = sample(&nodes, -0.5, false);
        assert!((p.x - 5.).abs() < 0.01 && (speed - 1.5).abs() < 0.01, "{p} {speed}");
        // Angles take the short way round: 350 to 10 passes through 0, not 180.
        assert!(a.y.rem_euclid(360.) < 1. || a.y.rem_euclid(360.) > 359., "{a}");
        assert!((sample(&nodes, 99., false).0 - vec3(10., 0., 0.)).length() < 0.001);
    }
    /// m1l3's stage changes turn the boss's camera paths to face him before a camera follows them.
    #[test]
    fn a_camera_follows_a_path_where_the_script_moved_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let ids = parse_camera_path(
            "spawn SplinePath targetname a target b origin \"0 0 0\" angles \"0 0 0\" speed 2.0\nspawn SplinePath targetname b origin \"10 0 0\" angles \"0 0 0\" speed 1.0\nend\n",
        )
        .into_iter()
        .map(|n| w.add(n))
        .collect::<Vec<_>>();
        let cam = w.add(Ent { name: "cam1".into(), class: "func_camera".into(), ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(ids[1]), "origin", &[Value::Vector(vec3(0., 50., 0.))]);
        b.command(None, Some(ids[1]), "angles", &[Value::Vector(vec3(0., 90., 0.))]);
        b.command(None, Some(cam), "follow", &[Value::Entity(ids[0])]);
        let end = &w.ents[ids[0]].path[1];
        assert_eq!((end.origin, end.angles), (vec3(0., 50., 0.), vec3(0., 90., 0.)));
    }
    #[test]
    fn a_camera_takes_on_each_nodes_tilt_zoom_and_target_as_it_reaches_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let ids = parse_camera_path(
            "spawn SplinePath targetname a target b origin \"0 0 0\" angles \"0 0 0\" speed 1.0 fov 45.0 fadetime -1.0\nspawn SplinePath targetname b origin \"10 0 0\" angles \"0 0 30\" speed 1.0 watch \"$thing\" fov 60.0 fadetime 1.0\nend\n",
        )
        .into_iter()
        .map(|n| w.add(n))
        .collect::<Vec<_>>();
        w.add(Ent { name: "thing".into(), origin: vec3(10., 50., 0.), ..Default::default() });
        let cam = w.add(Ent { name: "cam1".into(), class: "func_camera".into(), fov: 75., ..Default::default() });
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(cam), "follow", &[Value::Entity(ids[0])]);
        w.active_camera = Some(cam);
        assert_eq!(w.view().unwrap().fov, 45.);
        w.tick(0.5, Vec3::ZERO, false);
        let half = w.view().unwrap();
        // An eighth of a sixth of the way to the second node's tilt.
        assert!((half.roll.to_degrees() - 30. / 48.).abs() < 0.01 && half.yaw.abs() < 0.001 && half.fov == 45.);
        w.tick(0.5, Vec3::ZERO, false);
        w.tick(0.5, Vec3::ZERO, false);
        let end = w.view().unwrap();
        assert!((end.fov - 52.5).abs() < 0.1, "{}", end.fov);
        // Half way over, facing the thing from there.
        assert!((end.yaw - 50f32.atan2(5.)).abs() < 0.01 && end.roll == 0.);
    }
    #[test]
    fn a_camera_circles_what_it_orbits_wherever_that_goes() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let boss = w.add(Ent { name: "boss".into(), ..Default::default() });
        let cam = w.add(Ent { name: "cam1".into(), class: "camera".into(), ..Default::default() });
        for (name, args) in [("orbit", vec![Value::Entity(boss), Value::Entity(boss)]), ("orbit_height", vec![Value::Float(-32.)]), ("speed", vec![Value::Float(0.5)])] {
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(cam), name, &args);
        }
        w.active_camera = Some(cam);
        let from = |w: &World| w.view().unwrap().position - w.ents[boss].origin;
        let first = from(&w);
        // The height given afterwards does nothing.
        assert!((first.z - 128.).abs() < 0.01 && (first.truncate().length() - 128. * 2. / 3.).abs() < 0.1, "{first}");
        w.ents[boss].origin = vec3(500., 0., 0.);
        w.tick(4., Vec3::ZERO, false);
        assert!((from(&w).truncate() + first.truncate()).length() < 1., "half way round in 4 s: {}", from(&w));
        w.tick(4., Vec3::ZERO, false);
        assert!((from(&w) - first).length() < 1.);
    }
    #[test]
    fn sound_lengths_come_from_headers() {
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&[1, 0, 1, 0]);
        wav.extend_from_slice(&22050u32.to_le_bytes());
        wav.extend_from_slice(&22050u32.to_le_bytes());
        wav.extend_from_slice(&[1, 0, 8, 0]);
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&44100u32.to_le_bytes());
        assert_eq!(sound_length(&wav), Some(2.));
        // 128 kbit/s MPEG 1 Layer III, 16,000 bytes: one second.
        let mut mp3 = vec![0xFF, 0xFB, 0x90, 0x00];
        mp3.resize(16000, 0);
        assert!((sound_length(&mp3).unwrap() - 1.).abs() < 0.01);
    }
    #[test]
    fn game_and_level_variables_have_their_own_scopes() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut b = Binding { world: &mut w, assets: &mut assets };
        let name = |s: &str| Value::Str(s.into());
        b.command(None, None, "setfloatvar", &[name("game.IGM4HoloDeck"), Value::Float(2.)]);
        b.command(None, None, "setfloatvar", &[name("level.securityAccess"), Value::Float(1.)]);
        b.command(None, None, "setstringvar", &[name("plain"), name("x")]);
        let get = |b: &mut Binding<'_>, n: &str| match b.command(None, None, "getfloatvar", &[Value::Str(n.into())]) {
            Reply::Value(v) => v,
            Reply::Wait(_) => panic!(),
        };
        assert_eq!(get(&mut b, "GAME.igm4holodeck"), Value::Float(2.));
        assert_eq!(get(&mut b, "level.securityaccess"), Value::Float(1.));
        assert_eq!(get(&mut b, "game.securityAccess"), Value::Float(0.), "a level variable is not a game one");
        assert_eq!(w.game_vars.len(), 1);
        assert_eq!(w.level_vars.len(), 2);
        // A new level starts with none of this level's variables; the game's are carried.
        let mut next = World { game_vars: w.game_vars.clone(), ..Default::default() };
        let mut b = Binding { world: &mut next, assets: &mut assets };
        assert_eq!(get(&mut b, "game.IGM4HoloDeck"), Value::Float(2.));
        assert_eq!(get(&mut b, "level.securityAccess"), Value::Float(0.));
        b.command(None, None, "removevar", &[name("game.igm4holodeck")]);
        assert!(next.game_vars.is_empty());
    }
    #[test]
    fn physicsvar_sets_the_players_gravity() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let id = w.add(Ent { name: "world".into(), class: "worldspawn".into(), ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(id), "physicsvar", &[Value::Str("Gravity".into()), Value::Float(200.)]);
        assert_eq!(w.gravity, Some(200.));
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(id), "physicsvar", &[Value::Str("airaccelerate".into()), Value::Float(1.)]);
        assert_eq!(w.gravity, Some(200.), "other variables leave gravity alone");
    }
    #[test]
    fn localised_paths_lose_their_neutral_prefix() {
        assert_eq!(sound_path("Localization/Sound/Dialog/a.mp3"), "sound/dialog/a.mp3");
        assert_eq!(sound_path("sound/x.wav"), "sound/x.wav");
    }
}
