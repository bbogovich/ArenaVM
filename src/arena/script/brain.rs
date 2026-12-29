//! Running a character's state machines: which state it is in, what its conditions see, and its
//! behaviours. The machines themselves are the game's; this is what their words mean.
use super::acting::Weapon;
use super::arsenal::ray_box;
use super::world::{Event, World};
use crate::arena::actors::fsm::{Call, Cond, Rule, StateMap};
use crate::arena::actors::nav::{kind, Nav, Search};
use crate::arena::actors::rig::travel;
use crate::arena::actors::{Actor, Drift, Walk};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

/// How often a character reconsiders, in seconds.
const THINK: f32 = 0.1;
/// How often it looks round for someone to fight.
const LOOK: f32 = 0.5;
/// How far off its aim, in yaw, an aimer may be and still have a character in its cone of fire
/// (gamex86.dll `0x102d9410`: -5 to 5 degrees).
const CONE_YAW: f32 = 5.;
/// The player must also be nearer than this for `IN_PLAYER_CONE_OF_FIRE` (gamex86.dll
/// `0x10557550`).
const PLAYER_CONE_DISTANCE: f32 = 128.;
/// How far it can see if nothing sets otherwise (`visiondistance`), capped by the level's far
/// plane (gamex86.dll sensory constructor `0x10119edc`: 1536).
const VISION: f32 = 1536.;
/// Its whole field of view, in degrees, when its data gives none (`fov`); measured flat from the
/// way its body faces (the same constructor; the test is `0x101195ac`).
const FOV: f32 = 150.;
/// Where a target is looked at: its middle, and failing that its top (assumed heights for a body
/// box from the feet).
const TARGET_MIDDLE: Vec3 = vec3(0., 0., 40.);
const TARGET_TOP: Vec3 = vec3(0., 0., 76.);
/// How long what it saw is trusted before it looks again, seconds (gamex86.dll: 0.2 to 0.3).
const SIGHT_RECHECK: (f32, f32) = (0.2, 0.3);
/// Past this from the player, a character with no enemy waits.
const ACTIVE_RANGE: f32 = 4000.;
/// An errand's step while it waits to set out again.
const LATER: u8 = 9;
pub(super) const HEIGHT: Vec3 = vec3(0., 0., 56.);
/// What a character's bullet must meet to hit someone, about their feet (assumed: the player's
/// standing height, and the width shots at characters use).
pub(super) const TARGET_BOX: (Vec3, Vec3) = (vec3(-16., -16., 0.), vec3(16., 16., 92.));

pub struct Layer {
    pub map: Rc<StateMap>,
    pub state: usize,
    entered: f32,
    limit: Option<f32>,
    /// Its exit commands have run: one of them may be what brings about the next state.
    left: bool,
}

struct Running {
    call: Call,
    start: f32,
    moving: bool,
    /// `work`: at its node, and how its work there ends.
    work: Option<NodeWork>,
}

/// How `work` ends at its node (gamex86.dll Work Evaluate `0x1005affc`, the at-node choice
/// `0x1005b0c4`): when the clip has played once if the node says `waitforanim`, after the node's
/// `wait` if it gives one, and otherwise never: the character works on until the script gives it
/// something else to do.
#[derive(Clone, Copy, Debug, PartialEq)]
enum NodeWork {
    ClipEnd,
    Until(f32),
    Forever,
}

impl NodeWork {
    fn of(wait_for_anim: bool, wait: f32, now: f32) -> Self {
        if wait_for_anim {
            Self::ClipEnd
        } else if wait > 0. {
            Self::Until(now + wait)
        } else {
            Self::Forever
        }
    }
    /// How a patroller stops at a node, if it does: for the node's `wait`, or for its clip if it
    /// has one and says `waitforanim` (gamex86.dll `0x1003d214`).
    fn patrol(node: &crate::arena::actors::nav::Node, now: f32) -> Option<Self> {
        if node.wait > 0. {
            Some(Self::Until(now + node.wait))
        } else {
            (node.wait_for_anim && !node.anim.is_empty()).then_some(Self::ClipEnd)
        }
    }
}

impl Brain {
    /// The behaviour running now, with its arguments, for traces.
    pub fn behavior_name(&self) -> String {
        self.behavior.as_ref().map_or("-".into(), |r| format!("{}({})", r.call.name, r.call.args.join(",")))
    }
}

/// How a character takes being hurt, until its next state (gamex86.dll `0x100d5fb0`). Any hit is
/// `SMALL_PAIN`. One at `painthreshold` or over is `PAIN`, and a lesser one may be, the likelier
/// the nearer it comes. `SHOW_PAIN`, which most characters flinch at, comes never twice within
/// `setminpaintime`, always once `LONGEST` has gone by without it, and otherwise as often as its
/// archetype's `PainChance` gives for what struck it.
#[derive(Clone, Debug)]
pub struct Pain {
    pub small: bool,
    pub real: bool,
    pub shown: bool,
    pub threshold: f32,
    pub least: f32,
    pub chances: Option<crate::arena::gameplay::Object>,
    /// When it may flinch again, and when it will at anything.
    may: f32,
    must: f32,
}

impl Default for Pain {
    fn default() -> Self {
        Self { small: false, real: false, shown: false, threshold: 20., least: 1., chances: None, may: 0., must: 0. }
    }
}

impl Pain {
    const LONGEST: f32 = 2.5;
    fn felt(&mut self) {
        (self.small, self.real, self.shown) = (false, false, false);
    }
    /// `roll` is two chances from 0 to 1.
    pub fn take(&mut self, harm: f32, means: &str, now: f32, roll: (f32, f32)) {
        self.small = true;
        self.real |= roll.0 * self.threshold < harm;
        let chance = self.chances.as_ref().and_then(|c| c.number(means)).unwrap_or(0.);
        if now >= self.must || (now >= self.may && roll.1 < chance) {
            self.shown = true;
            (self.may, self.must) = (now + self.least, now + Self::LONGEST);
        }
    }
}

/// Harm added up over a while (`setdamagethreshold <harm> <seconds>`, no limit on the time below
/// 0); past the limit it is exceeded and starts again (gamex86.dll `0x102ffa10`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Threshold {
    limit: f32,
    window: f32,
    since: f32,
    sum: f32,
    pub exceeded: bool,
}

impl Threshold {
    pub fn new(limit: f32, window: f32) -> Self {
        Self { limit, window, ..Self::default() }
    }
    fn restart(&mut self, now: f32) {
        (self.since, self.sum) = (now, 0.);
    }
    pub fn take(&mut self, harm: f32, now: f32) {
        if self.limit <= 0. {
            return;
        }
        if self.since <= 0. {
            self.since = now;
        }
        if self.window > 0. && now - self.since > self.window {
            (self.since, self.sum) = (now, harm);
            return;
        }
        self.sum += harm;
        if self.sum > self.limit {
            self.exceeded = true;
            self.restart(now);
        }
    }
}

/// Where a `HoldPosition` is (gamex86.dll class `0x1003a718`): it holds its weapon at the ready for
/// a random time of up to `HOLD_TIME`, then fidgets once, and not again for `TWITCH_WAIT` after.
#[derive(Clone, Debug, Default)]
struct Holding {
    until: f32,
    next_twitch: f32,
    twitching: bool,
    /// It has stopped holding, unless its next state holds too: machines that hold for a second at a
    /// time go on in the same clip.
    over: bool,
    /// The clip its arms are in, to be let go when it stops holding.
    arms: Option<String>,
}
const HOLD_TIME: f32 = 2.5;
const TWITCH_WAIT: f32 = 2.5;

/// How far from the player a node to fight from is, at least, and how much of the line from cover
/// to the enemy may be clear (gamex86.dll `0x10507310`, `0x10540408`).
const FROM_PLAYER: f32 = 96.;
const COVERED: f32 = 0.9;
/// The key a character's `sethatemodifier` is kept under.
pub const HATE: &str = "arenavm_hate";
/// And its `setTargetType`: what it may choose as an enemy.
pub const TARGETS: &str = "arenavm_targets";

#[derive(Default)]
pub struct Brain {
    pub master: Option<Layer>,
    pub package: Option<Layer>,
    /// Its machine has run before. The original's keeps running with AI off, in its AI_OFF state,
    /// and leaves by that state's rules (gamex86.dll `0x100c97dc`): to START in nearly every
    /// machine, but the Klingon boss rig's to AUTO, as its START adds armour.
    pub begun: bool,
    /// What a script told it to do (`setbehaviorpackage`), taken up at its next thought.
    pub told_package: Option<String>,
    behavior: Option<Running>,
    result: Option<bool>,
    torso: Option<Running>,
    torso_result: Option<bool>,
    /// What a script said of the warning that it takes aim (`setenemytargeted`), until its next
    /// state acts.
    pub marked: Option<bool>,
    pub enemy: Option<usize>,
    pub vars: BTreeMap<String, f32>,
    /// What `setvar` set, for `CHECK_VAR`: machines set and check words (`"pulledAlarm" , "true"`).
    pub words: BTreeMap<String, String>,
    /// Where the first noise it hasn't looked into was made (`noiseheard`), and who it heard last.
    pub noise_at: Option<Vec3>,
    pub heard: Option<(usize, f32)>,
    /// Where an `Investigate`, `UseAlarm` or `Hibernate` is.
    errand: Errand,
    next_think: f32,
    next_look: f32,
    pub pain: Pain,
    /// Struck at all, whether or not it did harm.
    pub attacked: bool,
    pub hurt_by_player: bool,
    /// A boss's stage (`gotostage`, `STAGE`); everyone starts at 1 (gamex86.dll `0x100b45e0`).
    pub stage: i32,
    pub hurt_bone: String,
    pub hurt_means: String,
    pub(super) node: Option<usize>,
    pub vision: f32,
    pub fov: f32,
    pub follow_range: (f32, f32),
    /// `followcombatrange` / `followcombatrangemin`: the follow ranges while it has an enemy
    /// (gamex86.dll actor `+0xaf4`/`+0xaf8`, defaults 512 and 256).
    pub follow_combat_range: (f32, f32),
    /// `setactivationdelay` and `startactivationtimer`: `ACTIVATION_DELAY_DONE` once the timer's
    /// start plus the delay has passed (gamex86.dll actor `+0xa70`/`+0xa74`, both 0 at first).
    pub activation: (f32, f32),
    /// `CHANCE ( p , 1 )` rolls once a state: the ones rolled since the state began.
    rolled: std::collections::BTreeSet<String>,
    /// A move found no way there (`NO_PATH`, gamex86.dll state flag `0x400`, set at `0x1016854a`
    /// and `0x10169940`); cleared when its state changes, as all state flags are.
    no_path: bool,
    next_shot: f32,
    pub was_stalled: f32,
    volley: Option<Volley>,
    holding: Option<Holding>,
    /// Where a sniper holds its aim before the shot, and when that shot's behaviour began.
    held_aim: Option<(f32, Vec3)>,
    /// Circling: where it was at its last thought, and for how many it has hardly moved.
    circled: (Vec3, u32),
    /// Where a `StationaryFireCombat` is: its step, and when aiming or firing ends.
    stand: (u8, f32),
    /// Its enemy came from its group (`groupattack`), a script (`attack`) or its ears, not its
    /// own eyes: it keeps it while it lives, seen or not.
    pub told_enemy: bool,
    /// The world's `hate_changes` when it last chose an enemy.
    weighed: u32,
    /// One of its kind died and said so (`notifyothersatdeath`): `OTHER_DIED` until its machine
    /// next changes state (the game clears its state flags there, gamex86.dll `0x100e9004`).
    pub other_died: bool,
    /// The projectile last launched its way, and when it may first notice (`INCOMING_PROJECTILE`).
    pub incoming: Option<(u64, f32)>,
    /// A hostile projectile came near (`ENEMY_PROJECTILE_CLOSE`), until its machine changes state.
    pub projectile_close: bool,
    /// `setdamagethreshold`, for `DAMAGE_THRESHOLD_EXCEEDED`.
    pub threshold: Threshold,
    /// What it last saw of each character and until when that holds (`SIGHT_RECHECK`).
    sight: std::cell::RefCell<BTreeMap<usize, (f32, bool)>>,
}

impl Brain {
    /// Is `player` its enemy, and it taking aim at them: from the start of a sniper's shot
    /// (`SnipeEnemy`) until the shot, or until it gives it up (gamex86.dll `0x10046354`,
    /// `0x1004651c`)?
    pub(super) fn takes_aim_at(&self, player: usize) -> bool {
        let aiming = self.torso_result.is_none() && self.torso.as_ref().is_some_and(|t| t.call.name == "snipeenemy");
        self.enemy == Some(player) && self.marked.unwrap_or(aiming)
    }
}

/// Where a `torsoAimAndFireWeapon` volley is.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Aim,
    PreFire,
    Fire,
    PostFire,
}

/// How far an `Investigate`, `UseAlarm` or `Hibernate` has come: its step, when that ends, and
/// where it set out from and how it faced.
#[derive(Clone, Copy, Default)]
struct Errand {
    step: u8,
    until: f32,
    home: (Vec3, f32),
}

struct Volley {
    phase: Phase,
    started: bool,
    until: f32,
    /// Aiming lasts until the aim clip ends: the hold gives no aim time (gamex86.dll
    /// `0x100544b8`).
    wait_clip: bool,
    /// The character's shot count when the volley began, and the fire clip's plays so far.
    shots: u32,
    plays: u32,
}

impl Brain {
    /// This one is its enemy, whatever it sees for itself.
    pub fn ordered_against(&mut self, enemy: usize) {
        self.enemy = Some(enemy);
        self.told_enemy = true;
    }
    /// Its behaviour is walking it somewhere, and has not said how that ended.
    pub fn on_its_way(&self) -> bool {
        self.result.is_none() && self.behavior.as_ref().is_some_and(|r| r.moving)
    }
    pub fn new() -> Self {
        Self { vision: VISION, fov: FOV, stage: 1, follow_range: (384., 256.), follow_combat_range: (512., 256.), ..Self::default() }
    }
}

/// The files of behaviour on disc, read once for each level.
#[derive(Default)]
pub struct Library {
    pub packages: Option<BTreeMap<String, String>>,
    maps: BTreeMap<String, Option<Rc<StateMap>>>,
}

#[cfg(test)]
impl Library {
    pub fn insert(&mut self, path: &str, map: StateMap) {
        self.maps.insert(path.to_owned(), Some(Rc::new(map)));
    }
}

pub fn state_map(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<StateMap>> {
    let key = path.replace('\\', "/").to_ascii_lowercase();
    if let Some(found) = world.library.maps.get(&key) {
        return found.clone();
    }
    let map = assets.read(&key).ok().map(|bytes| {
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let mut read = |p: &str| {
            let p = p.to_ascii_lowercase();
            assets.read(&p).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
        };
        Rc::new(StateMap::parse(&crate::arena::actors::fsm::expand(&text, &mut read, 0)))
    });
    world.library.maps.insert(key, map.clone());
    map
}

fn package(world: &mut World, assets: &mut Assets, name: &str) -> Option<Rc<StateMap>> {
    if world.library.packages.is_none() {
        let list = world.rules.files.packages.and_then(|file| assets.read(file).ok()).map_or_else(BTreeMap::new, |b| {
            crate::arena::actors::fsm::parse_packages(&String::from_utf8_lossy(&b))
        });
        world.library.packages = Some(list);
    }
    let path = world.library.packages.as_ref()?.get(&name.to_ascii_lowercase())?.clone();
    state_map(world, assets, &path)
}

struct Context<'a> {
    world: &'a mut World,
    assets: &'a mut Assets,
    solid: Option<&'a Solid>,
    id: usize,
    actor: &'a mut Actor,
    brain: &'a mut Brain,
}

/// One step of a character's mind, for those who have one.
pub fn think(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor) {
    if world.ai_held {
        return;
    }
    // With AI off a character is the script's: its machine must not pose it or move it.
    if !actor.ai || world.time < actor.scripted_until {
        // A script's clip has the arms too; holding starts afresh after it.
        if let Some(held) = actor.brain.as_mut().and_then(|b| b.holding.as_mut()) {
            let arms = std::mem::take(held).arms;
            let_go(actor, arms);
        }
        return;
    }
    let Some(mut brain) = actor.brain.take() else { return };
    let now = world.time;
    // Hiding only stops a character being drawn (gamex86.dll `0x101f1d00`): m11l3b's serpent moves
    // about under the lava hidden, and its own machine brings it up. The DLL puts a character to
    // sleep when no player has seen it for a while (`0x10111518`); the distance is ArenaVM's.
    let awake = brain.enemy.is_some() || world.ents[world.player].origin.distance(world.ents[id].origin) < ACTIVE_RANGE;
    if now >= brain.next_think && awake && world.cin_run.is_none() {
        brain.next_think = now + THINK;
        let mut cx = Context { world, assets, solid, id, actor, brain: &mut brain };
        cx.step();
        if let Some(held) = brain.holding.take_if(|h| h.over) {
            let_go(actor, held.arms);
        }
    }
    actor.brain = Some(brain);
}

/// Take the arms out of the clip `HoldPosition` put them in, if they are still in it.
fn let_go(actor: &mut Actor, arms: Option<String>) {
    if arms.is_some() && actor.torso.as_ref().map(|t| &t.name) == arms.as_ref() {
        actor.torso = None;
    }
}

impl Context<'_> {
    fn step(&mut self) {
        let now = self.world.time;
        if now >= self.brain.next_look {
            self.brain.next_look = now + LOOK;
            self.look_round();
        }
        self.think_of_noise();
        if self.brain.master.is_none() {
            let path = self.actor.statemap.clone();
            if let Some(map) = state_map(self.world, self.assets, &path) {
                // Taken up again after `ai_off`, or a load: where its AI_OFF state would send it.
                let resume = map.find("AI_OFF").filter(|_| self.brain.begun);
                let next = resume.and_then(|s| self.first_passing(&map.states[s].rules));
                self.enter(true, map, next.as_deref().unwrap_or("START"));
                self.brain.begun = true;
            }
        }
        if let Some(name) = self.brain.told_package.take() {
            self.scripted_package(&name);
        }
        self.run_behaviors();
        self.transitions(true);
        self.transitions(false);
    }
    /// The helper node id the map or a script gave it (`setnodeid`), or 0.
    fn node_id(&self) -> i32 {
        self.world.ents[self.id].key("setnodeid").and_then(|v| v.trim().parse::<f32>().ok()).map_or(0, |v| v as i32)
    }
    /// `groupattack`: everyone in its group (`setgroupid`) with no enemy of their own takes on
    /// this one's, and keeps it while it lives (the group knows where it is).
    fn group_attack(&mut self) {
        let Some(enemy) = self.brain.enemy else { return };
        let Some(group) = self.world.ents[self.id].key("setgroupid").map(str::to_owned).filter(|g| !g.is_empty()) else { return };
        for (other, e) in self.world.ents.iter_mut().enumerate() {
            if other == self.id || e.removed || e.key("setgroupid") != Some(group.as_str()) {
                continue;
            }
            let Some(brain) = e.actor.as_mut().filter(|a| a.ai && a.health > 0.).and_then(|a| a.brain.as_mut()) else { continue };
            if brain.enemy.is_none() {
                brain.enemy = Some(enemy);
                brain.told_enemy = true;
            }
        }
    }
    /// `sendeventtogroup` from a state machine: the rest of the line is a command to everyone in
    /// its group, itself included (assumed). The others take what a definition can say.
    fn tell_group(&mut self, call: &Call) {
        let Some((name, args)) = call.args.split_first() else { return };
        let order = Call { name: name.to_ascii_lowercase(), args: args.to_vec() };
        if order.name == "sendeventtogroup" {
            return;
        }
        for member in self.world.group_of(self.id) {
            if member == self.id {
                continue;
            }
            let Some(actor) = self.world.ents[member].actor.as_mut() else { continue };
            if order.name == "actortype" {
                actor.actor_type = order.args.first().map(|a| a.to_ascii_lowercase()).unwrap_or_default();
            } else {
                actor.flag_command(&order.name, &order.args);
            }
        }
        self.command(&order);
    }
    /// How many others of its group are characters `so`; none if it has no group.
    fn group_count_others(&self, so: impl Fn(&Actor) -> bool) -> Option<usize> {
        self.world.ents[self.id].key("setgroupid").filter(|g| !g.is_empty())?;
        let others = self.world.group_of(self.id).into_iter().filter(|&m| m != self.id);
        Some(others.filter(|&m| self.world.ents[m].actor.as_ref().is_some_and(|a| a.health > 0. && so(a))).count())
    }
    /// The same with itself counted.
    fn group_count(&self, so: impl Fn(&Actor) -> bool) -> Option<usize> {
        let me = so(self.actor) as usize;
        self.group_count_others(so).map(|n| n + me)
    }
    fn distance_to(&self, other: usize) -> f32 {
        self.world.ents[self.id].origin.distance(self.world.stance(other))
    }
    /// Can it see that one (`CAN_SEE_ENEMY`, `CAN_SEE_PLAYER`, and picking an enemy)? Near
    /// enough (`vision`, and the far plane when the level has one), within its field of
    /// view (`fov`), and with a clear line to the target. What it saw holds for `SIGHT_RECHECK`.
    fn sees(&self, other: usize) -> bool {
        let now = self.world.time;
        if let Some(&(until, seen)) = self.brain.sight.borrow().get(&other) {
            if now < until {
                return seen;
            }
        }
        let seen = self.in_view(other) && self.line_clear(other);
        self.brain.sight.borrow_mut().insert(other, (now + between(SIGHT_RECHECK), seen));
        seen
    }
    fn in_view(&self, other: usize) -> bool {
        let from = self.world.ents[self.id].origin;
        let to = self.world.stance(other);
        let far = self.world.farplane.0;
        let range = if far > 0. { self.brain.vision.min(far) } else { self.brain.vision };
        if from.distance(to) > range {
            return false;
        }
        in_field(self.actor.facing, self.brain.fov, (to - from).truncate())
    }
    /// A clear line from its eyes to the target's middle, or else to its top (gamex86.dll
    /// `0x1011976c` traces the two in turn). This alone is the shot test: a character aiming
    /// faces its enemy anyway.
    fn line_clear(&self, other: usize) -> bool {
        let Some(solid) = self.solid else { return false };
        let eye = self.world.ents[self.id].origin + HEIGHT;
        let target = self.world.stance(other);
        // A thing is in the clear if a shot gets as far as its box, as shots at it are judged: what
        // it is the outside of (a turret in its trigger) stands in the way of its middle.
        let thing = Some(&self.world.ents[other]).filter(|e| other != self.world.player && e.actor.is_none());
        if let Some((lo, hi)) = thing.and_then(|e| self.world.damage_bounds_of(e)) {
            let line = (lo + hi) * 0.5 - eye;
            let trace = solid.shot_sweep(eye, eye + line, Vec3::splat(1.));
            return !trace.start_solid && reaches_box(eye, line, trace.fraction, (lo, hi));
        }
        [TARGET_MIDDLE, TARGET_TOP].iter().any(|h| {
            let trace = solid.shot_sweep(eye, target + *h, Vec3::splat(1.));
            !trace.start_solid && trace.fraction >= 1.
        })
    }
    /// gamex86.dll's distance test (`0x100c4cb4`): strictly nearer than `max`, origin to origin.
    /// A height band (args 2 and 3, the low end defaulting to minus the high) is checked first,
    /// and then the distance is flat; so it is with arg 4 set. A band of 0 is no band (assumed:
    /// the data's `( x , 0 , 0 , 1 )` means flat).
    fn within(&self, other: usize, max: f32, args: &[String]) -> bool {
        let d = self.world.stance(other) - self.world.ents[self.id].origin;
        let high = Self::number(args, 1, 0.);
        let low = Self::number(args, 2, -high);
        let banded = high != 0. || low != 0.;
        if banded && (d.z > high || d.z < low) {
            return false;
        }
        let flat = banded || Self::number(args, 3, 0.) != 0.;
        let distance = if flat { d.truncate().length() } else { d.length() };
        distance < max
    }
    /// Room to step that way (`LEFT_CLEAR`, `RIGHT_CLEAR`, `REAR_CLEAR`): its body swept that far
    /// meets nothing and there is floor to stand on at the end (gamex86.dll: a box trace with its
    /// own size, then a walk check at `0x1011422c`). Turned from the way it faces (whether the
    /// game turns from its facing or its movement is Open; assumed the facing).
    fn side_clear(&self, turn: f32, distance: f32) -> bool {
        let Some(solid) = self.solid else { return true };
        let from = self.world.ents[self.id].origin;
        let way = Vec2::from_angle((self.actor.facing + turn).to_radians());
        let to = from + (way * distance).extend(0.);
        let center = vec3(0., 0., 40.);
        let half = vec3(14., 14., 38.);
        let lift = Vec3::Z * 18.;
        let trace = solid.sweep(from + center + lift, to + center + lift, half);
        !trace.start_solid && trace.fraction >= 1. && solid.actor_footing(to, center, half, 32.).is_some()
    }
    /// The Borg boss's jump: to one of the level's numbered places (`"teleport" , 4` is
    /// `teleport1` to `teleport4`, picked at random), or to 75 units from the player, on the floor
    /// up to 250 below, facing them (gamex86.dll `0x10156940`, `0x10156570`, `0x10050d18`). Which
    /// side of the player it tries first is assumed: behind, then the sides, then in front.
    fn teleport(&mut self, call: &Call) -> bool {
        const NEAR: f32 = 75.;
        const DROP: f32 = 250.;
        let player = self.world.ents[self.world.player].origin;
        let places = if call.name == "animatedteleporttoposition" {
            let name = call.args.first().map(|a| a.trim_matches('"')).unwrap_or("");
            let count = (Self::number(&call.args, 1, 1.) as usize).max(1);
            let start = macroquad::rand::gen_range(0, count);
            (0..count).filter_map(|i| self.world.lookup_public(&format!("{name}{}", (start + i) % count + 1))).map(|e| self.world.ents[e].origin).collect::<Vec<_>>()
        } else {
            let ahead = self.world.arsenal.forward.truncate().try_normalize().unwrap_or(Vec2::X);
            let side = vec2(-ahead.y, ahead.x);
            [-ahead, side, -side, ahead].map(|way| player + (way * NEAR).extend(0.)).to_vec()
        };
        let body = (vec3(0., 0., 40.), vec3(14., 14., 38.));
        let clear = |solid: &Solid, at: Vec3| {
            let feet = solid.actor_footing(at, body.0, body.1, DROP)?;
            let middle = feet + body.0 + Vec3::Z;
            (!solid.sweep(middle, middle, body.1).start_solid).then_some(feet)
        };
        let Some(at) = places.into_iter().find_map(|at| self.solid.map_or(Some(at), |s| clear(s, at))) else { return false };
        self.actor.walk = None;
        self.actor.drift = None;
        self.world.ents[self.id].origin = at;
        let to = player - at;
        self.actor.facing = to.y.atan2(to.x).to_degrees();
        self.face(player);
        true
    }
    fn follow_ranges(&self) -> (f32, f32) {
        if self.brain.enemy.is_some() { self.brain.follow_combat_range } else { self.brain.follow_range }
    }
    fn alive(&self, other: usize) -> bool {
        let e = &self.world.ents[other];
        !e.removed && !e.hidden && e.actor.as_ref().is_none_or(|a| a.health > 0.)
    }
    fn is_enemy_of_mine(&self, other: usize) -> bool {
        // `setTargetType`: 0 anyone, 1 the player alone, 2 characters alone, 4 nothing alive, only
        // level interaction triggers (gamex86.dll `0x1010f054`).
        let allowed = match self.world.ents[self.id].keys.get(TARGETS).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.) as i32 {
            0 => true,
            1 => other == self.world.player,
            2 => other != self.world.player,
            _ => false,
        };
        allowed && hostile(self.world, &self.actor.actor_type, other)
    }
    fn look_round(&mut self) {
        if let Some(enemy) = self.brain.enemy {
            if self.alive(enemy) && (self.brain.told_enemy || self.distance_to(enemy) < self.brain.vision * 1.5) {
                // A script changed whom they would rather fight: choose again, or keep this one.
                if !self.brain.told_enemy && self.actor.ai && self.brain.weighed != self.world.hate_changes {
                    self.brain.enemy = self.most_hated().or(Some(enemy));
                }
                return;
            }
            self.brain.enemy = None;
            self.brain.told_enemy = false;
        }
        if !self.actor.ai {
            return;
        }
        self.brain.enemy = self.most_hated();
    }
    /// The enemy in sight it would rather fight: the nearest, its distance divided by its
    /// `sethatemodifier`; one of 0 is never chosen (gamex86.dll `0x1010e128`). The game's sum of the
    /// harm each has done is thrown away (`0x1010f985`), so it doesn't count.
    fn most_hated(&mut self) -> Option<usize> {
        self.brain.weighed = self.world.hate_changes;
        let mut best: Option<(f32, usize)> = None;
        for other in 0..self.world.ents.len() {
            if other == self.id || !self.is_enemy_of_mine(other) || !self.alive(other) {
                continue;
            }
            let d = self.distance_to(other);
            let hate = self.world.ents[other].keys.get(HATE).and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.);
            if hate <= 0. {
                continue;
            }
            let far = d / hate;
            if d <= self.brain.vision && best.is_none_or(|(b, _)| far < b) && self.sees(other) {
                best = Some((far, other));
            }
        }
        best.map(|(_, e)| e)
    }
    fn rule_passes(&mut self, rule: &Rule) -> bool {
        rule.conds.iter().all(|c| {
            let value = self.condition(c);
            value != c.negate
        })
    }
    fn first_passing(&mut self, rules: &[Rule]) -> Option<String> {
        rules.iter().find(|r| self.rule_passes(r)).map(|r| r.target.clone())
    }
    fn transitions(&mut self, master: bool) {
        for _ in 0..8 {
            let layer = if master { &self.brain.master } else { &self.brain.package };
            let Some(layer) = layer else { return };
            let map = layer.map.clone();
            let state = &map.states[layer.state];
            // A package's global state speaks first, unless the state it is in ignores it. The
            // master machine never looks at that flag (gamex86.dll `0x100c7c6f`, `0x100c97dc`).
            let global = map.global.as_ref().filter(|_| !master && !state.ignore_global);
            if let Some(target) = global.and_then(|g| self.first_passing(&g.rules)) {
                self.move_on(master, map.clone(), &target);
            }
            let layer = if master { &self.brain.master } else { &self.brain.package };
            let Some(layer) = layer else { return };
            let map = layer.map.clone();
            let Some(target) = self.first_passing(&map.states[layer.state].rules) else { return };
            self.move_on(master, map.clone(), &target);
        }
    }
    /// On to the next state, unless leaving this one began something else.
    fn move_on(&mut self, master: bool, map: Rc<StateMap>, target: &str) {
        self.leave(master);
        let layer = if master { &self.brain.master } else { &self.brain.package };
        if layer.as_ref().is_none_or(|l| l.left) {
            self.enter(master, map, target);
        }
    }
    fn leave(&mut self, master: bool) {
        let layer = if master { &mut self.brain.master } else { &mut self.brain.package };
        let Some(exit) = layer.as_mut().map(|l| if std::mem::replace(&mut l.left, true) { Vec::new() } else { l.map.states[l.state].exit.clone() }) else { return };
        for call in &exit {
            self.command(call);
        }
    }
    fn enter(&mut self, master: bool, map: Rc<StateMap>, name: &str) {
        // `masterstatemap` begins at START and `statemap` at IDLE (gamex86.dll `0x100c73f8`,
        // `0x100c6b24`). Only `statemap`'s have no START: the small bugs, one of them with a first
        // state, SCRIPTED, that has no way out, and m8's cannon.
        let first = |map: &StateMap| map.find("IDLE").or((!map.states.is_empty()).then_some(0));
        let Some(state) = map.find(name).or_else(|| (name == "START").then(|| first(&map)).flatten()) else {
            let path = self.actor.statemap.clone();
            *self.world.unknown.entry(format!("ai: no state {name} ({path})")).or_default() += 1;
            return;
        };
        let now = self.world.time;
        let data = map.states[state].clone();
        let limit = data.time.map(|(a, b)| {
            now + if b > a { macroquad::rand::gen_range(a, b) } else { a }
        });
        // ARENAVM_TRACE_STATES=<targetname or all>: print each state a character's machine enters.
        if std::env::var("ARENAVM_TRACE_STATES").is_ok_and(|n| n == "all" || n.eq_ignore_ascii_case(&self.world.ents[self.id].name)) {
            let at = self.world.ents[self.id].origin;
            println!("state {now:7.2} {} {} {name} at {:.0} {:.0} {:.0}", self.world.ents[self.id].name, if master { "master" } else { "package" }, at.x, at.y, at.z);
        }
        // A machine with no START is a `statemap`: the character has no packages, so it runs the
        // behaviours itself, and each new state ends the last one's.
        let acts = !master || map.find("START").is_none();
        let layer = Layer { map, state, entered: now, limit, left: false };
        self.brain.other_died = false;
        // Kept, one stray shot would count again at every look and turn a teammate on the player
        // (`TURN_AGAINST_PLAYER` wants eight).
        self.brain.hurt_by_player = false;
        self.brain.projectile_close = false;
        self.brain.threshold.exceeded = false;
        self.brain.rolled.clear();
        self.brain.no_path = false;
        if master {
            self.brain.master = Some(layer);
        } else {
            self.brain.package = Some(layer);
        }
        if acts {
            self.brain.pain.felt();
            self.brain.attacked = false;
        }
        // The machine's own walk belongs to the behaviour that started it; a new state ends it.
        // (A walk a script gave is not careful, and goes on.)
        let mut leftover = None;
        let drift = self.actor.drift;
        if acts {
            self.brain.result = None;
            self.brain.torso_result = None;
            self.brain.behavior = None;
            self.brain.torso = None;
            self.brain.marked = None;
            self.brain.volley = None;
            self.stop_holding();
            self.actor.turn_speed = None;
            self.actor.drift = None;
            if self.actor.walk.as_ref().is_some_and(|w| w.careful) {
                leftover = self.actor.walk.take().map(|w| w.clip.to_ascii_lowercase());
            }
        }
        if let Some(clip) = self.first_passing(&data.legs) {
            let same = self.actor.body.as_ref().is_some_and(|t| t.name == clip.to_ascii_lowercase());
            match &mut self.actor.body {
                // The same clip goes on, still moving it if it did.
                Some(track) if same => {
                    track.renew();
                    self.actor.drift = drift.filter(|d| *d == Drift::Clip);
                }
                _ => {
                    self.actor.drift = None;
                    self.actor.play(self.assets, &clip, true);
                }
            }
            self.actor.walk = None;
        }
        if let Some(clip) = self.first_passing(&data.torso) {
            self.actor.play_torso(self.assets, &clip, true);
        }
        for call in &data.entry {
            self.command(call);
        }
        if let Some(call) = data.behavior {
            self.start_behavior(call);
        }
        if let Some(call) = data.torso_behavior {
            self.brain.torso = Some(Running { call, start: now, moving: false, work: None });
            self.brain.volley = None;
        }
        // Still in the old walk's clip with nowhere to go: it stands, rather than walking on the spot.
        if let Some(clip) = leftover {
            if self.actor.walk.is_none() && self.actor.body.as_ref().is_some_and(|t| t.name == clip) {
                self.actor.rest(self.assets);
            }
        }
    }
    fn number(args: &[String], i: usize, or: f32) -> f32 {
        args.get(i).and_then(|a| a.parse().ok()).unwrap_or(or)
    }
    fn counted(&mut self, kind: &str, name: &str) {
        *self.world.unknown.entry(format!("ai {kind}: {name}")).or_default() += 1;
    }
    /// `setbehaviorpackage name`: that package, with its master machine set aside in SCRIPTED until
    /// something (often the package, once it is done) sets another state; `auto` starts the machine
    /// again (gamex86.dll `0x100bb838`).
    fn scripted_package(&mut self, name: &str) {
        let auto = name.eq_ignore_ascii_case("auto");
        if let Some(map) = self.brain.master.as_ref().map(|l| l.map.clone()) {
            self.leave(true);
            self.enter(true, map, if auto { "START" } else { "SCRIPTED" });
        }
        if !auto {
            self.command(&Call { name: "usebehaviorpackage".into(), args: vec![name.to_owned()] });
        }
    }
    /// `childusebehaviorpackage part package`: one of its parts takes up a package; its own
    /// master state stays as it is (gamex86.dll `0x100bbb04`).
    fn tell_part(&mut self, part: &str, name: &str) {
        let Some(map) = package(self.world, self.assets, name) else { return self.counted("package", name) };
        let Some(id) = self.world.part_of(self.id, part) else { return };
        let Some(mut actor) = self.world.ents[id].actor.take() else { return };
        if let Some(mut brain) = actor.brain.take() {
            let mut cx = Context { world: &mut *self.world, assets: &mut *self.assets, solid: self.solid, id, actor: &mut actor, brain: &mut brain };
            cx.leave(false);
            cx.enter(false, map, "START");
            actor.brain = Some(brain);
        }
        self.world.ents[id].actor = Some(actor);
    }
    fn command(&mut self, call: &Call) {
        let now = self.world.time;
        let a = call.args.first().map(String::as_str).unwrap_or("");
        match call.name.as_str() {
            "childusebehaviorpackage" => self.tell_part(a, call.args.get(1).map_or("", String::as_str)),
            "usebehaviorpackage" => {
                if let Some(map) = package(self.world, self.assets, a) {
                    self.leave(false);
                    self.enter(false, map, "START");
                } else {
                    self.counted("package", a);
                }
            }
            "setvartime" => {
                self.brain.vars.insert(a.to_ascii_lowercase(), now);
            }
            "setvar" => {
                self.brain.words.insert(a.to_ascii_lowercase(), call.args.get(1).map_or("", |v| v.trim_matches('"')).to_ascii_lowercase());
            }
            "selectclosestenemy" | "evaluateenemies" => self.look_round(),
            "clearcurrentenemy" | "forgetenemies" => {
                self.brain.enemy = None;
                self.brain.told_enemy = false;
            }
            "groupattack" => self.group_attack(),
            "sendeventtogroup" => self.tell_group(call),
            "attackplayer" => self.brain.enemy = Some(self.world.player),
            "failmission" => {
                let at = self.world.time + Self::number(&call.args, 0, 0.);
                self.world.fails_at = Some(self.world.fails_at.map_or(at, |t| t.min(at)));
            }
            "turntowardsenemy" => {
                if let Some(enemy) = self.brain.enemy {
                    self.face(self.world.stance(enemy));
                }
            }
            "turntowardsplayer" => self.face(self.world.ents[self.world.player].origin),
            "gotonextstage" => self.brain.stage += 1,
            "havething" => {
                let thing = Self::number(&call.args, 0, 0.) as i32;
                if Self::number(&call.args, 1, 1.) != 0. {
                    self.actor.things.insert(thing);
                } else {
                    self.actor.things.remove(&thing);
                }
            }
            "gotostage" => self.brain.stage = Self::number(&call.args, 0, 0.) as i32,
            "runthread" => self.world.start_thread(a, Some(self.id)),
            "playsound" => {
                let origin = self.world.ents[self.id].origin;
                self.world.events.push(Event::Sound(super::world::sound_path(a), origin));
            }
            "visiondistance" => self.brain.vision = Self::number(&call.args, 0, VISION),
            "fov" => self.brain.fov = Self::number(&call.args, 0, FOV),
            "setactivationdelay" => self.brain.activation.1 = Self::number(&call.args, 0, 0.),
            "startactivationtimer" => self.brain.activation.0 = self.world.time,
            "followcombatrange" => self.brain.follow_combat_range.0 = Self::number(&call.args, 0, 512.),
            "followcombatrangemin" => self.brain.follow_combat_range.1 = Self::number(&call.args, 0, 256.),
            "actortype" => self.actor.actor_type = a.to_ascii_lowercase(),
            // Its whole group changes sides (gamex86.dll `0x100bc5d8` hands them `actortype`).
            "groupactortype" => {
                self.actor.actor_type = a.to_ascii_lowercase();
                for member in self.world.group_of(self.id) {
                    if let Some(actor) = &mut self.world.ents[member].actor {
                        actor.actor_type = a.to_ascii_lowercase();
                    }
                }
            }
            "setmasterstate" => {
                if let Some(map) = self.brain.master.as_ref().map(|l| l.map.clone()) {
                    self.leave(true);
                    self.enter(true, map, a);
                }
            }
            "cleararmoradaptions" => {
                if let Some(armour) = self.world.rules.adaptive {
                    (armour.forget)(self.world);
                }
            }
            "setdamagethreshold" => self.brain.threshold = Threshold::new(Self::number(&call.args, 0, 0.), Self::number(&call.args, 1, -1.)),
            "cleardamagethreshold" => self.brain.threshold.restart(self.world.time),
            "useactorweapon" => self.actor.weapon = a.to_ascii_lowercase(),
            "cleartorsoanim" | "resettorso" => self.actor.torso = None,
            "headwatchtarget" => {
                self.actor.head_target = match a.to_ascii_lowercase().as_str() {
                    "enemy" => self.brain.enemy,
                    "player" => Some(self.world.player),
                    _ => None,
                };
            }
            "unreservecurrenthelpernode" => self.world.nav.release(self.id),
            // Bookkeeping that nothing else reads yet; they change nothing a player would see.
            "incontext" => super::talk::remark(self.world, self.assets, self.id, self.actor, a),
            "setposturestate" | "printmessage" | "saveofflasthitbone" | "setheadwatchmaxdistance" | "archetype" | "resistance" | "removeresistance" | "noshadow" | "shadow" | "weaponanimon" => {}
            other => {
                if !self.actor.flag_command(other, &call.args) {
                    self.counted("command", other);
                }
            }
        }
    }
    fn face(&mut self, point: Vec3) {
        let d = point - self.world.ents[self.id].origin;
        if d.truncate().length() > 1. {
            self.actor.turn = Some(d.y.atan2(d.x).to_degrees());
        }
    }
    fn enemy_point(&self) -> Option<Vec3> {
        self.brain.enemy.map(|e| self.world.stance(e))
    }
    fn go(&mut self, point: Vec3, clip: &str) -> bool {
        let Some(solid) = self.solid else { return false };
        let from = self.world.ents[self.id].origin;
        // Already there: nothing to walk, and no walking clip to start and stop at once.
        if from.truncate().distance(point.truncate()) <= 8. && (from.z - point.z).abs() < 32. {
            return true;
        }
        let Some(path) = self.world.nav.route(solid, from, point) else {
            self.brain.no_path = true;
            return false;
        };
        self.walk_path(path, clip);
        true
    }
    fn walk_path(&mut self, path: VecDeque<Vec3>, clip: &str) {
        let clip = if clip.is_empty() { "walk" } else { clip };
        if self.actor.play(self.assets, clip, true) || self.actor.body.is_some() {
            self.actor.walk = Some(Walk { path, clip: clip.to_owned(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
        }
    }
    /// A place to walk to within `spread` degrees either side of `heading`: up to `far` away, as
    /// far as is clear, and no nearer than `near`. The walk is over 16 units short of that
    /// (`0x1003c517`; a walk here ends within 4 of its goal). Five tries (gamex86.dll `0x1003aa18` to
    /// `0x1003aeb4`).
    fn random_point(&self, heading: f32, spread: f32, far: f32, near: f32) -> Option<Vec3> {
        let solid = self.solid?;
        let from = self.world.ents[self.id].origin;
        (0..5).find_map(|_| {
            let (sin, cos) = (heading + macroquad::rand::gen_range(-spread, spread)).to_radians().sin_cos();
            let ahead = vec3(cos, sin, 0.);
            let clear = Nav::clear_length(solid, from, from + ahead * far);
            (clear >= near && clear > 0.).then(|| from + ahead * (clear - 12.).max(0.))
        })
    }
    /// `MoveRandomDirection ( clip , distance , least , mode , repeat , combat )`: mode 0 any way,
    /// 1 within 45 degrees of ahead, 2 within 45 of behind. False if no way is clear. With the
    /// combat flag it stays turned to its enemy (gamex86.dll `0x10114891`), and its weapon's hold
    /// gives the clip for the way it goes; the clip named is for a hold or a body without one.
    fn wander(&mut self, args: &[String]) -> bool {
        let number = |i: usize, or: f32| Self::number(args, i, or);
        let facing = self.actor.facing;
        let (heading, spread) = match number(3, 0.) as i32 {
            1 => (facing, 45.),
            2 => (facing + 180., 45.),
            _ => (facing, 180.),
        };
        let Some(point) = self.random_point(heading, spread, number(1, 256.), number(2, 96.)) else { return false };
        let clip = args.first().cloned().unwrap_or_default();
        let combat = number(5, 0.) != 0.;
        let mut clip = clip;
        if combat {
            let from = self.world.ents[self.id].origin;
            let way = (point - from).truncate();
            let ahead = self.enemy_point().map_or(Vec2::from_angle(facing.to_radians()), |e| (e - from).truncate());
            if let Some(w) = super::acting::weapon_info(self.world, self.assets, self.actor) {
                let own = w.hold.walk_clip(way.y.atan2(way.x).to_degrees() - ahead.y.atan2(ahead.x).to_degrees());
                if !own.is_empty() && self.actor.play(self.assets, own, true) {
                    clip = own.to_owned();
                }
            }
        }
        self.walk_path(VecDeque::from([point]), &clip);
        if let Some(walk) = &mut self.actor.walk {
            walk.faces_enemy = combat;
        }
        true
    }
    /// Does this behaviour pick another way at each walk's end, and never finish by itself?
    fn wanders_on(name: &str, args: &[String]) -> bool {
        matches!(name, "moverandomdirection" | "wander") && Self::number(args, 4, 0.) != 0.
    }
    /// `CircleStrafeEntity ( who , clip , distance , side )`: the way to go now (gamex86.dll
    /// `0x10170408`). Straight across the line to its target when within the distance, closing in
    /// at about 50 degrees when further; more across, then backing away, when that is blocked.
    /// Side 0 keeps to its right, others to its left. False with no one to circle.
    fn circle(&mut self, args: &[String]) -> bool {
        let player = args.first().is_some_and(|a| a.eq_ignore_ascii_case("player"));
        let Some(target) = (if player { Some(self.world.player) } else { self.brain.enemy }) else { return false };
        let from = self.world.ents[self.id].origin;
        let to = self.world.stance(target);
        let ahead = (to - from).y.atan2((to - from).x).to_degrees();
        let side = if Self::number(args, 3, 0.) == 0. { -1. } else { 1. };
        let some = |least: f32| least + macroquad::rand::gen_range(0f32, 10.);
        let near = from.distance(to) < Self::number(args, 2, 64.);
        let ways = [if near { 90. } else { some(45.) }, some(80.), some(120.)].map(|off| ahead + side * off);
        // How far ahead the game looks is not known; one step of 64 units is assumed.
        let clear = |way: &f32| self.side_clear(way - self.actor.facing, 64.);
        let way = ways.into_iter().find(clear).unwrap_or(ways[1]);
        // A sideways clip keeps it facing its target; one that runs ahead faces the way it goes
        // (assumed).
        let sideways = self.actor.body.as_ref().is_some_and(|t| {
            let way = travel(&t.animation);
            way.y.abs() > way.x.abs()
        });
        self.actor.drift = Some(Drift::Heading(way));
        self.actor.turn = Some(if sideways { ahead } else { way });
        true
    }
    fn start_behavior(&mut self, call: Call) {
        let now = self.world.time;
        let clip = call.args.first().cloned().unwrap_or_default();
        let number = |i: usize, or: f32| Self::number(&call.args, i, or);
        let mut moving = false;
        // A behaviour's own turn speed lasts while it runs (gamex86.dll saves the old speed at
        // its Begin and puts it back at its End).
        self.actor.turn_speed = None;
        self.stop_holding();
        match call.name.as_str() {
            // `RotateToEntity ( speed , clip [, "player"] )` (gamex86.dll `0x10042010`).
            "rotatetoentity" => {
                self.actor.turn_speed = Some(number(0, 60.));
                if let Some(c) = call.args.get(1) {
                    self.actor.play(self.assets, c, true);
                }
            }
            // `Watch ( speed )`, default 360 (`0x1015d5cc`).
            "watch" => self.actor.turn_speed = Some(number(0, 360.)),
            // `WatchEntity ( time , speed , clip … )`: arg 2 a speed (Derived from its Begin,
            // `0x10056c74`). With arg 4 set the clip plays once, and its end ends the watch.
            "watchentity" => {
                self.actor.turn_speed = Some(number(1, 60.));
                if let Some(c) = call.args.get(2) {
                    self.actor.play(self.assets, c, number(3, 0.) == 0.);
                }
            }
            "closeinonenemy" => {
                if let Some(point) = self.enemy_point() {
                    moving = self.go(point, &clip);
                }
                if !moving {
                    self.brain.result = Some(false);
                }
            }
            "closeinonplayer" | "groupfollow" => {
                let point = self.world.ents[self.world.player].origin;
                let clip = if call.name == "groupfollow" { "run".to_owned() } else { clip.clone() };
                moving = self.go(point, &clip);
                if !moving {
                    self.brain.result = Some(false);
                }
            }
            "moverandomdirection" | "wander" => {
                moving = self.wander(&call.args);
                if !moving && Self::wanders_on(&call.name, &call.args) {
                    // It stands idle and looks again.
                    self.actor.rest(self.assets);
                    moving = true;
                } else if !moving {
                    self.brain.result = Some(false);
                }
            }
            "movefromconeoffire" => {
                // Step aside, off the line the player is walking or looking along, to whichever
                // side is clear; in a corridor, on ahead of the player (distance assumed).
                let from = self.world.ents[self.id].origin;
                let ahead = self.world.arsenal.forward.truncate().normalize_or_zero().extend(0.);
                let goal = self.in_the_way().and_then(|side| {
                    let solid = self.solid?;
                    [side, -side, (side + ahead).normalize(), (ahead - side).normalize(), ahead]
                        .into_iter()
                        .map(|s| from + s * 96.)
                        .find(|&g| Nav::clear(solid, from, g))
                });
                match goal {
                    Some(goal) => {
                        self.walk_path(VecDeque::from([goal]), &clip);
                        moving = true;
                    }
                    None => self.brain.result = Some(false),
                }
            }
            "backawayfromenemy" => {
                // `( clip , distance , least )`: `MoveRandomDirection`'s mode 2, taken from its
                // enemy rather than from its own facing (assumed: it faces its enemy).
                let from = self.world.ents[self.id].origin;
                let away = self.enemy_point().map(|e| (from - e).truncate().normalize_or_zero()).filter(|d| *d != Vec2::ZERO);
                match away.and_then(|d| self.random_point(d.y.atan2(d.x).to_degrees(), 45., number(1, 96.), number(2, 64.))) {
                    Some(goal) => {
                        self.walk_path(VecDeque::from([goal]), &clip);
                        moving = true;
                    }
                    None => self.brain.result = Some(false),
                }
            }
            "gotocurrenthelpernode" | "gotohelpernode" | "patrol" | "work" | "gotoliftposition" => {
                if call.name == "patrol" {
                    self.next_patrol_node();
                } else if call.name == "gotoliftposition" {
                    let volume = self.world.call_volume_for(self.id).map(|v| self.world.ents[v].name.clone());
                    self.brain.node = volume.and_then(|v| self.world.nav.lift_node(&v, self.id));
                } else if call.name == "work" && self.brain.node.is_none() {
                    let from = self.world.ents[self.id].origin;
                    self.brain.node = self.world.nav.helper(from, 512., 0, true, self.id, self.node_id());
                }
                let point = self.brain.node.map(|n| self.world.nav.nodes[n].origin);
                match point {
                    Some(point) => {
                        moving = self.go(point, &clip);
                        if !moving {
                            self.brain.result = Some(false);
                        }
                    }
                    None => self.brain.result = Some(false),
                }
            }
            // Aim, pre-fire clip, fire clip, post-fire clip, idle clip (not used here; its use is
            // assumed to be the posture afterwards), then the least and most seconds to aim and
            // to fire (gamex86.dll `0x10048890`, `0x10049050`).
            "stationaryfirecombat" => {
                if let Some(point) = self.enemy_point() {
                    self.face(point);
                }
                self.brain.stand = (0, now + between((number(5, 0.), number(6, 0.))));
                self.actor.play(self.assets, &clip, true);
            }
            "doattack" | "simplemelee" | "dobeamattack" => {
                if let Some(point) = self.enemy_point() {
                    self.face(point);
                }
                // No clip named: the swing the weapon's hold gives (`HoldBatleth`'s `Melee`).
                let weapon = super::acting::weapon_info(self.world, self.assets, self.actor);
                let chosen = if clip.is_empty() {
                    let swing = weapon.as_ref().map(|w| w.hold.melee.clone()).filter(|m| !m.is_empty());
                    swing.unwrap_or_else(|| format!("{}_fire", self.actor.weapon))
                } else {
                    clip.clone()
                };
                if !self.actor.play(self.assets, &chosen, false) {
                    // Nothing to swing it with: it can't strike.
                    let swung = weapon.is_some_and(|w| w.melee);
                    if !swung {
                        self.shoot_now();
                    }
                    self.brain.result = Some(!swung);
                }
            }
            "playanim" => {
                self.actor.play(self.assets, &clip, false);
            }
            // `Strafe ( side )`: 0 left, 1 right, 2 either, and the other if that is blocked
            // (gamex86.dll `0x1016f0a4`, `0x1016f154`). It needs 64 units clear that way, and its
            // clip, `strafe_…` or a ducking character's `roll_…`, carries it.
            "strafe" => {
                let first = match number(0, 0.) as i32 {
                    2 => macroquad::rand::gen_range(0, 2),
                    side => side,
                };
                let sides = if number(0, 0.) == 2. { vec![first, 1 - first] } else { vec![first] };
                let clip = sides.into_iter().find(|&s| self.side_clear(if s == 0 { 90. } else { -90. }, 64.)).map(|s| {
                    // (Characters here have no ducking posture yet, so they always strafe.)
                    if s == 0 { "strafe_left" } else { "strafe_right" }
                });
                match clip {
                    Some(clip) if self.actor.play(self.assets, clip, false) => self.actor.drift = Some(Drift::Clip),
                    _ => self.brain.result = Some(false),
                }
            }
            "teleporttoplayer" => self.brain.result = Some(self.teleport(&call)),
            "animatedteleporttoplayer" | "animatedteleporttoposition" => {
                self.brain.stand = (0, now);
                let first = if call.name == "animatedteleporttoplayer" { clip.as_str() } else { call.args.get(2).map_or("", String::as_str) };
                if !self.actor.play(self.assets, first, false) {
                    self.brain.result = Some(false);
                }
            }
            // `GotoHelperNodeNearestEnemy kind clip range`: to the free node of that kind nearest
            // its enemy (gamex86.dll `0x10034e49`; the range is from the enemy, assumed).
            "gotohelpernodenearestenemy" => {
                let kind = match clip.to_ascii_lowercase().as_str() {
                    "cover" => kind::COVER,
                    "patrol" => kind::PATROL,
                    "custom" => kind::CUSTOM,
                    _ => kind::COMBAT,
                };
                let near = self.brain.enemy.map(|e| self.world.stance(e));
                let node = near.and_then(|p| self.world.nav.helper(p, number(2, 1024.), kind, false, self.id, self.node_id()));
                let walk = call.args.get(1).cloned().unwrap_or_default();
                match node.map(|n| (n, self.world.nav.nodes[n].origin)) {
                    Some((n, point)) => {
                        self.brain.node = Some(n);
                        moving = self.go(point, &walk);
                        if !moving {
                            self.brain.result = Some(false);
                        }
                    }
                    None => self.brain.result = Some(false),
                }
            }
            "circlestrafeentity" => {
                let clip = call.args.get(1);
                self.brain.circled = (self.world.ents[self.id].origin, 0);
                if !clip.is_some_and(|c| self.actor.play(self.assets, c, true)) || !self.circle(&call.args) {
                    self.brain.result = Some(false);
                }
            }
            "holdposition" => {
                let held = self.brain.holding.take().unwrap_or_default();
                self.brain.holding = Some(Holding { arms: held.arms, twitching: held.twitching, ..Holding::default() });
                self.hold_still();
            }
            "investigate" => self.start_investigating(&clip, number(1, 0.)),
            "usealarm" => self.start_node_errand("alarm", &clip),
            // Its argument isn't read: it always walks (gamex86.dll `0x1017ccf8`).
            "hibernate" => self.start_node_errand("hibernate", "walk"),
            // `LeapToEnemy ( angle )`: lobbed at where its enemy stands now, going up at that many
            // degrees; an angle that never gets there throws it nowhere (gamex86.dll: Begin
            // `0x10145fc0`, the Jump it steers by `0x10116188`, the arc `0x10211790`). It plays
            // `jump`, unless its state names a clip (assumed: the small bugs' bites on the way).
            "leaptoenemy" => {
                let from = self.world.ents[self.id].origin;
                let named = self.brain.package.as_ref().or(self.brain.master.as_ref()).is_some_and(|l| !l.map.states[l.state].legs.is_empty());
                match self.enemy_point() {
                    Some(to) => {
                        self.face(to);
                        self.actor.walk = None;
                        self.actor.thrown = super::arsenal::lob(from, to, number(0, 45.), super::arsenal::falling(self.world)).map(|w| w.0);
                        if !named {
                            self.actor.play(self.assets, "jump", false);
                        }
                    }
                    None => self.brain.result = Some(false),
                }
            }
            other => self.counted("behavior", other),
        }
        self.brain.behavior = Some(Running { call, start: now, moving, work: None });
    }
    /// `work` at its node: run the node's entry thread, face the way the node does and play its
    /// clip (`setnodeanim`), looping unless the node waits for it to end, until the work is done
    /// as `NodeWork` says; then the node's exit thread runs and the behaviour succeeds (gamex86.dll
    /// `0x102442fc` starts the exit thread; the entry thread on arrival, `0x1005a83c`, assumed).
    /// A patroller's stop at a node goes the same way, and then it walks on to the next.
    fn work_at_node(&mut self) {
        let now = self.world.time;
        let patrol = self.brain.behavior.as_ref().is_some_and(|r| r.call.name == "patrol");
        let node = self.brain.node.map(|n| self.world.nav.nodes[n].clone());
        let work = self.brain.behavior.as_ref().and_then(|r| r.work);
        let done = match work {
            Some(NodeWork::Until(until)) => now >= until,
            Some(NodeWork::ClipEnd) => self.actor.body.as_ref().is_none_or(|t| t.done()),
            Some(NodeWork::Forever) => false,
            None => {
                let Some(node) = &node else {
                    self.brain.result = Some(true);
                    return;
                };
                if !node.entry_thread.is_empty() {
                    self.world.start_thread(&node.entry_thread, Some(self.id));
                }
                if let Some(angle) = node.angle {
                    self.actor.turn = Some(angle);
                }
                let stay = if patrol { NodeWork::patrol(node, now) } else { Some(NodeWork::of(node.wait_for_anim, node.wait, now)) };
                let stay = stay.unwrap_or(NodeWork::Until(now));
                let played = !node.anim.is_empty() && self.actor.play(self.assets, &node.anim, stay != NodeWork::ClipEnd);
                if !played {
                    self.actor.rest(self.assets);
                }
                if let Some(running) = &mut self.brain.behavior {
                    running.work = Some(stay);
                }
                false
            }
        };
        if done {
            self.actor.rest(self.assets);
            if let Some(node) = node.filter(|n| !n.exit_thread.is_empty()) {
                self.world.start_thread(&node.exit_thread, Some(self.id));
            }
            if patrol && self.walk_to_next_patrol_node() {
                return;
            }
            self.brain.result = Some(true);
        }
    }
    /// Its stop at a node over, a patroller walks on to that node's target. False at the chain's
    /// end, or with no way there.
    fn walk_to_next_patrol_node(&mut self) -> bool {
        let Some(node) = self.brain.node else { return false };
        let Some(next) = self.world.nav.by_name(&self.world.nav.nodes[node].target.clone()).filter(|&n| n != node) else { return false };
        let clip = self.brain.behavior.as_ref().and_then(|r| r.call.args.first().cloned()).unwrap_or_default();
        if let Some(running) = &mut self.brain.behavior {
            running.work = None;
        }
        self.brain.node = Some(next);
        let to = self.world.nav.nodes[next].origin;
        self.go(to, &clip)
    }
    /// A patrol walks past the nodes that don't ask it to stop: nearing the node it walks to, the
    /// way on to that node's target is added to the walk. At the chain's end the walk ends and the
    /// behaviour is done. (Inferred: m1l1a's drones walk their loops; stopping and starting at
    /// every node made them hitch.)
    fn extend_patrol(&mut self) {
        let Some(solid) = self.solid else { return };
        let from = self.world.ents[self.id].origin;
        let last = self.actor.walk.as_ref().filter(|w| w.path.len() == 1).and_then(|w| w.path.front().copied());
        let Some(last) = last.filter(|p| p.truncate().distance(from.truncate()) <= 32.) else { return };
        let Some(node) = self.brain.node.filter(|&n| self.world.nav.nodes[n].origin.distance(last) < 1.) else { return };
        if NodeWork::patrol(&self.world.nav.nodes[node], 0.).is_some() {
            return;
        }
        let target = self.world.nav.nodes[node].target.clone();
        let Some(next) = self.world.nav.by_name(&target).filter(|&n| n != node) else { return };
        let to = self.world.nav.nodes[next].origin;
        let Some(route) = self.world.nav.route(solid, last, to) else { return };
        self.brain.node = Some(next);
        if let Some(walk) = &mut self.actor.walk {
            walk.path.extend(route);
        }
    }
    /// Is this patroller at a node that asks it to stop?
    fn patrol_stops(&self) -> bool {
        self.brain.behavior.as_ref().is_some_and(|r| r.work.is_some()) || self.brain.node.is_some_and(|n| NodeWork::patrol(&self.world.nav.nodes[n], 0.).is_some())
    }
    /// On along a patrol route: its node's target, or the nearest one within 512 to start from
    /// (gamex86.dll `0x1003cb24`).
    fn next_patrol_node(&mut self) {
        let from = self.world.ents[self.id].origin;
        let next = self.brain.node.and_then(|n| {
            let target = self.world.nav.nodes[n].target.clone();
            self.world.nav.by_name(&target)
        });
        self.brain.node = next.or_else(|| self.world.nav.helper(from, 512., kind::PATROL, false, self.id, self.node_id()));
    }
    /// Someone it heard is its enemy now, if it has none, when it sees them or there is a way to
    /// them (gamex86.dll `0x101190cc`); it keeps them like one its group told it of.
    fn think_of_noise(&mut self) {
        let Some((maker, when)) = self.brain.heard.take() else { return };
        let stale = self.world.time - when > super::noise::FRESH;
        if stale || !self.actor.ai || self.brain.enemy.is_some() || !self.alive(maker) || !self.is_enemy_of_mine(maker) {
            return;
        }
        let (from, to) = (self.world.ents[self.id].origin, self.world.ents[maker].origin);
        if self.sees(maker) || self.solid.is_some_and(|s| self.world.nav.route(s, from, to).is_some()) {
            self.brain.enemy = Some(maker);
            self.brain.told_enemy = true;
            if std::env::var_os("ARENAVM_TRACE_NOISE").is_some() {
                println!("noise {:7.2} #{} {} goes after #{maker}", self.world.time, self.id, self.world.ents[self.id].name);
            }
        }
    }
    fn custom_in_range(&mut self, custom: &str, range: f32) -> bool {
        let from = self.world.ents[self.id].origin;
        let found = self.world.nav.custom(from, range, custom, self.id, self.node_id());
        if found.is_some() {
            self.brain.node = found;
        }
        found.is_some()
    }
    /// How an errand's walk goes: still going, or whether it got there.
    fn walked(&mut self) -> Option<bool> {
        match &self.actor.walk {
            Some(walk) if walk.failed => {
                self.actor.walk = None;
                Some(false)
            }
            Some(_) => None,
            None => Some(true),
        }
    }
    /// Has it turned the way it was told to?
    fn turned(&self) -> bool {
        self.actor.turn.is_none_or(|to| ((to - self.actor.facing + 540.).rem_euclid(360.) - 180.).abs() < 5.)
    }
    /// `Investigate ( clip , time , stay , search clip , search time )` (gamex86.dll `0x10154320`):
    /// to where it heard the noise, for up to `time` seconds.
    fn start_investigating(&mut self, clip: &str, time: f32) {
        /// Nearer than this it doesn't walk at all.
        const NEAR: f32 = 100.;
        self.actor.flags.insert("investigating".to_owned());
        let from = self.world.ents[self.id].origin;
        self.brain.errand = Errand { step: 0, until: self.world.time + time, home: (from, self.actor.facing) };
        if let Some(at) = self.brain.noise_at.filter(|at| at.distance(from) >= NEAR) {
            if !self.go(at, clip) {
                self.brain.errand.until = self.world.time;
            }
        }
    }
    /// There (within 96 units), stopped or out of time, it searches; then, if `stay` is 0, it is
    /// done, and otherwise it walks back in up to twice the time and turns as it was.
    fn investigate(&mut self, args: &[String]) {
        const ARRIVED: f32 = 96.;
        let now = self.world.time;
        let text = |i: usize| args.get(i).map_or("", |a| a.trim_matches('"')).to_owned();
        let errand = self.brain.errand;
        match errand.step {
            0 => {
                let near = self.brain.noise_at.is_none_or(|at| at.distance(self.world.ents[self.id].origin) <= ARRIVED);
                if near || now >= errand.until || self.walked().is_some() {
                    self.actor.walk = None;
                    if !self.actor.play(self.assets, &text(3), true) {
                        self.actor.rest(self.assets);
                    }
                    self.brain.errand = Errand { step: 1, until: now + Self::number(args, 4, 0.), ..errand };
                }
            }
            1 if now >= errand.until => {
                self.actor.rest(self.assets);
                if Self::number(args, 2, 0.) == 0. {
                    return self.done_investigating();
                }
                self.brain.errand = Errand { step: 2, until: now + 2. * Self::number(args, 1, 0.), ..errand };
                if !self.go(errand.home.0, &text(0)) {
                    self.done_investigating();
                }
            }
            2 if now >= errand.until || self.walked().is_some() => {
                self.actor.walk = None;
                self.actor.rest(self.assets);
                self.actor.turn = Some(errand.home.1);
                self.brain.errand.step = 3;
            }
            3 if self.turned() => self.done_investigating(),
            _ => {}
        }
    }
    fn done_investigating(&mut self) {
        self.actor.flags.remove("noiseheard");
        self.actor.flags.remove("investigating");
        self.brain.noise_at = None;
        self.brain.result = Some(true);
    }
    /// To the nearest node of a custom type: the one the machine's condition found, or one within
    /// 512 units. With none, it has failed.
    fn start_node_errand(&mut self, custom: &str, clip: &str) {
        self.brain.errand = Errand { step: 0, ..Errand::default() };
        let known = self.brain.node.is_some_and(|n| self.world.nav.nodes[n].custom.eq_ignore_ascii_case(custom));
        if !known && !self.custom_in_range(custom, 512.) {
            self.brain.result = Some(false);
        } else if !self.go_to_node(clip) {
            self.brain.errand = Errand { step: LATER, until: self.world.time, ..Errand::default() };
        }
    }
    fn go_to_node(&mut self, clip: &str) -> bool {
        let point = self.brain.node.map(|n| self.world.nav.nodes[n].origin);
        point.is_some_and(|p| self.go(p, clip))
    }
    /// `UseAlarm ( clip )` (gamex86.dll `0x10055fc0`): at the alarm, its clip once and its exit
    /// thread, which sounds it; then it turns to its enemy and is done.
    fn use_alarm(&mut self) {
        let node = self.brain.node.map(|n| self.world.nav.nodes[n].clone());
        let Some(node) = node else { return self.brain.result = Some(false) };
        match self.brain.errand.step {
            0 => match self.walked() {
                Some(true) => {
                    self.actor.rest(self.assets);
                    self.actor.turn = node.angle;
                    self.brain.errand.step = 1;
                }
                Some(false) => {
                    self.actor.rest(self.assets);
                    self.brain.result = Some(false);
                }
                None => {}
            },
            1 if self.turned() => {
                self.actor.play(self.assets, &node.anim, false);
                self.brain.errand.step = 2;
            }
            2 if self.actor.body.as_ref().is_none_or(|t| t.done()) => {
                self.world.start_thread(&node.exit_thread, Some(self.id));
                self.actor.rest(self.assets);
                if let Some(point) = self.enemy_point() {
                    self.face(point);
                }
                self.brain.errand.step = 3;
            }
            3 if self.turned() => self.brain.result = Some(true),
            LATER => self.brain.result = Some(false),
            _ => {}
        }
    }
    /// `Hibernate` (gamex86.dll `0x1017d598`): a drone walks to its alcove, settles into it and
    /// stays, for as long as each thought's roll keeps within its `hibernate` tendency; then it
    /// comes out and is done. No way there, it tries once more a second or so later.
    fn hibernate(&mut self) {
        let now = self.world.time;
        let over = self.actor.body.as_ref().is_none_or(|t| t.done());
        match self.brain.errand.step {
            0 => match self.walked() {
                Some(true) => {
                    self.actor.rest(self.assets);
                    self.actor.turn = self.brain.node.and_then(|n| self.world.nav.nodes[n].angle);
                    self.brain.errand.step = 1;
                }
                Some(false) => {
                    self.actor.rest(self.assets);
                    self.brain.errand = Errand { step: LATER, until: now + macroquad::rand::gen_range(0.5f32, 1.5), ..self.brain.errand };
                }
                None => {}
            },
            LATER if now >= self.brain.errand.until => {
                if self.go_to_node("walk") {
                    self.brain.errand.step = 0;
                } else {
                    self.brain.result = Some(false);
                }
            }
            1 if self.turned() => {
                let [down, _, _] = self.world.rules.clips.alcove.unwrap_or_default();
                self.actor.play(self.assets, down, false);
                self.brain.errand.step = 2;
            }
            2 if over => {
                let [_, asleep, _] = self.world.rules.clips.alcove.unwrap_or_default();
                self.actor.play(self.assets, asleep, true);
                self.brain.errand.step = 3;
            }
            3 => {
                let stays = self.actor.tendencies.get("hibernate").copied().unwrap_or(0.);
                if macroquad::rand::gen_range(0f32, 1.) > stays {
                    let [_, _, up] = self.world.rules.clips.alcove.unwrap_or_default();
                    self.actor.play(self.assets, up, false);
                    self.brain.errand.step = 4;
                }
            }
            4 if over => {
                self.actor.flags.remove("inalcove");
                self.brain.result = Some(true);
            }
            _ => {}
        }
    }
    fn stop_holding(&mut self) {
        if let Some(held) = &mut self.brain.holding {
            held.over = true;
        }
    }
    /// The start of a hold: the weapon's gun-idle clip on the arms, by whether it has an enemy, or
    /// the whole body in `idle` with no weapon or no such clip (gamex86.dll `0x10039a48`).
    fn hold_still(&mut self) {
        let until = self.world.time + macroquad::rand::gen_range(0f32, HOLD_TIME);
        let hold = super::acting::weapon_info(self.world, self.assets, self.actor).map(|w| w.hold.clone());
        let clip = hold.map(|h| if self.brain.enemy.is_some() { h.combat_idle } else { h.calm_idle }).unwrap_or_default();
        // Its legs come out of the fidget (assumed).
        let fidgeted = self.brain.holding.as_ref().is_some_and(|h| h.twitching);
        let playing = self.actor.torso.as_ref().is_some_and(|t| t.name == clip && !t.done());
        let armed = !clip.is_empty() && (playing || self.actor.play_torso(self.assets, &clip, true));
        if fidgeted || !armed && self.actor.body.as_ref().is_none_or(|t| t.name != "idle") {
            self.actor.rest(self.assets);
        }
        if let Some(held) = &mut self.brain.holding {
            (held.until, held.twitching) = (until, false);
            let before = std::mem::replace(&mut held.arms, armed.then_some(clip));
            if !armed {
                let_go(self.actor, before);
            }
        }
    }
    /// One step of `HoldPosition`: it never ends by itself.
    fn hold_position(&mut self) {
        let now = self.world.time;
        let Some(held) = self.brain.holding.clone() else { return };
        if held.twitching {
            if self.actor.body.as_ref().is_none_or(|t| t.done()) {
                self.hold_still();
                if let Some(held) = &mut self.brain.holding {
                    held.next_twitch = now + TWITCH_WAIT;
                }
            }
            return;
        }
        if now < held.until {
            return;
        }
        if now >= held.next_twitch {
            // The weapon's fidget, which most weapons lack, or `twitch` with none (`0x10039db8`).
            let clip = match super::acting::weapon_info(self.world, self.assets, self.actor) {
                Some(w) if self.brain.enemy.is_some() => w.hold.combat_twitch.clone(),
                Some(w) => w.hold.calm_twitch.clone(),
                None => "twitch".into(),
            };
            if !clip.is_empty() && self.actor.play(self.assets, &clip, false) {
                let_go(self.actor, held.arms);
                if let Some(held) = &mut self.brain.holding {
                    (held.twitching, held.arms) = (true, None);
                }
                return;
            }
        }
        self.hold_still();
    }
    fn run_behaviors(&mut self) {
        let now = self.world.time;
        if let Some(running) = &self.brain.behavior {
            let (name, args, start, moving) = (running.call.name.clone(), running.call.args.clone(), running.start, running.moving);
            let number = |i: usize, or: f32| Self::number(&args, i, or);
            if self.brain.result.is_none() {
                match name.as_str() {
                    _ if moving && Self::wanders_on(&name, &args) => {
                        if self.actor.walk.as_ref().is_none_or(|w| w.failed) {
                            self.actor.walk = None;
                            if !self.wander(&args) {
                                self.actor.rest(self.assets);
                            }
                        }
                    }
                    _ if moving => {
                        if self.actor.walk.as_ref().is_some_and(|w| w.failed) {
                            self.actor.walk = None;
                            self.actor.rest(self.assets);
                            self.brain.result = Some(false);
                        } else if self.actor.walk.is_none() && (name == "work" || name == "patrol" && self.patrol_stops()) {
                            self.work_at_node();
                        } else if self.actor.walk.is_none() && name == "patrol" && self.walk_to_next_patrol_node() {
                            // It was standing on the node it was to walk to: on to the next.
                        } else if self.actor.walk.is_none() {
                            self.brain.result = Some(true);
                        } else if name == "closeinonenemy" {
                            let close = self.brain.enemy.is_some_and(|e| self.distance_to(e) <= number(1, 256.));
                            if close {
                                self.actor.walk = None;
                                self.actor.rest(self.assets);
                                self.brain.result = Some(true);
                            }
                        } else if name == "patrol" {
                            self.extend_patrol();
                        } else if name == "closeinonplayer" || name == "groupfollow" {
                            let wanted = if name == "groupfollow" { number(0, 256.) } else { number(1, 256.) };
                            if self.distance_to(self.world.player) <= wanted {
                                self.actor.walk = None;
                                self.actor.rest(self.assets);
                                self.brain.result = Some(true);
                            }
                        }
                    }
                    // In the air it goes over to `fall`; down again it plays `land`, and that's
                    // the end of it (`0x103115d0`).
                    "leaptoenemy" => {
                        let (clip, over) = self.actor.body.as_ref().map_or((String::new(), true), |t| (t.name.clone(), t.done()));
                        if self.actor.thrown.is_some() {
                            if clip == "jump" && over {
                                self.actor.play(self.assets, "fall", true);
                            }
                        } else if clip == "land" {
                            if over {
                                self.brain.result = Some(true);
                            }
                        } else if now > start && !(matches!(clip.as_str(), "jump" | "fall") && self.actor.play(self.assets, "land", false)) {
                            self.brain.result = Some(true);
                        }
                    }
                    "holdposition" => self.hold_position(),
                    "investigate" => self.investigate(&args),
                    "usealarm" => self.use_alarm(),
                    "hibernate" => self.hibernate(),
                    "watchentity" => {
                        if let Some(point) = self.enemy_point() {
                            self.face(point);
                        }
                        // gamex86.dll `0x10057047`.
                        let played = number(3, 0.) != 0. && self.actor.body.as_ref().is_none_or(|t| t.done());
                        if played || watched_enough(number(0, 1.), now - start) {
                            self.actor.turn_speed = None;
                            self.brain.result = Some(true);
                        }
                    }
                    // Done when facing it to within 1.5 degrees; with nothing to turn to it fails
                    // (gamex86.dll Evaluate `0x100426b0`).
                    "rotatetoentity" => {
                        let player = args.get(2).is_some_and(|a| a.eq_ignore_ascii_case("player"));
                        let target = if player { Some(self.world.player) } else { self.brain.enemy };
                        match target {
                            Some(target) => {
                                let d = self.world.stance(target) - self.world.ents[self.id].origin;
                                let want = d.y.atan2(d.x).to_degrees();
                                let off = (want - self.actor.facing + 180.).rem_euclid(360.) - 180.;
                                if off.abs() < 1.5 {
                                    self.actor.turn = None;
                                    self.actor.turn_speed = None;
                                    self.brain.result = Some(true);
                                } else {
                                    self.face(self.world.stance(target));
                                }
                            }
                            None => {
                                self.actor.turn_speed = None;
                                self.brain.result = Some(false);
                            }
                        }
                    }
                    // It keeps watching its enemy; with none it is done (`0x1015d5cc`).
                    "watch" => match self.enemy_point() {
                        Some(point) => self.face(point),
                        None => {
                            self.actor.turn_speed = None;
                            self.brain.result = Some(true);
                        }
                    },
                    "circlestrafeentity" => {
                        // Three thoughts in one place, within 1.5 units, and it has failed
                        // (gamex86.dll `0x10170368`).
                        let at = self.world.ents[self.id].origin;
                        let (last, still) = self.brain.circled;
                        self.brain.circled = if at.distance(last) < 1.5 { (last, still + 1) } else { (at, 0) };
                        if self.brain.circled.1 >= 3 || !self.circle(&args) {
                            self.actor.drift = None;
                            self.brain.result = Some(false);
                        }
                    }
                    "animatedteleporttoplayer" | "animatedteleporttoposition" => {
                        if self.actor.body.as_ref().is_none_or(|t| t.done()) {
                            if self.brain.stand.0 == 1 {
                                self.brain.result = Some(true);
                            } else {
                                let call = running.call.clone();
                                let last = args.get(if name == "animatedteleporttoplayer" { 1 } else { 3 }).cloned().unwrap_or_default();
                                self.brain.stand.0 = 1;
                                let went = self.teleport(&call);
                                // It comes back whether or not it found a place.
                                if !self.actor.play(self.assets, &last, false) || !went {
                                    self.brain.result = Some(went);
                                }
                            }
                        }
                    }
                    "stationaryfirecombat" => {
                        if let Some(point) = self.enemy_point() {
                            self.face(point);
                        }
                        let named = |i: usize| args.get(i).map(|a| a.trim_matches('"')).filter(|a| !a.is_empty());
                        let over = self.actor.body.as_ref().is_none_or(|t| t.done());
                        let (step, until) = self.brain.stand;
                        // 0 aims, 1 plays the pre-fire clip, 2 fires, 3 plays the post-fire clip.
                        let next = match step {
                            0 => (now >= until).then_some(1),
                            1 => over.then_some(2),
                            2 if !self.brain.enemy.is_some_and(|e| self.line_clear(e)) => {
                                self.brain.result = Some(false);
                                None
                            }
                            2 => (now >= until).then_some(3),
                            _ => over.then_some(4),
                        };
                        if let Some(mut step) = next {
                            if step == 1 && !named(1).is_some_and(|c| self.actor.play(self.assets, c, false)) {
                                step = 2;
                            }
                            if step == 2 {
                                let time = (Self::number(&args, 7, 0.), Self::number(&args, 8, 0.));
                                self.brain.stand.1 = now + between(time);
                                if !named(2).is_some_and(|c| self.actor.play(self.assets, c, true)) {
                                    self.brain.result = Some(false);
                                }
                            }
                            if step == 3 && !named(3).is_some_and(|c| self.actor.play(self.assets, c, false)) {
                                step = 4;
                            }
                            self.brain.stand.0 = step;
                            if step == 4 {
                                self.brain.result = Some(true);
                            }
                        }
                    }
                    "strafe" | "doattack" | "simplemelee" | "dobeamattack" | "playanim" => {
                        if self.actor.body.as_ref().is_none_or(|t| t.done()) {
                            self.brain.result = Some(true);
                        }
                    }
                    _ => {}
                }
            }
        }
        // A sniper's shot (`SnipeEnemy`, gamex86.dll class `0x100472ec`): aim at the enemy for the
        // first argument's seconds, then one shot, and the behaviour is done. The second argument
        // is a timer too, which holds the aim where it is, so the enemy can still step away (what
        // it does is derived). The last three move the aim aside, each axis by up to twice its
        // number (`0x10046744`): a first shot that is meant to miss.
        if let Some(torso) = self.brain.torso.as_ref().filter(|t| t.call.name == "snipeenemy") {
            if self.brain.torso_result.is_none() {
                let number = |n: usize, or: f32| Self::number(&torso.call.args, n, or);
                let start = torso.start;
                let ready = start + number(0, 2.);
                let hold = start + number(1, f32::INFINITY);
                let aside = vec3(number(2, 0.), number(3, 0.), number(4, 0.));
                // Held for this shot, not left over from an earlier one.
                let held = self.brain.held_aim.filter(|(since, _)| *since == start).map(|(_, at)| at);
                // Once the aim is held, the shot goes there whether or not the enemy is still in
                // sight (assumed).
                match self.brain.enemy.filter(|e| held.is_some() || self.line_clear(*e)) {
                    Some(enemy) => {
                        let at = held.unwrap_or(self.world.stance(enemy) + HEIGHT);
                        if held.is_none() && now >= hold {
                            self.brain.held_aim = Some((start, at));
                        }
                        self.face(at);
                        if now >= ready {
                            let part = || macroquad::rand::gen_range(0f32, 2.);
                            let aim = at + aside * vec3(part(), part(), part());
                            self.shoot_at(Some(aim));
                            self.brain.torso_result = Some(true);
                        }
                    }
                    None => self.brain.torso_result = Some(false),
                }
            }
        }
        let volley = self.brain.torso.as_ref().is_some_and(|t| t.call.name == "torsoaimandfireweapon");
        if volley && self.brain.torso_result.is_none() {
            // An enemy out of sight is still aimed at: only the end of aiming asks for a clear
            // shot. With no enemy at all the volley fails (assumed).
            match self.brain.enemy {
                Some(enemy) => {
                    self.face(self.world.stance(enemy));
                    self.volley();
                }
                None => {
                    self.actor.torso = None;
                    self.brain.volley = None;
                    self.brain.torso_result = Some(false);
                }
            }
        }
    }
    /// One step of `torsoAimAndFireWeapon` (gamex86.dll Evaluate `0x10054ee4`): pre-fire, aim,
    /// fire and post-fire, as the weapon's hold says (see `Hold`) and as its arguments say (see
    /// `VolleyArgs`). A clip the character doesn't have is passed over.
    fn volley(&mut self) {
        let now = self.world.time;
        let args = self.brain.torso.as_ref().map(|t| VolleyArgs::read(&t.call.args)).unwrap_or_default();
        let hold = super::acting::weapon_info(self.world, self.assets, self.actor).map(|w| w.hold.clone());
        let hold = hold.unwrap_or_else(|| Hold { fire: format!("{}_fire", self.actor.weapon), ..Hold::default() });
        // The shot test that ends aiming: `CAN_SHOOT_ENEMY`'s (gamex86.dll `0x1010b394`, Derived).
        let clear = self.brain.enemy.is_some_and(|e| self.line_clear(e));
        let torso_done = |actor: &Actor| actor.torso.as_ref().is_none_or(|t| t.done());
        for _ in 0..5 {
            let shots = self.actor.shots;
            let first = first_phase(!hold.prefire.is_empty(), args.aim_only);
            let v = self.brain.volley.get_or_insert(Volley { phase: first, started: false, until: 0., wait_clip: false, shots, plays: 0 });
            match v.phase {
                Phase::Aim => {
                    if !v.started {
                        v.started = true;
                        v.until = now + between(hold.aim_time);
                        let timed = hold.aim_time.1 > 0.;
                        let played = self.actor.play_torso(self.assets, &hold.aim, timed);
                        v.wait_clip = played && !timed;
                    }
                    let over = if v.wait_clip { torso_done(self.actor) } else { now >= v.until };
                    match aim_check(over, clear, args) {
                        Aimed::Still => return,
                        Aimed::Failed => {
                            // Failing here ends the volley even when it repeats (`0x10055035`).
                            self.actor.torso = None;
                            self.brain.volley = None;
                            self.brain.torso_result = Some(false);
                            return;
                        }
                        // Aim only: aim again, for as long as the state lasts.
                        Aimed::Done if args.aim_only => {
                            if v.wait_clip {
                                v.started = false;
                            } else {
                                v.until = now + between(hold.aim_time);
                            }
                            return;
                        }
                        Aimed::Done => {
                            v.phase = Phase::Fire;
                            v.started = false;
                        }
                    }
                }
                Phase::PreFire | Phase::PostFire => {
                    let clip = if v.phase == Phase::PreFire { &hold.prefire } else { &hold.postfire };
                    if !v.started {
                        v.started = true;
                        if !clip.is_empty() && self.actor.play_torso(self.assets, clip, false) {
                            return;
                        }
                    } else if !torso_done(self.actor) {
                        return;
                    }
                    if v.phase == Phase::PreFire {
                        v.phase = Phase::Aim;
                        v.started = false;
                        continue;
                    }
                    // Done. Repeating starts again from the beginning (`0x10054f50`).
                    self.brain.volley = None;
                    if !args.repeat {
                        self.actor.torso = None;
                        self.brain.torso_result = Some(true);
                        return;
                    }
                }
                Phase::Fire => {
                    if !v.started {
                        v.started = true;
                        v.until = now + between(hold.fire_time);
                        if self.actor.play_torso(self.assets, &hold.fire, false) {
                            return;
                        }
                        // No firing clip to say when: one shot now, at most one a second (assumed).
                        v.phase = Phase::PostFire;
                        v.started = false;
                        if now >= self.brain.next_shot {
                            self.shoot_now();
                        }
                        continue;
                    } else if !torso_done(self.actor) && !(hold.shots == 0 && hold.fire_time.1 > 0. && now >= v.until) {
                        return;
                    } else {
                        v.plays = v.plays.saturating_add(1);
                    }
                    let fired = self.actor.shots.wrapping_sub(v.shots);
                    let enough = if hold.shots > 0 {
                        fired >= hold.shots || v.plays >= hold.shots
                    } else if hold.fire_time.1 > 0. {
                        now >= v.until
                    } else {
                        true
                    };
                    if !enough && self.actor.play_torso(self.assets, &hold.fire, false) {
                        return;
                    }
                    v.phase = Phase::PostFire;
                    v.started = false;
                }
            }
        }
    }
    /// A shot for a character with no firing clip to say when.
    fn shoot_now(&mut self) {
        self.shoot_at(None);
    }
    /// Shoot at a point, or at the enemy itself with none given.
    fn shoot_at(&mut self, aim: Option<Vec3>) {
        self.brain.next_shot = self.world.time + 1.;
        if self.actor.weapon.is_empty() || self.actor.weapon == "none" {
            return;
        }
        let enemy = self.brain.enemy;
        fire(self.world, self.assets, self.solid, self.id, self.actor, enemy, aim);
    }
    fn have_path_to_enemy(&mut self) -> bool {
        let Some(point) = self.enemy_point() else { return false };
        let Some(solid) = self.solid else { return false };
        let from = self.world.ents[self.id].origin;
        self.world.nav.route(solid, from, point).is_some()
    }
    /// Whether this character stands close in front of the player (`IN_THE_WAY`): within 96 units
    /// and inside a cone 60 degrees each side of where the player faces (both assumed). Gives the
    /// side to step to, away from the player's line.
    /// Is it in the player's way (`IN_THE_WAY`), and which way is aside? The game's strategos
    /// (gamex86.dll `0x102d9120`) says so when the player comes at it armed: within 200 units and
    /// within 0.75 of the player's speed, moving towards it with a bullet or projectile weapon out,
    /// and it within 30 degrees of the player's view. A touch from the player counts too
    /// (`dotouch`); here, the player moving while their bodies meet (assumed: the 34-unit reach of
    /// pushing aside).
    fn in_the_way(&self) -> Option<Vec3> {
        let me = self.world.ents[self.id].origin;
        let player = self.world.ents[self.world.player].origin;
        let ahead = self.world.arsenal.forward.truncate().normalize_or_zero();
        let off = (me - player).truncate();
        let velocity = self.world.player_velocity.truncate();
        let speed = velocity.length();
        let coming = speed > 1. && velocity.dot(off) > 0.;
        let touching = coming && off.x.abs() <= 34. && off.y.abs() <= 34. && (me.z - player.z).abs() < 64.;
        let armed = self.world.arsenal.weapon().is_some_and(|w| w.modes[0].bullet || !w.modes[0].projectile_path.is_empty());
        let d = off.length();
        let in_view = ahead != Vec2::ZERO && off.normalize_or_zero().dot(ahead) >= 30f32.to_radians().cos();
        let walking_at = coming && armed && d < 200. && d <= 0.75 * speed && in_view;
        if !(walking_at || touching) {
            return None;
        }
        let across = if ahead == Vec2::ZERO { velocity.normalize_or_zero() } else { ahead };
        let side = vec2(-across.y, across.x);
        Some((if off.dot(side) >= 0. { side } else { -side }).extend(0.))
    }
    fn helper_in_range(&mut self, range: f32, kind_flag: u32, work: bool) -> bool {
        let from = self.world.ents[self.id].origin;
        let found = self.world.nav.helper(from, range, kind_flag, work, self.id, self.node_id());
        if found.is_some() {
            self.brain.node = found;
        }
        found.is_some()
    }
    /// `VALID_COMBAT_NODE_IN_RANGE ( range , from player )` (gamex86.dll `0x100f8fac`): the node its
    /// present one points to, or else the free one with the shortest walk; it needs no view of the
    /// enemy. With none it has no node.
    fn combat_node(&mut self, range: f32, from_player: f32) -> bool {
        let nav = &self.world.nav;
        let next = self.brain.node.and_then(|n| nav.by_name(&nav.nodes[n].target));
        if let Some(next) = next.filter(|&n| nav.nodes[n].helper && nav.nodes[n].flags & kind::COMBAT != 0) {
            self.world.nav.hold(next, self.id);
            self.brain.node = Some(next);
            return true;
        }
        self.brain.node = self.fighting_node(kind::COMBAT, range, from_player, |_| true);
        if self.brain.node.is_none() {
            self.world.nav.release(self.id);
        }
        self.brain.node.is_some()
    }
    /// `VALID_COVER_NODE_IN_RANGE ( range , from enemy , from player )` (`0x100f8ae8`): one that
    /// something hides from its enemy. With none it keeps the node it has.
    fn cover_node(&mut self, range: f32, from_enemy: f32, from_player: f32) -> bool {
        let (Some(enemy), Some(solid)) = (self.brain.enemy, self.solid) else { return false };
        let foe = self.world.stance(enemy);
        let eye = foe + if enemy == self.world.player { TARGET_TOP } else { TARGET_MIDDLE };
        let found = self.fighting_node(kind::COVER, range, from_player, |p| {
            let trace = solid.shot_sweep(p, eye, Vec3::ZERO);
            foe.distance(p) >= from_enemy && (trace.start_solid || trace.fraction <= COVERED)
        });
        if found.is_some() {
            self.brain.node = found;
        }
        found.is_some()
    }
    fn fighting_node(&mut self, kind: u32, range: f32, from_player: f32, fits: impl Fn(Vec3) -> bool) -> Option<usize> {
        let solid = self.solid?;
        // `usefollowrangefornodes`: as far as it follows, and not quite so far for cover.
        let range = if self.actor.flag("usefollowrangefornodes") {
            let (far, near) = self.brain.follow_combat_range;
            let follow = if self.brain.enemy.is_some() { far } else { near };
            if kind == kind::COVER { follow * 0.85 } else { follow }
        } else {
            range
        };
        // The dead hold nothing (`0x100d6d30`), nor do the removed (assumed).
        let ents = &self.world.ents;
        self.world.nav.reserved.retain(|_, &mut who| ents.get(who).is_some_and(|e| !e.removed && e.actor.as_ref().is_some_and(|a| a.health > 0.)));
        let search = Search { kind, range, node_id: self.node_id() };
        let (from, player) = (self.world.ents[self.id].origin, self.world.stance(self.world.player));
        self.world.nav.fighting_node(solid, from, &search, self.id, |p| player.distance(p) >= from_player && fits(p))
    }
    /// Whether someone is aiming at it (`DefaultStrategos`, gamex86.dll `0x102d9410`): an aimer
    /// nearer than its cone distance (128 unless set) whose aim's yaw is within 5 degrees of the
    /// line to it. The first one found counts: `Some(true)` if that is the player and nearer than
    /// 128, which is `IN_PLAYER_CONE_OF_FIRE` too.
    fn cone_of_fire(&self) -> Option<bool> {
        let me = self.world.ents[self.id].origin;
        let range = self.actor.cone_distance;
        for (other, e) in self.world.ents.iter().enumerate() {
            if other == self.id || e.removed || e.hidden {
                continue;
            }
            let player = other == self.world.player;
            let yaw = if player {
                let f = self.world.arsenal.forward;
                f.y.atan2(f.x).to_degrees()
            } else {
                match &e.actor {
                    Some(a) if a.health > 0. && a.brain.is_some() => a.facing,
                    _ => continue,
                }
            };
            if in_cone(e.origin, yaw, me, range) {
                return Some(player && e.origin.distance(me) < PLAYER_CONE_DISTANCE);
            }
        }
        None
    }
    fn condition(&mut self, c: &Cond) -> bool {
        let now = self.world.time;
        let number = |i: usize, or: f32| Self::number(&c.args, i, or);
        let first = c.args.first().map(String::as_str).unwrap_or("");
        let enemy_range = self.brain.enemy.map(|e| self.distance_to(e));
        match c.name.as_str() {
            "IN_AI_MODE" => self.actor.ai,
            "HAVE_ENEMY" => self.brain.enemy.is_some(),
            "TIME_DONE" => self
                .brain
                .package
                .as_ref()
                .and_then(|l| l.limit)
                .is_none_or(|t| now >= t),
            "ANIM_DONE" => self.actor.body.as_ref().is_none_or(|t| t.done()),
            "POSTURE_ANIM_DONE" | "TORSO_ANIM_DONE" => true,
            "BEHAVIOR_SUCCESS" => self.brain.result == Some(true),
            "BEHAVIOR_FAILED" => self.brain.result == Some(false),
            // True too in a state that starts none (gamex86.dll `0x100f02cc`): a Predator's second
            // claw goes straight from its wind-up to the blow.
            "BEHAVIOR_DONE" => self.brain.result.is_some() || self.brain.behavior.is_none(),
            "TORSO_BEHAVIOR_DONE" => self.brain.torso_result.is_some(),
            "TORSO_BEHAVIOR_FAILED" => self.brain.torso_result == Some(false),
            // With a second argument of 1 it rolls once in a state, and is false after that.
            "CHANCE" => {
                let once = number(1, 0.) == 1.;
                let key = c.args.join(",");
                if once && !self.brain.rolled.insert(key) {
                    false
                } else {
                    macroquad::rand::gen_range(0f32, 1.) < number(0, 0.5)
                }
            }
            "RANGE" | "ANY_ENEMY_IN_RANGE" => match self.brain.enemy {
                Some(enemy) => self.within(enemy, number(0, 256.), &c.args),
                None => false,
            },
            // `ENEMY_WITHIN_RANGE ( min , max )`: both ends included (gamex86.dll, Read).
            "ENEMY_WITHIN_RANGE" => {
                let (low, high) = if c.args.len() >= 2 { (number(0, 0.), number(1, 256.)) } else { (0., number(0, 256.)) };
                enemy_range.is_some_and(|d| d >= low && d <= high)
            }
            "PLAYER_RANGE" => {
                // Arg 2 is a height either way, arg 3 flat (Derived).
                let h = number(1, 0.);
                let flat = number(2, 0.);
                let args = [String::new(), h.to_string(), (-h).to_string(), flat.to_string()];
                self.within(self.world.player, number(0, 256.), &args)
            }
            "PLAYER_NEAR_ME" => self.distance_to(self.world.player) <= 128.,
            // While it has an enemy the combat pair applies (gamex86.dll `0x100f9ab0`/`0x100fa150`).
            "FOLLOW_TARGET_OUT_OF_RANGE" => self.distance_to(self.world.player) >= self.follow_ranges().0,
            "WITHIN_FOLLOW_TARGET_MIN_RANGE" => self.distance_to(self.world.player) <= self.follow_ranges().1,
            "SHOW_PAIN" => self.brain.pain.shown,
            "PAIN" => self.brain.pain.real,
            "SMALL_PAIN" => self.brain.pain.small,
            // Struck, even if its armour took the harm.
            "ATTACKED" => self.brain.attacked,
            "ATTACKED_BY_PLAYER" => self.brain.hurt_by_player,
            "ACTORTYPE" => self.actor.actor_type.eq_ignore_ascii_case(first),
            "SHOULD_DO_ACTION" => {
                let chance = self.actor.tendencies.get(&first.to_ascii_lowercase()).copied().unwrap_or(0.);
                chance > 0. && macroquad::rand::gen_range(0f32, 1.) < chance
            }
            "IN_THE_WAY" => self.in_the_way().is_some(),
            "OTHER_DIED" => self.brain.other_died,
            "TURRET_MODE" => self.actor.flag("turretmode"),
            "DISABLED" => self.actor.flag("disabled"),
            "CRIPPLED" => self.actor.flag("crippled"),
            "IN_ALCOVE" => self.actor.flag("inalcove"),
            "ACTOR_FLAG" => self.actor.flag(&first.trim_matches('"').to_ascii_lowercase()),
            "IN_CONE_OF_FIRE" => self.cone_of_fire().is_some(),
            "IN_PLAYER_CONE_OF_FIRE" => self.cone_of_fire() == Some(true),
            "PLAYER_IN_CALL_VOLUME" => self.world.call_volume_for(self.id).is_some(),
            "HAVE_PATH_TO_ENEMY" => self.have_path_to_enemy(),
            // A clear shot needs only the line (gamex86.dll `0x1010b394`, Derived): one aiming
            // faces its enemy. Seeing, attacking and melee use sight, field of view included.
            "CAN_SHOOT_ENEMY" => self.brain.enemy.is_some_and(|e| self.line_clear(e)),
            "CAN_ATTACK_ENEMY" | "CAN_SEE_ENEMY" | "ALLOWED_TO_MELEE_ENEMY" => {
                self.brain.enemy.is_some_and(|e| self.sees(e))
            }
            "CAN_SEE_PLAYER" => self.sees(self.world.player),
            "HAVE_ACTIVE_WEAPON" => !self.actor.weapon.is_empty() && self.actor.weapon != "none",
            "HEALTH" => self.actor.health < number(0, 0.),
            "HEALTH_PERCENT_LESS_THAN" => self.actor.health / self.actor.max_health.max(1.) * 100. < number(0, 0.),
            "STAGE" => self.brain.stage == number(0, 0.) as i32,
            "VALID_WORK_NODE_IN_RANGE" => self.helper_in_range(number(0, 256.), 0, true),
            "VALID_PATROL_NODE_IN_RANGE" => self.helper_in_range(number(0, 256.), kind::PATROL, false),
            "VALID_COMBAT_NODE_IN_RANGE" => self.combat_node(number(0, 256.), number(1, FROM_PLAYER)),
            "VALID_COVER_NODE_IN_RANGE" => self.cover_node(number(0, 256.), number(1, 0.), number(2, FROM_PLAYER)),
            "VALID_CUSTOM_NODE_IN_RANGE" => self.custom_in_range(first.trim_matches('"'), number(1, 256.)),
            "CHECK_VAR_TIME_DIFFERENCE" => {
                now - self.brain.vars.get(&first.to_ascii_lowercase()).copied().unwrap_or(0.) > number(1, 0.)
            }
            // One never set holds nothing, which is not `"true"`.
            "CHECK_VAR" => {
                let wanted = c.args.get(1).map_or("", |v| v.trim_matches('"'));
                self.brain.words.get(&first.to_ascii_lowercase()).map_or("", String::as_str).eq_ignore_ascii_case(wanted)
            }
            "NOISE_HEARD" => self.actor.flag("noiseheard"),
            "VALID_HIBERNATE_NODE_IN_RANGE" => self.custom_in_range("hibernate", number(0, 256.)),
            "NO_PATH" => self.brain.no_path,
            "HAS_THING" => self.actor.things.contains(&(number(0, 0.) as i32)),
            // Both ends included (gamex86.dll, Read).
            "HEALTH_PERCENT_IN_RANGE" => {
                let percent = if self.actor.max_health > 0. { self.actor.health / self.actor.max_health * 100. } else { 0. };
                percent >= number(0, 0.) && percent <= number(1, 100.)
            }
            // The enemy's bearing from the way it faces, within [a, b] degrees (Derived).
            "CHECK_ENEMY_YAW_RANGE" => match self.enemy_point() {
                Some(point) => {
                    let d = point - self.world.ents[self.id].origin;
                    let off = (d.y.atan2(d.x).to_degrees() - self.actor.facing + 180.).rem_euclid(360.) - 180.;
                    off >= number(0, -180.) && off <= number(1, 180.)
                }
                None => false,
            },
            // A hostile character strictly within range, measured in 3D; the player doesn't
            // count (gamex86.dll, Read; the player's exclusion Derived).
            "ANY_ENEMIES_NEARBY" => {
                let range = number(0, 256.);
                (0..self.world.ents.len()).any(|other| {
                    other != self.id && other != self.world.player && self.alive(other) && self.is_enemy_of_mine(other) && self.distance_to(other) < range
                })
            }
            "ACTIVATION_DELAY_DONE" => now >= self.brain.activation.0 + self.brain.activation.1,
            "LEFT_CLEAR" => self.side_clear(90., number(0, 64.)),
            "RIGHT_CLEAR" => self.side_clear(-90., number(0, 64.)),
            "REAR_CLEAR" => self.side_clear(180., number(0, 64.)),
            "TALKING" => self.world.ents[self.id].talking(now),
            "BONE_DAMAGED" => self.brain.hurt_bone.eq_ignore_ascii_case(first),
            "MOD" => self.brain.hurt_means.eq_ignore_ascii_case(first),
            // Its argument, if any, is how many seconds away it may be.
            "INCOMING_PROJECTILE" => {
                let within = c.args.first().and_then(|a| a.parse().ok());
                self.brain.incoming.is_some_and(|(shot, from)| now >= from && super::arsenal::bears_on(self.world, self.solid, shot, self.id, within))
            }
            "ENEMY_PROJECTILE_CLOSE" => self.brain.projectile_close,
            "INCOMING_MELEE_ATTACK" => self.brain.enemy == Some(self.world.player) && super::arsenal::swing_reaches(self.world, self.solid, self.id),
            "DAMAGE_THRESHOLD_EXCEEDED" => self.brain.threshold.exceeded,
            // Adaptive armour counts as none: its amount is never set (assumed).
            "HAVE_ARMOR" => self.actor.guard.as_ref().is_some_and(|g| g.amount > 0.),
            "WEAPON_IS_MELEE" => super::acting::weapon_info(self.world, self.assets, self.actor).is_some_and(|w| w.melee),
            "CURRENT_NODE_COVERTYPE" => {
                let kind = self.brain.node.map(|n| self.world.nav.nodes[n].cover.as_str());
                kind.is_some_and(|k| if k.is_empty() { first.eq_ignore_ascii_case("none") } else { first.eq_ignore_ascii_case(k) })
            }
            // Its group's count of one kind, or of those already attacking its enemy
            // (`attackingenemy`), itself included; true with no group (gamex86.dll `0x1023cbec`,
            // `0x1023cc8c`).
            "GROUP_HAS_THIS_NAME_LESS_THAN" => self.group_count(|a| a.type_name.eq_ignore_ascii_case(first)).is_none_or(|n| (n as f32) < number(1, 0.)),
            "CURRENT_ENEMY_HAS_NUMATTACKERS_LESS_THAN" => {
                let enemy = self.brain.enemy;
                let mine = self.actor.flag("attackingenemy") as usize;
                let others = self.group_count_others(|a| a.flag("attackingenemy") && a.brain.as_ref().is_some_and(|b| b.enemy == enemy));
                others.is_none_or(|n| ((n + mine) as f32) < number(0, 0.))
            }
            // What these watch for doesn't happen yet.
            "REGION_DAMAGED" | "ENEMY_CAN_SEE_CURRENT_NODE" | "REQUESTED_POSTURE" | "AT_NODE" | "COUNT_MAX_REPEATS" | "COUNT_MAX_RETREAT_ATTEMPTS" | "COUNT_STRAFE_REPEATS" | "CHANGE_NODE" | "IS_AGGRESSIVE" | "LAST_STRAFE_SUCCESS" | "STAND" | "DUCK" | "FAST_DUCK" | "FAST_STAND" => false,
            other => {
                self.counted("condition", other);
                false
            }
        }
    }
}

/// Whether `other` is an enemy to a character of type `mine`.
pub fn hostile(world: &World, mine: &str, other: usize) -> bool {
    if other == world.player {
        return mine == "enemy";
    }
    let Some(them) = world.ents.get(other).and_then(|e| e.actor.as_ref()) else { return false };
    // `flags "+notarget"`: nothing picks it as an enemy (Borg drones a script keeps passive).
    if them.flag("notarget") {
        return false;
    }
    match mine {
        "enemy" => matches!(them.actor_type.as_str(), "teammate" | "friend"),
        "teammate" | "friend" => them.actor_type == "enemy",
        _ => false,
    }
}

/// Whether `target` is in the cone of fire of someone at `from` aiming along `yaw` (degrees):
/// nearer than `range` and within `CONE_YAW` of the aim, in yaw only.
fn in_cone(from: Vec3, yaw: f32, target: Vec3, range: f32) -> bool {
    let to = target - from;
    if to.length() >= range {
        return false;
    }
    let toward = to.y.atan2(to.x).to_degrees();
    let off = (toward - yaw + 540.).rem_euclid(360.) - 180.;
    off.abs() <= CONE_YAW
}

/// The weapon's shot, from what its definition says, aimed with its hold's spread. A weapon
/// still in its last shot's firing clip doesn't fire: a clip that asks on every frame
/// (`every fire`) fires as often as the weapon's own clip lets it. True if it fired.
pub fn fire(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor, target: Option<usize>, aim: Option<Vec3>) -> bool {
    let fired = shoot(world, assets, solid, id, actor, target, aim, false);
    if fired && super::acting::weapon_info(world, assets, actor).is_some_and(|w| w.stream) {
        actor.stream = firing_clip(actor);
    }
    fired
}

/// The clip a shot is fired in: the upper body's, or else the whole body's.
fn firing_clip(actor: &Actor) -> Option<String> {
    actor.torso.as_ref().or(actor.body.as_ref()).filter(|t| t.looping || !t.done()).map(|t| t.name.clone())
}

/// A streaming weapon set firing goes on, a bullet every server frame, until its clip ends
/// (gamex86.dll loops the weapon's own firing clip until the behaviour stops it, `0x1010bad0`).
/// It counts as the one shot.
pub fn stream(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor) {
    let target = actor.brain.as_ref().and_then(|b| b.enemy);
    if actor.health <= 0. || target.is_none() || firing_clip(actor) != actor.stream {
        actor.stream = None;
    } else {
        shoot(world, assets, solid, id, actor, target, None, true);
    }
}

#[allow(clippy::too_many_arguments)]
fn shoot(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor, target: Option<usize>, aim: Option<Vec3>, again: bool) -> bool {
    let Some(weapon) = super::acting::weapon_info(world, assets, actor) else { return false };
    if world.time < actor.weapon_ready {
        return false;
    }
    // A stream keeps to the server's rate whatever the frame rate is.
    actor.weapon_ready = if again { (actor.weapon_ready + weapon.refire).max(world.time) } else { world.time + weapon.refire };
    actor.shots += !again as u32;
    world.shot_noise(id);
    let origin = world.ents[id].origin;
    // ARENAVM_TRACE_WEAPON: each character's shot too, to count how often they fire.
    if !again && std::env::var_os("ARENAVM_TRACE_WEAPON").is_some() {
        println!("npc shot {:.2} {id} {} {}", world.time, world.ents[id].name, weapon.name);
    }
    if !again && !weapon.sound.is_empty() {
        world.events.push(Event::Sound(weapon.sound.clone(), origin));
    }
    let Some(target) = target else { return true };
    let from = origin + HEIGHT;
    let to = aim.unwrap_or(world.stance(target) + HEIGHT);
    if from.distance(to) > weapon.range {
        return true;
    }
    // The spread now: a narrowing one starts wide and closes in shot by shot.
    let hold = &weapon.hold;
    let spread = if hold.initial_spread > hold.spread.x {
        let now = actor.spread_now.map_or(hold.initial_spread, |s| (s * hold.spread_multiplier).max(hold.spread.x));
        actor.spread_now = Some(now);
        vec2(now, now * hold.spread.y / hold.spread.x.max(1.))
    } else {
        hold.spread
    };
    let ahead = (to - from).normalize_or_zero();
    // The hold's spread becomes the weapon's own (`0x1034e658`), which only bullets go by:
    // projectiles fly straight (`0x1033f8dc`).
    if !weapon.projectile.is_empty() {
        let path = weapon.projectile.clone();
        super::arsenal::launch(world, assets, &path, from, ahead, id);
        return true;
    }
    // Each bullet goes its own way; it hits if its line meets the target before a wall.
    let body = (world.stance(target) + TARGET_BOX.0, world.stance(target) + TARGET_BOX.1);
    let thing = Some(&world.ents[target]).filter(|e| target != world.player && e.actor.is_none());
    let (lo, hi) = thing.and_then(|e| world.damage_bounds_of(e)).unwrap_or(body);
    let mut damage = 0.;
    let mut shown_end = to;
    let mut any_hit = false;
    for _ in 0..weapon.bullets.max(1) {
        let direction = super::arsenal::stray(ahead, spread, weapon.range);
        let mut reach = weapon.range;
        if let Some(solid) = solid {
            let trace = solid.shot_sweep(from, from + direction * reach, Vec3::splat(1.));
            reach *= trace.fraction;
        }
        let hit = ray_box(from, direction, lo, hi).filter(|t| *t <= reach);
        if let Some(t) = hit {
            damage += weapon.damage;
            any_hit = true;
            reach = t;
        }
        shown_end = from + direction * reach;
    }
    // The weapon's own firing effects show the shot; a line only if it has none.
    let shown = actor.carried.is_some_and(|w| super::fx::weapon_fire(world, assets, solid, w, from, shown_end, any_hit));
    if !shown {
        world.tracers.push((from, shown_end, world.time + 0.08));
    }
    if damage > 0. {
        world.hurt(target, damage, Some(id));
    }
    true
}

/// A plain weapon when the definition is silent; every firing weapon in the data says.
pub fn default_weapon() -> Weapon {
    Weapon {
        name: String::new(),
        path: String::new(),
        damage: 5.,
        range: 2000.,
        sound: String::new(),
        projectile: String::new(),
        archetype: String::new(),
        bullets: 1,
        melee: false,
        refire: 0.,
        stream: false,
        hold: Hold::default(),
    }
}

/// How a character holds and fires a weapon: the gameplay database's `Hold<archetype>` object
/// for the weapon's archetype (`HoldMercPistol`). `torsoAimAndFireWeapon` runs a volley from it:
/// the pre-fire clip, the aim clip for a time between `AimTimeMin` and `AimTimeMax` (until the
/// clip ends if neither is given) and until there is a clear shot, the fire clip until
/// `ShotCount` shots are away or for a time between `FireTimeMin` and `FireTimeMax` (once if
/// neither is given), then the post-fire clip. A time of -1 means none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hold {
    pub aim: String,
    pub aim_time: (f32, f32),
    pub prefire: String,
    pub fire: String,
    pub fire_time: (f32, f32),
    pub postfire: String,
    /// The swing of a weapon that has one (`Melee`).
    pub melee: String,
    /// The arms' clip while holding position with an enemy and without (`CombatGunIdle`,
    /// `IdleGunIdle`), and the fidget between (`CombatGunTwitch`, `IdleGunTwitch`).
    pub combat_idle: String,
    pub calm_idle: String,
    pub combat_twitch: String,
    pub calm_twitch: String,
    /// Moving in a fight: ahead, to the left, to the right and backwards (`CombatWalk`,
    /// `CombatLStrafe`, `CombatRStrafe`, `CombatBackpedal`).
    pub combat_walks: [String; 4],
    pub shots: u32,
    /// How far across and up a bullet may stray over the weapon's range (`spreadx`, `spready`).
    pub spread: Vec2,
    /// A spread that starts wide and narrows by `SpreadMultiplier` with each shot, down to
    /// `spread` (the snipers').
    pub initial_spread: f32,
    pub spread_multiplier: f32,
}

impl Hold {
    pub fn read(gameplay: &crate::arena::gameplay::Gameplay, weapon: &Weapon) -> Self {
        let plain = Self { fire: format!("{}_fire", weapon.name), ..Self::default() };
        let holding = crate::games::active().rules.files.holding;
        let Some(o) = holding.filter(|_| !weapon.archetype.is_empty()).and_then(|start| gameplay.object(&format!("{start}{}", weapon.archetype))) else {
            return plain;
        };
        let clip = |key: &str| o.text(key).filter(|v| v.parse::<f32>().is_err()).unwrap_or("").to_ascii_lowercase();
        let time = |a: &str, b: &str| (o.number(a).unwrap_or(-1.), o.number(b).unwrap_or(-1.));
        Self {
            aim: clip("Aim"),
            aim_time: time("AimTimeMin", "AimTimeMax"),
            prefire: clip("PreFire"),
            fire: Some(clip("Fire")).filter(|c| !c.is_empty()).unwrap_or(plain.fire),
            fire_time: time("FireTimeMin", "FireTimeMax"),
            postfire: clip("PostFire"),
            melee: clip("Melee"),
            combat_idle: clip("CombatGunIdle"),
            calm_idle: clip("IdleGunIdle"),
            combat_twitch: clip("CombatGunTwitch"),
            calm_twitch: clip("IdleGunTwitch"),
            combat_walks: ["CombatWalk", "CombatLStrafe", "CombatRStrafe", "CombatBackpedal"].map(clip),
            shots: o.number("ShotCount").unwrap_or(0.).max(0.) as u32,
            spread: vec2(o.number("spreadx").unwrap_or(0.), o.number("spready").unwrap_or(0.)),
            initial_spread: o.number("InitialSpreadX").unwrap_or(0.),
            spread_multiplier: o.number("SpreadMultiplier").unwrap_or(1.),
        }
    }
}

impl Hold {
    /// The clip for going `off` degrees to the left of where the body is turned (gamex86.dll
    /// `0x1003b0c0`).
    pub fn walk_clip(&self, off: f32) -> &str {
        let off = (off + 180.).rem_euclid(360.) - 180.;
        &self.combat_walks[match off.abs() {
            a if a <= 25. => 0,
            a if a > 135. => 3,
            _ if off > 0. => 1,
            _ => 2,
        }]
    }
}

/// `torsoAimAndFireWeapon`'s four on/off arguments, in order (gamex86.dll `SetArgs`
/// `0x10054d14`). A missing one is off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct VolleyArgs {
    /// 1: fire even without a clear shot.
    blind: bool,
    /// 2: aim only; the volley never fires (retreating mercenaries, `( 0 , 1 )`).
    aim_only: bool,
    /// 3: when the volley ends, start it again and keep running.
    repeat: bool,
    /// 4: fail when aiming is over and there is no clear shot (teammates, `( 0 , 0 , 0 , 1 )`).
    need_clear: bool,
}

impl VolleyArgs {
    fn read(args: &[String]) -> Self {
        let on = |i: usize| args.get(i).and_then(|a| a.trim().parse::<f32>().ok()).is_some_and(|v| v != 0.);
        Self { blind: on(0), aim_only: on(1), repeat: on(2), need_clear: on(3) }
    }
}

/// Where a volley starts (gamex86.dll Begin `0x10054ea4`): with the pre-fire clip when the hold
/// has one and it will fire, otherwise with aiming.
fn first_phase(prefire: bool, aim_only: bool) -> Phase {
    if prefire && !aim_only { Phase::PreFire } else { Phase::Aim }
}

#[derive(Debug, PartialEq)]
enum Aimed {
    Still,
    Done,
    Failed,
}

/// Whether aiming is over (gamex86.dll `0x10054408`): its time (or clip) is up and there is a
/// clear shot or argument 1 says fire anyway. With no clear shot it fails with argument 4, and
/// otherwise keeps aiming.
fn aim_check(over: bool, clear: bool, args: VolleyArgs) -> Aimed {
    if !over {
        Aimed::Still
    } else if clear || args.blind {
        Aimed::Done
    } else if args.need_clear {
        Aimed::Failed
    } else {
        Aimed::Still
    }
}

/// Whether `WatchEntity` has watched for its time: a time of 0 has no end, and what runs beside it
/// (a volley from a combat node, for the player's team) ends the state (gamex86.dll `0x1005701c`).
fn watched_enough(time: f32, watched: f32) -> bool {
    time > 0. && watched >= time
}

/// Whether a line from `eye`, stopped by a wall at that fraction of it, gets as far as a box.
fn reaches_box(eye: Vec3, line: Vec3, fraction: f32, (lo, hi): (Vec3, Vec3)) -> bool {
    ray_box(eye, line.normalize_or_zero(), lo, hi).is_some_and(|t| t <= line.length() * fraction + 1.)
}

/// Is something that way (flat) within a field of view of `fov` degrees in all? 360 is all round.
fn in_field(facing: f32, fov: f32, toward: Vec2) -> bool {
    if fov >= 360. {
        return true;
    }
    let Some(dir) = toward.try_normalize() else { return true };
    let ahead = Vec2::from_angle(facing.to_radians());
    ahead.dot(dir) >= (fov * 0.5).to_radians().cos()
}

fn between((a, b): (f32, f32)) -> f32 {
    if b > a { macroquad::rand::gen_range(a, b) } else { a }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_field_of_view_is_75_degrees_either_side_flat() {
        use super::in_field;
        use macroquad::prelude::vec2;
        assert!(in_field(0., super::FOV, vec2(1., 0.)));
        assert!(in_field(0., super::FOV, vec2(1., 3.)), "71.6 degrees off");
        assert!(!in_field(0., super::FOV, vec2(1., 4.)), "76 degrees off");
        assert!(!in_field(0., super::FOV, vec2(-1., 0.)), "behind");
        assert!(in_field(90., super::FOV, vec2(0.2, 1.)));
        assert!(in_field(180., super::FOV, vec2(-1., -0.5)));
        assert!(in_field(0., 360., vec2(-1., 0.)), "all round");
        assert!(!in_field(0., 120., vec2(1., 3.)) && in_field(0., 120., vec2(1., 1.)), "60 degrees either side");
    }

    #[test]
    fn the_cone_of_fire_is_five_degrees_either_side_within_its_range() {
        let at = Vec3::ZERO;
        assert!(super::in_cone(at, 0., vec3(100., 0., 0.), 128.), "straight ahead");
        assert!(super::in_cone(at, 4., vec3(100., 0., 0.), 128.), "4 degrees off");
        assert!(!super::in_cone(at, 6., vec3(100., 0., 0.), 128.), "6 degrees off");
        assert!(!super::in_cone(at, 0., vec3(130., 0., 0.), 128.), "past its range");
        assert!(super::in_cone(at, 0., vec3(1000., 0., 0.), 1024.), "a longer range set by its definition");
        assert!(super::in_cone(at, 358., vec3(100., 3., 0.), 128.), "across 0 and 360");
        assert!(!super::in_cone(at, 180., vec3(100., 0., 0.), 128.), "behind");
    }

    use super::*;

    #[test]
    fn watching_for_no_time_goes_on() {
        assert!(!watched_enough(0., 0.) && !watched_enough(0., 60.));
        assert!(!watched_enough(1., 0.5) && watched_enough(1., 1.));
    }

    #[test]
    fn a_shot_at_a_thing_is_clear_when_it_gets_to_its_box() {
        // A turret in its trigger: what stops the line stands in the box, short of its middle.
        let turret = (vec3(90., -20., -20.), vec3(130., 20., 20.));
        assert!(reaches_box(Vec3::ZERO, vec3(110., 0., 0.), 0.9, turret));
        assert!(!reaches_box(Vec3::ZERO, vec3(110., 0., 0.), 0.5, turret), "a wall between");
    }

    #[test]
    fn volley_arguments_are_four_switches_in_order() {
        let read = |a: &[&str]| VolleyArgs::read(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(read(&["0"]), VolleyArgs::default());
        assert_eq!(read(&["1"]), VolleyArgs { blind: true, ..VolleyArgs::default() });
        assert_eq!(read(&["0", "1"]), VolleyArgs { aim_only: true, ..VolleyArgs::default() });
        assert_eq!(read(&["0", "0", "1"]), VolleyArgs { repeat: true, ..VolleyArgs::default() });
        assert_eq!(read(&["0", "0", "0", "1"]), VolleyArgs { need_clear: true, ..VolleyArgs::default() });
    }

    #[test]
    fn pain_is_shown_by_chance_between_its_shortest_and_longest_times() {
        let g = crate::arena::gameplay::Gameplay::parse("OBJECT Guard Humanoids\n{\n OBJECT PainChance DamageType\n {\n float phaser 0.05\n }\n}\nOBJECT PainChance DamageType\n{\n float phaser 0.5\n float melee 1\n}\n");
        let mut p = Pain { chances: g.object("guard").and_then(|o| g.inner(o, "painchance")), ..Pain::default() };
        let mut hit = |means: &str, now: f32, roll: f32| {
            p.felt();
            p.take(5., means, now, (0.5, roll));
            assert!(p.small && !p.real, "5 of 20, and an even roll");
            p.shown
        };
        assert!(hit("phaser", 10., 0.9), "the first always shows");
        assert!(!hit("phaser", 10.5, 0.), "too soon");
        assert!(!hit("phaser", 11.5, 0.5), "unlucky");
        assert!(hit("phaser", 11.6, 0.01), "lucky");
        assert!(!hit("sniper", 13., 0.01), "no chance given for that");
        assert!(hit("sniper", 14.2, 0.9), "long enough without");
        assert!(hit("melee", 15.3, 0.9), "from the general set");
        p.felt();
        p.take(20., "sniper", 16., (0.99, 1.));
        assert!(p.real && !p.shown);
    }

    #[test]
    fn a_burst_of_harm_passes_the_threshold_and_a_slow_trickle_does_not() {
        let mut t = Threshold::new(20., 5.);
        for (harm, at) in [(15., 1.), (4., 5.), (15., 7.), (5., 8.)] {
            t.take(harm, at);
            assert!(!t.exceeded, "at {at}");
        }
        t.take(1., 9.);
        assert!(t.exceeded);
        let mut slow = Threshold::new(20., -1.);
        slow.take(15., 1.);
        slow.take(6., 90.);
        assert!(slow.exceeded, "no time limit");
        let mut none = Threshold::default();
        none.take(500., 1.);
        assert!(!none.exceeded);
    }

    #[test]
    fn pre_fire_comes_before_aiming_unless_only_aiming() {
        assert!(first_phase(true, false) == Phase::PreFire);
        assert!(first_phase(true, true) == Phase::Aim);
        assert!(first_phase(false, false) == Phase::Aim);
    }

    #[test]
    fn aiming_ends_only_with_a_clear_shot() {
        let plain = VolleyArgs::default();
        assert_eq!(aim_check(false, true, plain), Aimed::Still, "time not up");
        assert_eq!(aim_check(true, true, plain), Aimed::Done);
        assert_eq!(aim_check(true, false, plain), Aimed::Still, "hidden enemy: keeps aiming");
        let blind = VolleyArgs { blind: true, ..plain };
        assert_eq!(aim_check(true, false, blind), Aimed::Done, "argument 1 fires anyway");
        let strict = VolleyArgs { need_clear: true, ..plain };
        assert_eq!(aim_check(true, false, strict), Aimed::Failed, "argument 4 fails");
        assert_eq!(aim_check(false, false, strict), Aimed::Still, "but only once aiming is over");
    }

    #[test]
    fn hold_comes_from_the_weapons_archetype() {
        let g = crate::arena::gameplay::Gameplay::parse(
            "OBJECT HoldMercPistol Animations\n{\n    string Aim mercpistol_aim\n    float AimTimeMax 0.3\n    float AimTimeMin 0.25\n    string Fire mercpistol_fire\n    float FireTimeMax -1\n    float FireTimeMin -1\n    string PostFire mercpistol_postfire\n    float spreadx 100\n    float spready 100\n    float ShotCount 3\n    string Melee mercpistol_whip\n}\n",
        );
        let weapon = Weapon { name: "mercpistol".into(), archetype: "MercPistol".into(), ..default_weapon() };
        let hold = Hold::read(&g, &weapon);
        assert_eq!(hold.aim, "mercpistol_aim");
        assert_eq!(hold.melee, "mercpistol_whip");
        assert_eq!(hold.aim_time, (0.25, 0.3));
        assert_eq!(hold.fire_time, (-1., -1.));
        assert_eq!(hold.postfire, "mercpistol_postfire");
        assert_eq!(hold.prefire, "");
        assert_eq!(hold.shots, 3);
        assert_eq!(hold.spread, vec2(100., 100.));
        assert_eq!(hold.walk_clip(0.), "", "it names none");
        let walks = Hold { combat_walks: ["ahead", "left", "right", "back"].map(String::from), ..Hold::default() };
        assert_eq!([0., -20., 90., -90., 170., -170., 350., 270.].map(|off| walks.walk_clip(off)), ["ahead", "ahead", "left", "right", "back", "back", "ahead", "right"]);
        // A weapon with no hold fires its own clip once.
        let plain = Hold::read(&g, &Weapon { name: "x".into(), ..default_weapon() });
        assert_eq!((plain.fire.as_str(), plain.shots), ("x_fire", 0));
    }
}
