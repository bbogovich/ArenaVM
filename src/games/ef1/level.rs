//! A level as its scripts work it: what starts them, what each command does to the level, and what
//! the map's `target_*` things do when set off. Whatever goes off in a level of this game comes
//! here first (`World::stage`), and only movers go on to the shared code.
//!
//! The meaning of the entities' keys was read from the game's program without running it, and from
//! its maps; what that left open is marked assumed.
use super::characters::{self, undone};
use super::sounds::{Playing, Sets};
use super::usable::Uses;
use super::whereabouts;
use super::ibi::{self, path_of, Op, Script};
use super::icarus::{full_name, Act, Host, Machine, There, Value};
use super::fighting;
use crate::arena::script::fighters::Told;
use crate::arena::script::fixtures::Version;
use crate::arena::script::stage::FACES;
use crate::arena::script::world::Event;
use crate::arena::script::world::{sound_length, sound_path, World};
use crate::assets::Assets;
use crate::games::LevelScripts;
use macroquad::prelude::{vec3, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
mod bringing;
mod camera;
mod devices;
mod ending;
#[cfg(test)]
mod films;
pub(super) mod fixits;
pub(super) mod fliers;
mod flight;
mod frames;
mod going;
mod jumping;
pub(super) mod greeting;
mod mission;
#[cfg(test)]
mod skipping;
mod touching;
mod ways;
mod widening;
use ways::{awaits, door_targets};
use camera::{Camera, Glide};

pub static SCRIPTS: LevelScripts = LevelScripts { movers: super::doors::setup, start, tick, save, restore, check, hurries_scenes: true, answers: touching::answers };

fn check(assets: &mut Assets) -> anyhow::Result<()> {
    let people = format!("{}; {}", super::skill::census(assets)?, super::people::census(assets)?);
    // Last, where the checks look for it.
    println!("{}; {people}", ibi::census(assets)?);
    Ok(())
}

/// The class a trigger worked with the use key is given: in the maps that is only a flag.
pub const USED_TRIGGER: &str = "trigger_button";
/// Where a trigger's own flags are kept: the shared code reads others into `spawnflags`.
const FLAGS: &str = "$flags";
/// On a hurt trigger that is off.
const OFF: &str = "$off";
/// A place in the map is this far above the player's feet.
pub const ORIGIN_ABOVE_FEET: f32 = 24.;
/// Things set off in one tick, in case they set each other off for ever.
const MOST_FIRED: usize = 512;

/// What a saved game keeps.
#[derive(Default, Serialize, Deserialize)]
struct Kept {
    machine: Machine,
    /// The player's start has gone off.
    begun: bool,
    later: Vec<(f32, Later)>,
    /// When something set off again and again next answers.
    ready: BTreeMap<usize, f32>,
    /// Characters who have come.
    spawned: BTreeSet<usize>,
    /// Those on their way somewhere.
    #[serde(default)]
    walking: BTreeSet<usize>,
    /// Those waiting for a place to be free, to be there at once.
    #[serde(default)]
    jumping: BTreeMap<usize, Vec3>,
    /// Those waiting for room to be so wide.
    #[serde(default)]
    widening: BTreeMap<usize, f32>,
    /// Things whose frames scripts name.
    #[serde(default)]
    frames: frames::All,
    #[serde(default)]
    devices: devices::All,
    camera: Camera,
    /// Things a recorded flight is played on.
    #[serde(default)]
    flights: Vec<(usize, flight::Flight)>,
    locked: bool,
    #[serde(default)]
    mission: mission::Mission,
    #[serde(default)]
    playing: Playing,
    #[serde(default)]
    uses: Uses,
    /// What the level set off and harmed after the scripts last looked: only in a saved game.
    #[serde(default)]
    fired: Vec<usize>,
    #[serde(default)]
    harmed: Vec<(usize, bool)>,
    #[serde(default)]
    doors: Vec<(usize, u8)>,
    /// Triggers with a `target2` that have gone off, and when each is next to fire it.
    #[serde(default)]
    awaiting: BTreeMap<usize, f32>,
    #[serde(default)]
    told: Vec<(usize, Told)>,
    /// How often each weapon has hit those who adapt to it.
    #[serde(default)]
    adapted: BTreeMap<String, u32>,
    /// Whom scripts mean by each name, in the order they count: only in a saved game, and in none from
    /// before they were kept.
    #[serde(default)]
    names: BTreeMap<String, Vec<usize>>,
    /// What goes by itself; none in a save from before any did.
    #[serde(default)]
    going: Option<going::All>,
    /// The animations scripts wait for.
    #[serde(default)]
    poses: super::posing::Poses,
    /// Until when each is speaking, and until when one the player has just spoken to minds no other press.
    #[serde(default)]
    voices: BTreeMap<usize, f32>,
    #[serde(default)]
    hailed: BTreeMap<usize, f32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Later {
    /// Its targets go off.
    Targets(usize),
    /// A script starts on an entity.
    Script(usize, String),
    /// A moving brush with a sound set has got there.
    Halt(usize),
    /// A character comes.
    Character(usize),
    /// One that waits to be unseen looks again.
    Unseen(usize),
    /// One the player spoke to answers.
    Answer(usize),
    /// One that has left in a beam is no more.
    Gone(usize),
}

#[derive(Default)]
struct Level {
    kept: Kept,
    /// The scripts read so far, nothing for one that isn't there.
    scripts: BTreeMap<String, Option<Rc<Script>>>,
    /// The recorded flights, likewise.
    recordings: BTreeMap<String, Option<Rc<flight::Recording>>>,
    /// Entities by the names scripts call them.
    names: BTreeMap<String, Vec<usize>>,
    said: BTreeSet<String>,
    told: mission::Told,
    /// The sound sets, once they have been read.
    sets: Option<Rc<Sets>>,
    cast: super::people::Cast,
    /// What the command just run began, for the machine to ask after.
    begun: Option<u32>,
    /// The places that have just brought someone, and whom.
    brought: Vec<(usize, usize)>,
}

/// The level the machine runs in.
struct Scene<'a> {
    world: &'a mut World,
    assets: &'a mut Assets,
    solid: Option<&'a crate::collision::World>,
    level: &'a mut Level,
    trace: bool,
}

fn number(world: &World, id: usize, key: &str) -> Option<f32> {
    world.ents[id].key(key).and_then(|v| v.trim().parse().ok()).filter(|n: &f32| n.is_finite())
}
fn flags(world: &World, id: usize) -> u32 {
    number(world, id, FLAGS).or_else(|| number(world, id, "spawnflags")).unwrap_or(0.) as u32
}
/// A key naming something, unless it names nothing.
fn named(world: &World, id: usize, key: &str) -> Option<String> {
    world.ents[id].key(key).map(str::trim).filter(|v| !v.is_empty() && !v.eq_ignore_ascii_case("null")).map(str::to_owned)
}
/// Which way a tag or a start faces, as pitch, yaw and roll.
fn facing(world: &World, id: usize) -> Vec3 {
    world.ents[id].key("angles").and_then(crate::bsp::vector).unwrap_or_else(|| vec3(0., number(world, id, "angle").unwrap_or(0.), 0.))
}

/// A tag with a target faces it, whatever its own angles say.
fn aim_tags(world: &mut World) {
    for id in 0..world.ents.len() {
        if !world.ents[id].class.eq_ignore_ascii_case("ref_tag") {
            continue;
        }
        let Some(target) = named(world, id, "target") else { continue };
        let at = world.ents.iter().find(|e| e.key("targetname").is_some_and(|n| n.trim().eq_ignore_ascii_case(&target))).map(|e| e.origin);
        if let Some(way) = at.map(|at| at - world.ents[id].origin) {
            let (pitch, yaw) = (-way.z.atan2(way.truncate().length()).to_degrees(), way.y.atan2(way.x).to_degrees());
            world.ents[id].put_key("angles", &format!("{pitch} {yaw} 0"));
        }
    }
}

fn names(world: &World) -> BTreeMap<String, Vec<usize>> {
    let mut names = BTreeMap::<String, Vec<usize>>::new();
    // One the map gives for scripts counts before one its triggers use.
    for key in ["script_targetname", "npc_targetname", "targetname"] {
        for id in 0..world.ents.len() {
            // A trigger names whom it is for, not itself.
            let whose = key == "npc_targetname" && world.ents[id].class.to_ascii_lowercase().starts_with("trigger_");
            if let Some(name) = named(world, id, key).filter(|_| !whose) {
                names.entry(name.to_ascii_lowercase()).or_default().push(id);
            }
        }
    }
    names
}

/// Who has come is meant by a name before a place that is still to bring someone of that name.
fn come_first(names: &mut BTreeMap<String, Vec<usize>>, spawned: &BTreeSet<usize>) {
    for called in names.values_mut() {
        called.sort_by_key(|id| !spawned.contains(id));
    }
}

fn start(world: &mut World, assets: &mut Assets) {
    let mut level = Level { names: names(world), ..Level::default() };
    let mut teams = BTreeSet::new();
    aim_tags(world);
    for id in 0..world.ents.len() {
        // Left out on this skill.
        if world.ents[id].removed {
            continue;
        }
        let class = world.ents[id].class.to_ascii_lowercase();
        let flags = flags(world, id);
        let has = |flag: u32| flags & flag != 0;
        let wait = number(world, id, "wait");
        let way = way_of(world, id);
        let waits = awaits(world, id);
        let e = &mut world.ents[id];
        match class.as_str() {
            "trigger_hurt" => {
                e.put_key(FLAGS, &flags.to_string());
                // Its flags are its own: the shared code would read 8 and 4 as whom it answers.
                e.put_key("spawnflags", "0");
                let amount = e.key("dmg").and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(5.);
                e.put_key("damage", &amount.to_string());
                // Every frame of the game's, or each second, or by its own `wait`.
                e.repeats_every(if has(16) { 1. } else { wait.filter(|w| *w > 0.).unwrap_or(0.1) });
                if has(1) {
                    e.put_key(OFF, "1");
                }
            }
            "trigger_once" | "trigger_multiple" => {
                if let Some(way) = way.filter(|_| has(2)) {
                    e.put_key(FACES, &format!("{} {} {}", way.x, way.y, way.z));
                }
                e.put_key(FLAGS, &flags.to_string());
                // The shared code takes flag 1 for a trigger that nothing touches.
                e.put_key("spawnflags", "0");
                // Off until something turns it on (assumed).
                e.triggerable &= !has(128);
                if has(4) {
                    e.class = USED_TRIGGER.into();
                }
                // One with a `target2` takes no notice of `wait`.
                if wait.is_some_and(|w| w < 0.) && !waits {
                    e.only_once();
                }
            }
            "func_door" => door_targets(e, &mut teams),
            "target_scriptrunner" | "trigger_teleport" => e.triggerable &= !has(128),
            "target_speaker" if has(1) => loop_sound(world, id, true),
            _ => {}
        }
        if characters::is(world, id) {
            bringing::first(world, assets, &mut level, id);
        } else if let Some(script) = named(world, id, "spawnscript") {
            level.kept.later.push((0., Later::Script(id, script)));
        }
    }
    come_first(&mut level.names, &level.kept.spawned);
    level.kept.mission = mission::start(world);
    super::usable::prepare(world);
    level.kept.going = Some(going::setup(world));
    level.kept.devices = devices::setup(world);
    frames::prepare(world);
    fighting::enlist(world);
    super::by_skill::arm_turrets(world);
    // The map's own ambience, until a trigger says another.
    if let Some(set) = world.ents.iter().find(|e| e.class == "worldspawn").and_then(|e| e.key("soundset")).map(str::to_owned) {
        level.kept.playing.enter(world, &set);
    }
    world.stage.state = Some(Box::new(level));
}

/// The way a trigger wants to be faced, from its `angle` or `angles`; all none says none.
fn way_of(world: &World, id: usize) -> Option<Vec3> {
    let angles = facing(world, id);
    if angles == Vec3::ZERO {
        return None;
    }
    Some(match angles.y {
        yaw if yaw == -1. => Vec3::Z,
        yaw if yaw == -2. => -Vec3::Z,
        yaw => {
            let (pitch, yaw) = (angles.x.to_radians(), yaw.to_radians());
            vec3(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), -pitch.sin())
        }
    })
}

fn save(world: &World) -> Option<serde_json::Value> {
    let level = world.stage.state.as_ref()?.downcast_ref::<Level>()?;
    let mut kept = serde_json::to_value(&level.kept).ok()?;
    kept["fired"] = serde_json::to_value(&world.stage.fired).ok()?;
    kept["harmed"] = serde_json::to_value(&world.stage.harmed).ok()?;
    kept["doors"] = serde_json::to_value(&world.stage.doors).ok()?;
    kept["told"] = serde_json::to_value(&world.stage.told).ok()?;
    kept["adapted"] = serde_json::to_value(&world.stage.adapted).ok()?;
    kept["names"] = serde_json::to_value(&level.names).ok()?;
    Some(kept)
}

fn restore(world: &mut World, state: &serde_json::Value) {
    match serde_json::from_value::<Kept>(state.clone()) {
        Ok(mut kept) => {
            (world.stage.fired, world.stage.harmed) = (std::mem::take(&mut kept.fired), std::mem::take(&mut kept.harmed));
            world.stage.doors = std::mem::take(&mut kept.doors);
            (world.stage.told, world.stage.adapted) = (std::mem::take(&mut kept.told), std::mem::take(&mut kept.adapted));
            if kept.going.is_none() {
                // It starts as in a level just begun.
                kept.going = world.stage.state.as_mut().and_then(|s| s.downcast_mut::<Level>()).and_then(|l| l.kept.going.take());
            }
            fighting::enlist(world);
            super::by_skill::arm_turrets(world);
            world.frozen |= kept.locked;
            kept.uses.restore(world);
            let mut names = std::mem::take(&mut kept.names);
            if names.is_empty() {
                names = self::names(world);
                come_first(&mut names, &kept.spawned);
            }
            // Those who wait to be unseen, and not those who did as the level began.
            world.watched = kept.later.iter().filter_map(|(_, what)| if let Later::Unseen(id) = what { Some((*id, true)) } else { None }).collect();
            let level = Level { kept, names, ..Level::default() };
            world.stage.state = Some(Box::new(level));
        }
        Err(error) => eprintln!("the save's level scripts can't be read: {error}"),
    }
}

fn tick(world: &mut World, assets: &mut Assets, solid: Option<&crate::collision::World>, dt: f32) {
    let Some(mut state) = world.stage.state.take() else { return };
    if let Some(level) = state.downcast_mut::<Level>() {
        let trace = std::env::var_os("ARENAVM_TRACE_SCRIPTS").is_some();
        let mut machine = std::mem::take(&mut level.kept.machine);
        level.kept.uses.tick(world);
        let sets = level.sets.get_or_insert_with(|| Rc::new(Sets::load(assets))).clone();
        level.kept.playing.tick(world, &sets);
        let mut scene = Scene { world, assets, solid, level, trace };
        scene.recall();
        scene.run(&mut machine, dt);
        scene.tell(&mut machine);
        scene.fly();
        scene.show();
        level.kept.machine = machine;
    }
    world.stage.state = Some(state);
}

/// Turn the sound something plays round and round on or off.
fn loop_sound(world: &mut World, id: usize, on: bool) {
    match named(world, id, "noise").filter(|_| on) {
        Some(noise) => {
            world.loops.insert(id, sound_path(&noise));
        }
        None => {
            world.loops.remove(&id);
        }
    }
}

impl Scene<'_> {
    fn run(&mut self, machine: &mut Machine, dt: f32) {
        // The first tick puts the player where he is.
        if !self.level.kept.begun && self.world.time > 0. {
            self.level.kept.begun = true;
            self.begin(machine);
        }
        let now = self.world.time;
        let (due, later) = std::mem::take(&mut self.level.kept.later).into_iter().partition(|(time, _)| *time <= now);
        self.level.kept.later = later;
        for (_, what) in due {
            match what {
                Later::Targets(id) => self.world.fire_plainly(id),
                Later::Script(id, name) => self.start(machine, id, &name),
                Later::Halt(id) => self.halt(id),
                Later::Character(id) => self.bring(machine, id),
                Later::Unseen(id) => self.look_again(machine, id),
                Later::Answer(id) => self.answer(id),
                Later::Gone(id) => self.be_gone(id),
            }
        }
        for id in std::mem::take(&mut self.level.kept.uses.hailed) {
            self.hail(id);
        }
        self.look_after(machine);
        self.jump_waiting(machine);
        self.widen_waiting(machine);
        self.step_frames(machine);
        self.work_devices();
        self.go_on(dt);
        for (id, broke) in std::mem::take(&mut self.world.stage.harmed) {
            self.harmed(machine, id, broke);
        }
        ways::doors(self.world);
        ways::second_targets(self.world, &mut self.level.kept.awaiting);
        for (id, what) in std::mem::take(&mut self.world.stage.told) {
            self.told(machine, id, what);
        }
        self.bury(machine);
        let mut left = MOST_FIRED;
        self.set_off_all(machine, &mut left);
        machine.step(self);
        // What the scripts set off goes off in the same tick, and what that starts begins in it.
        if !self.world.stage.fired.is_empty() {
            self.set_off_all(machine, &mut left);
            machine.step(self);
        }
        if self.hand_over(machine) {
            machine.step(self);
        }
        // One called only now comes in the next tick.
        if self.world.stage.fired.is_empty() {
            machine.nobody_came();
        }
    }

    fn set_off_all(&mut self, machine: &mut Machine, left: &mut usize) {
        while !self.world.stage.fired.is_empty() {
            for id in std::mem::take(&mut self.world.stage.fired) {
                if *left == 0 {
                    self.say("something in the map sets itself off for ever".into());
                    self.world.stage.fired.clear();
                    return;
                }
                *left -= 1;
                self.set_off(machine, id);
            }
        }
    }

    /// The start the player came in at does what it says: the one he stands at, or else, as he may
    /// have been put elsewhere, the map's own.
    fn begin(&mut self, machine: &mut Machine) {
        let feet = self.world.ents[self.world.player].origin;
        let starts = self.world.ents.iter().enumerate().filter(|(_, e)| e.class == "info_player_start" && !e.removed);
        let near = |e: &crate::arena::script::world::Ent| (e.origin - feet).length();
        let starts: Vec<(usize, f32, String)> = starts.map(|(id, e)| (id, near(e), e.name.clone())).collect();
        let at = starts.iter().filter(|s| s.1 < 64.).min_by(|a, b| a.1.total_cmp(&b.1)).or_else(|| starts.iter().min_by(|a, b| a.2.cmp(&b.2)));
        let Some(&(id, ..)) = at else { return };
        let player = self.world.player;
        if let Some(script) = named(self.world, id, "usescript") {
            self.start(machine, player, &script);
        }
        let target = self.world.ents[id].target().to_owned();
        self.world.fire_named(&target, Some(player));
    }

    fn start(&mut self, machine: &mut Machine, id: usize, name: &str) {
        if self.trace {
            println!("script {:8.2} {} starts {name}", self.world.time, self.called(id));
        }
        if !machine.start(self, id, name) {
            self.wrong(id, format!("there is no script {name}"));
        }
    }

    fn called(&self, id: usize) -> String {
        if id == self.world.player {
            return "player".into();
        }
        ["script_targetname", "npc_targetname", "targetname"].iter().find_map(|key| named(self.world, id, key)).unwrap_or_else(|| format!("{} #{id}", self.world.ents[id].class))
    }

    fn say(&mut self, what: String) {
        if self.level.said.insert(what.clone()) {
            println!("level script: {what}");
        }
    }

    /// A placed model or a character was hurt, or its end came: what it targets for that goes off,
    /// and its script starts. What a model breaking sets off besides has gone off already.
    fn harmed(&mut self, machine: &mut Machine, id: usize, broke: bool) {
        if !broke {
            let target = named(self.world, id, "paintarget").unwrap_or_default();
            let by = self.world.ents[id].activator();
            self.world.fire_named(&target, by);
        } else if characters::is(self.world, id) {
            // Whoever the map placed names it as those who are brought do (assumed).
            let target = named(self.world, id, "npc_target").or_else(|| named(self.world, id, "target")).unwrap_or_default();
            let by = self.world.ents[id].activator().unwrap_or(self.world.player);
            self.world.fire_named(&target, Some(by));
            self.died(machine, id);
        }
        if let Some(script) = named(self.world, id, if broke { "deathscript" } else { "painscript" }) {
            self.start(machine, id, &script);
        }
    }

    /// Something happened in a character's fight that a script may wait for.
    fn told(&mut self, machine: &mut Machine, id: usize, what: Told) {
        let script = match what {
            Told::Woken => "awakescript",
            Told::Angered => "angerscript",
            Told::Attacks => "attackscript",
            Told::HurtByOwn => "ffirescript",
            Told::KilledByOwn => "ffdeathscript",
            Told::Adapted => {
                let player = self.world.player;
                self.world.fire_named("adapted", Some(player));
                return;
            }
        };
        if let Some(script) = named(self.world, id, script) {
            self.start(machine, id, &script);
        }
    }

    /// Its targets, now or after a while.
    fn pass_on(&mut self, id: usize, delay: f32) {
        if delay > 0. {
            self.level.kept.later.push((self.world.time + delay, Later::Targets(id)));
        } else {
            self.world.fire_plainly(id);
        }
    }

    /// Whether it answers now, and if so when it next will.
    fn answers(&mut self, id: usize, wait: f32) -> bool {
        let now = self.world.time;
        let ready = self.level.kept.ready.entry(id).or_insert(0.);
        if now < *ready {
            return false;
        }
        *ready = now + wait.max(0.);
        true
    }

    fn set_off(&mut self, machine: &mut Machine, id: usize) {
        if self.world.ents[id].removed {
            return;
        }
        let class = self.world.ents[id].class.to_ascii_lowercase();
        let by = self.world.ents[id].activator().unwrap_or(self.world.player);
        let key = |world: &World, key| number(world, id, key);
        let (wait, delay) = (key(self.world, "wait"), key(self.world, "delay").unwrap_or(0.));
        let script = named(self.world, id, "usescript");
        let flags = flags(self.world, id);
        if self.trace {
            println!("script {:8.2} {} ({class}) goes off", self.world.time, self.called(id));
        }
        if class == "target_scriptrunner" {
            let count = key(self.world, "count").unwrap_or(1.);
            if count == 0. || !self.answers(id, wait.unwrap_or(0.)) {
                return;
            }
            if count > 0. {
                self.world.ents[id].put_key("count", &(count - 1.).to_string());
                // None left is another matter than none said.
            }
            if let Some(script) = script {
                let who = if flags & 1 != 0 { by } else { id };
                if delay > 0. {
                    self.level.kept.later.push((self.world.time + delay, Later::Script(who, script)));
                } else {
                    self.start(machine, who, &script);
                }
            }
            return;
        }
        if self.to_come(id) {
            if self.world.ents[id].name.is_empty() {
                return; // It comes by itself, and until then nobody has its name.
            }
            if delay > 0. {
                self.level.kept.later.push((self.world.time + delay, Later::Character(id)));
            } else {
                self.bring(machine, id);
            }
            return;
        }
        if self.world.ents[id].version == Version::Broken {
            return;
        }
        if class == "func_usable" {
            if let Some(fire) = self.level.kept.uses.use_one(self.world, id) {
                if let Some(script) = script {
                    self.start(machine, id, &script);
                }
                if fire {
                    let target = self.world.ents[id].target().to_owned();
                    self.world.fire_named(&target, Some(by));
                }
            }
            return;
        }
        if class == "func_breakable" {
            super::breakable::set_off(self.world, id, by);
            return;
        }
        // Gone off, a trigger with a `target2` does nothing more until that has been fired.
        if self.level.kept.awaiting.contains_key(&id) {
            return;
        }
        if let Some(script) = script.filter(|_| class != "target_counter") {
            self.start(machine, id, &script);
        }
        if let Some(set) = named(self.world, id, "soundset").filter(|_| class.starts_with("trigger_")) {
            self.level.kept.playing.enter(self.world, &set);
        }
        match class.as_str() {
            "trigger_once" | "trigger_multiple" | USED_TRIGGER => {
                if delay > 0. && self.world.ents[id].goes_once() {
                    // It answers nobody while its targets wait.
                    self.world.ents[id].triggerable = false;
                }
                mission::message(self.world, id);
                self.pass_on(id, delay);
                if ways::awaits(self.world, id) {
                    let due = self.world.time + delay + ways::quiet(self.world, id);
                    self.level.kept.awaiting.insert(id, due);
                }
            }
            class if devices::CLASSES.contains(&class) => self.use_device(id),
            class if going::CLASSES.contains(&class) => self.use_going(id),
            // A train passing one sets off the next, which only says where it goes.
            "path_corner" => {}
            "target_print" => mission::message(self.world, id),
            "target_play_music" => self.play_music(id),
            "target_relay" => {
                if wait.is_some_and(|w| w < 0.) {
                    // Once only.
                    if self.answers(id, f32::MAX) {
                        self.pass_on(id, delay);
                    }
                } else if self.answers(id, wait.unwrap_or(0.)) {
                    self.pass_on(id, delay);
                }
            }
            "target_delay" => {
                let some = key(self.world, "random").unwrap_or(0.) * (self.random() * 2. - 1.);
                let time = wait.or(key(self.world, "delay")).unwrap_or(1.) + some;
                self.pass_on(id, time.max(0.001));
            }
            "target_counter" => {
                let count = key(self.world, "count").unwrap_or(2.);
                if count == 0. {
                    return;
                }
                let count = count - 1.;
                self.world.ents[id].put_key("count", &count.to_string());
                if count != 0. {
                    if let Some(other) = named(self.world, id, "target2") {
                        self.world.fire_named(&other, Some(by));
                    }
                    return;
                }
                if let Some(script) = named(self.world, id, "usescript") {
                    self.start(machine, id, &script);
                }
                self.pass_on(id, delay);
            }
            whereabouts::RANDOM => {
                let thrown = self.random();
                if let Some(other) = whereabouts::chosen(self.world, id, thrown) {
                    self.world.ents[id].triggerable = flags & 1 == 0;
                    self.world.set_off_by(other, by);
                }
            }
            "trigger_hurt" => {
                if flags & 2 != 0 {
                    let e = &mut self.world.ents[id];
                    if e.key(OFF).is_some() {
                        e.drop_key(OFF);
                    } else {
                        e.put_key(OFF, "1");
                    }
                }
            }
            "target_activate" | "target_deactivate" => {
                for other in self.world.named(&self.world.ents[id].target().to_owned()) {
                    let e = &mut self.world.ents[other];
                    e.triggerable = class == "target_activate";
                    // One that starts off is switched on the same way.
                    if e.class.eq_ignore_ascii_case("trigger_hurt") {
                        if e.triggerable {
                            e.drop_key(OFF);
                        } else {
                            e.put_key(OFF, "1");
                        }
                    }
                }
            }
            "target_level_change" => {
                if let Some(map) = named(self.world, id, "mapname") {
                    let spot = self.world.ents[id].target().to_owned();
                    self.world.next_level = Some(if spot.is_empty() { map } else { format!("{map}${spot}") });
                }
            }
            "target_speaker" => {
                let group = named(self.world, id, "soundgroup");
                if named(self.world, id, "soundset").is_some() {
                    // It plays by its set wherever it is heard, and using it does nothing.
                } else if let Some(group) = group {
                    let count = key(self.world, "sounds").unwrap_or(1.).max(1.) as usize;
                    if self.answers(id, wait.unwrap_or(0.)) {
                        let n = 1 + ((self.random() * count as f32) as usize).min(count - 1);
                        let origin = self.world.ents[id].origin;
                        self.world.say_sound(sound_path(&group.replace("%d", &n.to_string())), origin, false);
                    }
                } else if flags & 3 != 0 {
                    let on = self.world.loops.contains_key(&id);
                    loop_sound(self.world, id, !on);
                } else if let Some(noise) = named(self.world, id, "noise") {
                    // Heard everywhere, or where whoever set it off is.
                    let from = if flags & 4 != 0 { self.world.player } else if flags & 8 != 0 { by } else { id };
                    let origin = self.world.ents[from].origin;
                    self.world.say_sound(sound_path(&noise), origin, false);
                }
            }
            "target_change_parm" => {
                // They are given to whoever set it off (assumed).
                for n in 1..=16 {
                    let parm = format!("parm{n}");
                    if let Some(value) = named(self.world, id, &parm) {
                        self.world.ents[by].put_key(&parm, &value);
                    }
                }
                self.pass_on(id, 0.);
            }
            "target_teleporter" => {
                let to = self.world.named(&self.world.ents[id].target().to_owned()).first().copied();
                if let Some(to) = to.filter(|_| by == self.world.player) {
                    let turned = facing(self.world, to);
                    self.put(by, Some(self.world.ents[to].origin), Some(turned), 0.);
                }
            }
            // What a character targets goes off when it dies, not when it is used (assumed).
            _ if characters::is(self.world, id) => {}
            other => {
                if other.starts_with("target_") && other != "target_give" {
                    undone(self.world, other.to_owned());
                }
                self.world.fire_plainly(id);
            }
        }
    }

    /// Put an entity somewhere, or take it there in some seconds. Says when it is there.
    fn put(&mut self, id: usize, to: Option<Vec3>, angles: Option<Vec3>, seconds: f32) -> f32 {
        if id == self.world.player {
            if let Some(to) = to {
                self.world.player_warp = Some(to - Vec3::Z * ORIGIN_ABOVE_FEET);
            }
            if let Some(angles) = angles {
                self.world.player_turn = Some((angles.x, angles.y));
            }
            return 0.;
        }
        if self.world.ents[id].class == "func_door" {
            // The shared doors keep their own place.
            let e = &self.world.ents[id];
            if let (Some(model), Some(to)) = (e.model, to) {
                self.world.events.push(Event::MoveDoor(model, to - e.origin, seconds));
            }
            // A move often carries the angles the door already has, all nought for a brush.
            let turned = self.world.ents[id].rotation != Quat::IDENTITY;
            if let Some(angles) = angles.filter(|&angles| turned || angles != Vec3::ZERO) {
                self.world.send(id, None, Some(angles), seconds);
            }
        } else {
            if let (Some(to), true) = (to, seconds > 0.) {
                self.sound_on_the_way(id, to, seconds);
            }
            if let Some(figure) = &mut self.world.ents[id].figure {
                figure.state.turning = None;
                if to.is_some() {
                    figure.state.walk = None;
                }
            }
            self.taken_over(id);
            self.world.send(id, to, angles, seconds);
        }
        self.world.time + seconds.max(0.)
    }

    /// What a brush's sound set has for starting, going and stopping.
    fn mover_waves(&mut self, id: usize) -> Option<Vec<String>> {
        let name = named(self.world, id, "soundset")?;
        let sets = self.level.sets.get_or_insert_with(|| Rc::new(Sets::load(self.assets)));
        sets.movers.get(&name.to_ascii_lowercase()).map(|s| s.waves.clone())
    }

    /// A moving brush with a sound set starts, goes round while it moves and stops by it.
    fn sound_on_the_way(&mut self, id: usize, to: Vec3, seconds: f32) {
        let Some(waves) = self.mover_waves(id) else { return };
        let [start, moving, _] = waves.as_slice() else { return };
        let e = &self.world.ents[id];
        if e.origin.distance_squared(to) < 1. {
            return;
        }
        let at = self.world.sounds_from(id);
        self.world.say_sound(start.clone(), at, false);
        self.world.loops.insert(id, moving.clone());
        self.level.kept.later.push((self.world.time + seconds, Later::Halt(id)));
    }

    fn halt(&mut self, id: usize) {
        self.world.loops.remove(&id);
        if let Some(stop) = self.mover_waves(id).and_then(|waves| waves.get(2).cloned()) {
            let at = self.world.sounds_from(id);
            self.world.say_sound(stop, at, false);
        }
    }

    fn set(&mut self, me: usize, key: &str, value: Value) -> f32 {
        let now = self.world.time;
        let text = value.text();
        let yes = matches!(text.to_ascii_lowercase().as_str(), "true" | "1");
        let player = me == self.world.player;
        match key {
            _ if player && fighting::set_player(self.world, key, &text) => {}
            // The film ends any skipping of the scene it is in, as the original's does.
            "SET_VIDEO_PLAY" => {
                self.world.stage.film = Some(format!("video/{text}.bik"));
                self.world.hurrying = false;
            }
            "SET_VIDEO_FADE_IN" => self.world.stage.film_fades[0] = yes,
            "SET_VIDEO_FADE_OUT" => self.world.stage.film_fades[1] = yes,
            "SET_CLEAR_BORG_ADAPT" => self.world.stage.adapted.clear(),
            "SET_ORIGIN" | "SET_ANGLES" => match value.vector() {
                Some(v) if key == "SET_ORIGIN" => return self.put(me, Some(v), None, 0.),
                Some(v) => return self.put(me, None, Some(v), 0.),
                None => self.wrong(me, format!("{key} is given {text}")),
            },
            "SET_TELEPORT_DEST" => match value.vector() {
                Some(to) => return self.jump(me, to),
                None => self.wrong(me, format!("{key} is given {text}")),
            },
            "SET_COPY_ORIGIN" => match self.find(&text, me) {
                Some(other) => {
                    let (at, turned) = (self.place(other), facing(self.world, other));
                    self.put(me, Some(at), Some(turned), 0.);
                }
                None => self.wrong(me, format!("no {text} to stand where it does")),
            },
            "SET_SOLID" if !player && !characters::is(self.world, me) => {
                self.world.ents[me].solid = yes;
                self.world.collision_dirty = true;
            }
            "SET_INVISIBLE" if !player && !characters::is(self.world, me) => self.world.ents[me].hidden = yes,
            "SET_PLAYER_LOCKED" => {
                self.level.kept.locked = yes;
                self.hold();
            }
            "SET_HEALTH" if player => self.world.player_health = value.number(),
            "SET_ARMOR" | "SET_WEAPON" if player => {
                if !super::script_arms::set(self.world, key, &value) {
                    undone(self.world, format!("set {key} {text}"));
                }
            }
            "SET_HEALTH" if self.world.ents[me].class.eq_ignore_ascii_case("func_usable") => self.level.kept.uses.set_health(self.world, me, value.number()),
            "SET_COUNT" | "SET_PARM1" | "SET_PARM2" | "SET_PARM3" | "SET_PARM4" | "SET_PARM5" | "SET_PARM6" | "SET_PARM7" | "SET_PARM8" | "SET_WAIT" | "SET_TARGET" | "SET_TARGET2" | "SET_CAMERA_GROUP" => {
                let name = key["SET_".len()..].to_ascii_lowercase().replace('_', "");
                let more = text.strip_prefix('+').and_then(|n| n.trim().parse::<f32>().ok());
                let text = match more {
                    Some(more) => (number(self.world, me, &name).unwrap_or(0.) + more).to_string(),
                    None if text.eq_ignore_ascii_case("null") => String::new(),
                    None => text,
                };
                self.world.ents[me].put_key(&name, &text);
            }
            // One yet to come has nothing to show.
            "SET_EVENT" if self.to_come(me) => {}
            "SET_EVENT" => match super::arriving::event(self.world, me, &text) {
                Some(Some(after)) => self.level.kept.later.push((now + after, Later::Gone(me))),
                Some(None) => {}
                None => self.wrong(me, format!("no event {text}")),
            },
            // The squad's members follow as soon as they join it.
            "SET_CREATEFORMATION" => {}
            "SET_WIDTH" | "SET_PLAYER_WIDTH" => return self.widen(me, value.number()),
            _ if frames::takes(key) => return self.set_frames(me, key, value.number(), yes),
            _ if mission::takes(key) => self.mission(me, key, &text),
            // The scripts it runs when used, hurt, killed...
            _ if key.starts_with("SET_") && key.ends_with("SCRIPT") && key != "SET_DELAYEDSCRIPT" => {
                self.world.ents[me].put_key(&key["SET_".len()..].to_ascii_lowercase(), &text);
                fighting::waits(self.world, me, key);
            }
            _ if characters::is(self.world, me) => {
                let seconds = characters::act(self.world, me, key, &value);
                if seconds >= characters::UNTIL_THERE {
                    self.level.kept.walking.insert(me);
                }
                self.level.begun = self.level.kept.poses.asked(self.world, me, key, value.number());
                return now + seconds;
            }
            // Nobody else takes notice of what is for characters.
            _ if characters::for_them_only(key) => {}
            _ => undone(self.world, format!("set {key}")),
        }
        now
    }

    /// Where the scripts take something to be.
    fn place(&self, id: usize) -> Vec3 {
        let up = if id == self.world.player { ORIGIN_ABOVE_FEET } else { 0. };
        self.world.ents[id].origin + Vec3::Z * up
    }

    fn be_gone(&mut self, id: usize) {
        self.world.ents[id].removed = true;
        self.world.loops.remove(&id);
        self.world.collision_dirty = true;
    }

    /// Nobody plays while a scene does, or while held.
    fn hold(&mut self) {
        self.world.frozen = self.level.kept.locked || self.level.kept.camera.on;
    }

    fn sound(&mut self, me: usize, channel: &str, path: &str) -> f32 {
        let path = sound_path(path);
        let stem = path.rsplit_once('.').map_or(path.as_str(), |(stem, _)| stem).to_owned();
        let found = [path.clone(), format!("{stem}.mp3"), format!("{stem}.wav")].into_iter().find_map(|p| Some((self.assets.read(&p).ok()?, p)));
        let Some((bytes, path)) = found else {
            self.wrong(me, format!("there is no sound {path}"));
            return self.world.time;
        };
        let voice = channel.to_ascii_uppercase().starts_with("CHAN_VOICE");
        let origin = self.place(me);
        self.world.say_sound(path, origin, voice);
        // Only a voice is waited for: the rest is over as it begins.
        let over = self.world.time + if voice { sound_length(&bytes).unwrap_or(0.) } else { 0. };
        if voice {
            self.level.kept.voices.insert(me, over);
        }
        over
    }
}

impl Host for Scene<'_> {
    fn now(&self) -> f32 {
        self.world.time
    }
    fn script(&mut self, name: &str) -> Option<Rc<Script>> {
        let path = path_of(name);
        if let Some(script) = self.level.scripts.get(&path) {
            return script.clone();
        }
        let script = match self.assets.read(&path).ok().map(|bytes| Script::read(&bytes)) {
            Some(Ok(script)) => Some(Rc::new(script)),
            Some(Err(error)) => {
                self.say(format!("{path} can't be read: {error:#}"));
                None
            }
            None => None,
        };
        self.level.scripts.insert(path, script.clone());
        script
    }
    fn find(&mut self, name: &str, me: usize) -> Option<usize> {
        let name = name.trim().to_ascii_lowercase();
        match name.as_str() {
            "munro" | "player" => Some(self.world.player),
            "self" => Some(me),
            _ => self.level.names.get(&name)?.iter().copied().find(|&id| !self.world.ents[id].removed),
        }
    }
    fn there(&self, me: usize, name: &str) -> There {
        self.is_there(me, name)
    }
    fn tag(&mut self, name: &str, angles: bool) -> Option<Vec3> {
        let tag = self.world.ents.iter().position(|e| e.class == "ref_tag" && e.name.eq_ignore_ascii_case(name.trim()))?;
        Some(if angles { facing(self.world, tag) } else { self.world.ents[tag].origin })
    }
    fn get(&mut self, me: usize, name: &str) -> Option<Value> {
        let name = full_name(name);
        let player = me == self.world.player;
        match name.as_str() {
            "SET_HEALTH" if player => Some(Value::Number(self.world.player_health)),
            "SET_SKILL" => Some(Value::Number(super::skill::of(self.world) as f32)),
            "SET_ORIGIN" => Some(Value::Vector(self.place(me))),
            "SET_LOCATION" => Some(Value::Text(whereabouts::place(self.world, me, &super::PROFILE, ORIGIN_ABOVE_FEET))),
            "SET_ANGLES" if player => {
                let look = self.world.player_look;
                Some(Value::Vector(vec3(-look.z.atan2(look.truncate().length()).to_degrees(), look.y.atan2(look.x).to_degrees(), 0.)))
            }
            // What was never set is empty, as a string and as a number.
            _ => {
                let key = name.strip_prefix("SET_")?.to_ascii_lowercase().replace('_', "");
                let known = key.starts_with("parm") || matches!(key.as_str(), "count" | "health" | "wait" | "target" | "usescript");
                known.then(|| Value::Text(self.world.ents[me].key(&key).unwrap_or_default().to_owned()))
            }
        }
    }
    fn random(&mut self) -> f32 {
        macroquad::rand::gen_range(0., 1.)
    }
    fn act(&mut self, me: usize, act: Act) -> f32 {
        let now = self.world.time;
        match act {
            Act::Sound { channel, path } => return self.sound(me, &channel, &path),
            Act::Move { to, angles, time } => return self.put(me, Some(to), angles, time),
            Act::Rotate { angles, time } => return self.put(me, None, Some(angles), time),
            Act::Set { key, value } => return self.set(me, &key, value),
            Act::Print(text) => {
                if let Some(text) = self.worded(me, &text) {
                    self.world.centerprint = Some((text, now + 4.));
                }
            }
            Act::Use(name) => {
                let mut found = self.world.named(&name);
                if found.is_empty() {
                    found.extend(self.find(&name, me).filter(|&id| id != self.world.player));
                }
                if found.is_empty() {
                    self.wrong(me, format!("there is no {name} to use"));
                }
                for id in found {
                    self.world.set_off_by(id, me);
                }
            }
            Act::Kill(name) | Act::Remove(name) if self.find(&name, me).is_none() => self.wrong(me, format!("there is no {name} to be rid of")),
            Act::Kill(name) => {
                if let Some(id) = self.find(&name, me) {
                    characters::act(self.world, id, "kill", &Value::Number(0.));
                }
            }
            Act::Remove(name) => {
                if let Some(id) = self.find(&name, me).filter(|&id| id != self.world.player) {
                    self.be_gone(id);
                }
            }
            Act::Camera(shot, words) => return self.camera(me, shot, &words),
            Act::Play { kind, path } => return self.play(me, &kind, path),
        }
        now
    }
    fn begun(&mut self) -> Option<u32> {
        self.level.begun.take()
    }
    fn pending(&self, me: usize, begun: u32) -> bool {
        self.level.kept.poses.waits(self.world, me, begun)
    }
    fn wrong(&mut self, me: usize, what: String) {
        let who = self.called(me);
        self.say(format!("{who}: {what}"));
    }
    fn trace(&mut self, me: usize, op: &Op, on: bool) {
        #[cfg(test)]
        survey_tests::seen(op, self.world.time);
        if self.trace && !on {
            println!("script {:8.2} {} {} {op:?}", self.world.time, self.called(me), op.name());
        }
    }
}

#[cfg(test)]
#[path = "things_tests.rs"]
mod things;
#[cfg(test)]
#[path = "fights_tests.rs"]
mod fights;
#[cfg(test)]
#[path = "going_tests.rs"]
mod going_tests;

#[cfg(test)]
#[path = "asked_tests.rs"]
mod asked_tests;
#[cfg(test)]
#[path = "beams_tests.rs"]
mod beams_tests;
#[cfg(test)]
mod bearing_tests;
#[cfg(test)]
#[path = "posing_tests.rs"]
mod posing_tests;
#[cfg(test)]
#[path = "survey_tests.rs"]
mod survey_tests;
#[cfg(test)]
mod kept_tests;
#[cfg(test)]
mod tests {
    use super::super::ibi::made::{self, affect, bytes, end, number, say, text, wait, word};
    use super::*;
    use crate::arena::script::savestate;
    use crate::arena::script::world::Event;
    use crate::bsp::Bsp;

    /// A level of entities (each `key value` pairs) and scripts, with one 2-second line to say.
    pub(super) struct Play {
        pub world: World,
        pub assets: Assets,
        pub feet: Vec3,
    }
    fn folder(name: &str, scripts: &[(&str, Vec<made::Block>)], texts: &[(&str, &str)]) -> Assets {
        use std::io::Write;
        // Tests run side by side, and two may use the same name.
        static MADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let nth = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("arenavm-level-{name}-{}-{nth}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut pack = zip::ZipWriter::new(std::fs::File::create(dir.join("pak0.pk3")).unwrap());
        let mut line = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        line.extend([100u32, 100].iter().flat_map(|n| n.to_le_bytes()));
        line.extend(*b"\x01\0\x08\0data");
        line.extend(200u32.to_le_bytes());
        line.extend([128u8; 200]);
        let files = scripts.iter().map(|(name, blocks)| (path_of(name), bytes(blocks))).chain([("sound/voice/line.wav".to_owned(), line), ("real_scripts/made/fly.rof".to_owned(), flight::made())]);
        let files = files.chain(texts.iter().map(|(name, text)| (name.to_string(), text.as_bytes().to_vec())));
        for (path, data) in files {
            pack.start_file(path, zip::write::FileOptions::default()).unwrap();
            pack.write_all(&data).unwrap();
        }
        pack.finish().unwrap();
        let assets = Assets::open(&dir).unwrap();
        // The pack stays open, so its name may go.
        let _ = std::fs::remove_dir_all(&dir);
        assets
    }
    fn world(entities: &[&[(&str, &str)]]) -> World {
        let entities = entities.iter().map(|keys| keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()).collect();
        World::new_by(&Bsp { entities, ..Bsp::two_boxes() }, &super::super::RULES)
    }
    impl Play {
        pub fn new(name: &str, entities: &[&[(&str, &str)]], scripts: &[(&str, Vec<made::Block>)]) -> Self {
            Self::with(name, entities, scripts, &[])
        }
        pub fn with(name: &str, entities: &[&[(&str, &str)]], scripts: &[(&str, Vec<made::Block>)], texts: &[(&str, &str)]) -> Self {
            let mut play = Self { world: world(entities), assets: folder(name, scripts, texts), feet: vec3(1000., 0., 0.) };
            start(&mut play.world, &mut play.assets);
            play
        }
        pub fn go(&mut self, seconds: f32) {
            for _ in 0..(seconds * 20.).round() as usize {
                tick(&mut self.world, &mut self.assets, None, 0.05);
                self.world.tick(0.05, self.feet, false);
                crate::arena::script::figures::tick(&mut self.world, None, 0.05);
            }
        }
        pub fn find(&self, name: &str) -> usize {
            self.world.named(name)[0]
        }
    }
    pub(super) const START: &[(&str, &str)] = &[("classname", "info_player_start"), ("origin", "0 0 0"), ("target", "first")];
    pub(super) const RUNNER: &[(&str, &str)] = &[("classname", "target_scriptrunner"), ("targetname", "first"), ("usescript", "a")];

    /// TC-2 (R-EF-004.C2): the start's target runs a script, once, and one of the map's own comes first.
    #[test]
    fn a_level_begins_with_its_scripts() {
        let world = [&[("classname", "worldspawn"), ("spawnscript", "setup")][..], START, RUNNER, &[("classname", "func_static"), ("targetname", "plate"), ("origin", "0 0 9")], &[("classname", "ref_tag"), ("targetname", "low"), ("origin", "0 0 -50")]];
        let setup = vec![affect("plate", 56.), (21, vec![word(49), text("low"), number(54.), number(500.)]), end()];
        let mut play = Play::new("begins", &world, &[("setup", setup), ("a", vec![say(29, &["hello"])])]);
        play.go(0.3);
        assert_eq!(play.world.centerprint.as_ref().map(|p| p.0.as_str()), Some("hello"));
        let plate = play.find("plate");
        assert!((-49. ..9.).contains(&play.world.ents[plate].origin.z));
        play.world.centerprint = None;
        play.go(1.);
        assert_eq!(play.world.ents[plate].origin.z, -50.);
        play.world.fire_named("first", None);
        play.go(0.2);
        assert_eq!(play.world.centerprint, None, "a runner without a count runs once");
    }

    /// TC-2 (C2, C3): a script moves the player, fades the screen, opens a way and speaks; what
    /// waits for the line waits as long as it lasts.
    #[test]
    fn a_scene_does_what_its_script_says() {
        let world = [
            START,
            RUNNER,
            &[("classname", "NPC_Tuvok"), ("npc_targetname", "tuvok"), ("targetname", "later")][..],
            &[("classname", "ref_tag"), ("targetname", "here"), ("origin", "10 20 30"), ("angle", "90")],
            &[("classname", "func_usable"), ("targetname", "field")],
            &[("classname", "func_usable"), ("targetname", "bridge"), ("spawnflags", "1")],
        ];
        let script = vec![
            affect("munro", 56.),
            (26, vec![text("SET_ORIGIN"), word(49), text("here"), number(54.)]),
            (26, vec![text("SET_ANGLES"), word(49), text("here"), number(53.)]),
            end(),
            say(30, &["later"]),
            affect("tuvok", 56.),
            say(41, &["line"]),
            say(20, &["CHAN_VOICE", "sound/voice/line.wav"]),
            end(),
            say(42, &["line"]),
            say(23, &["line"]),
            say(26, &["SET_BEHAVIOR_STATE", "BS_WALK"]),
            say(30, &["field"]),
            say(30, &["bridge"]),
            end(),
        ];
        let mut play = Play::new("scene", &world, &[("a", script)]);
        let (field, bridge) = (play.find("field"), play.find("bridge"));
        assert!(!play.world.ents[field].hidden && play.world.ents[bridge].hidden);
        play.go(1.5);
        assert_eq!(play.world.player_warp, Some(vec3(10., 20., 6.)));
        assert_eq!(play.world.player_turn, Some((0., 90.)));
        assert!(play.world.events.iter().any(|e| matches!(e, Event::Dialog(path, _) if path == "sound/voice/line.wav")));
        assert!(!play.world.ents[field].hidden, "the line isn't over");
        play.go(1.);
        assert!(play.world.ents[field].hidden && !play.world.ents[bridge].hidden);
        assert_eq!(play.world.deferred.get("character SET_BEHAVIOR_STATE"), Some(&1));
    }

    /// TC-2 (C3): the camera shows a scene, goes where it is told, and gives the player back.
    #[test]
    fn a_camera_shows_a_scene_and_lets_go() {
        let camera = |id: f32, more: Vec<made::Member>| (35, [vec![number(id)], more].concat());
        let to = |x: f32| vec![word(14), number(x), number(0.), number(0.)];
        let script = vec![
            camera(62., vec![]),
            camera(59., [to(100.), vec![number(0.)]].concat()),
            camera(57., [vec![word(14), number(0.), number(350.), number(0.)], to(0.), vec![number(0.)]].concat()),
            camera(59., [to(200.), vec![number(1000.)]].concat()),
            camera(64., vec![number(2.), number(3000.)]),
            camera(60., [to(0.), vec![number(0.)], to(0.), vec![number(1.), number(1000.)]].concat()),
            wait(1500.),
            camera(63., vec![]),
        ];
        let mut play = Play::new("camera", &[START, RUNNER], &[("a", script)]);
        play.go(0.6);
        let view = play.world.view().unwrap();
        assert!((110. ..190.).contains(&view.position.x), "{:?}", view.position);
        assert!((view.yaw.to_degrees().rem_euclid(360.) - 350.).abs() < 0.1);
        assert!(play.world.camera_shakes && play.world.quakes.len() == 1);
        assert!(play.world.frozen && play.world.fade().is_some_and(|(dark, _)| (0.1..0.9).contains(&dark)));
        play.go(1.5);
        assert!(play.world.view().is_none() && !play.world.frozen);
    }

    /// TC-2 (C3): a tag with a target faces it, and one whose target the map lacks keeps its angle.
    #[test]
    fn a_tag_faces_its_target() {
        let world = [
            START,
            &[("classname", "ref_tag"), ("targetname", "close"), ("origin", "100 0 0"), ("angle", "10"), ("target", "mark")][..],
            &[("classname", "info_null"), ("targetname", "mark"), ("origin", "100 50 50")],
            &[("classname", "ref_tag"), ("targetname", "lone"), ("angle", "10"), ("target", "none")],
        ];
        let play = Play::new("tags", &world, &[]);
        let turned = facing(&play.world, play.find("close"));
        assert!((turned - vec3(-45., 90., 0.)).length() < 0.01, "{turned:?}");
        assert_eq!(facing(&play.world, play.find("lone")), vec3(0., 10., 0.));
    }

    /// TC-2 (C2): what triggers set off passes on through relays, counters and switches.
    #[test]
    fn what_goes_off_passes_it_on() {
        let world = [
            &[("classname", "target_relay"), ("targetname", "go"), ("target", "count")][..],
            &[("classname", "target_counter"), ("targetname", "count"), ("count", "2"), ("target", "wait")],
            &[("classname", "target_delay"), ("targetname", "wait"), ("wait", "0.5"), ("target", "end")],
            &[("classname", "target_activate"), ("targetname", "wait"), ("target", "off")],
            &[("classname", "trigger_multiple"), ("targetname", "off"), ("spawnflags", "129")],
            &[("classname", "target_level_change"), ("targetname", "end"), ("mapname", "borg1"), ("target", "lift")],
            &[("classname", "target_level_change"), ("targetname", "wait"), ("mapname", "hard"), ("spawnflags", "512")],
        ];
        let mut play = Play::new("passes", &world, &[]);
        let off = play.find("off");
        assert!(!play.world.ents[off].triggerable);
        for _ in 0..2 {
            assert!(!play.world.ents[off].triggerable && play.world.next_level.is_none());
            play.world.fire_named("go", None);
            play.go(0.1);
        }
        assert!(play.world.ents[off].triggerable && play.world.next_level.is_none());
        play.go(0.6);
        assert_eq!(play.world.next_level.as_deref(), Some("borg1$lift"));
    }

    /// TC-6, TC-7 (R-EF-003.C5, C6): harm to a placed model, its end and its use each start their
    /// script and set off what they name, once; saved before the scripts have looked, it still does.
    #[test]
    fn what_breaks_sets_off_its_targets_and_scripts() {
        let vase = [("classname", "misc_model_breakable"), ("targetname", "vase"), ("origin", "0 0 9"), ("spawnflags", "1"), ("health", "20"), ("target", "end"), ("paintarget", "ouch"), ("painscript", "pain"), ("deathscript", "death"), ("usescript", "use")];
        let entities = [&vase[..], &[("classname", "target_counter"), ("targetname", "ouch"), ("count", "9")], &[("classname", "target_counter"), ("targetname", "end"), ("count", "9")]];
        let hidden = |name| vec![say(29, &[name])];
        let scripts = || [("pain", hidden("hurt")), ("death", hidden("broken")), ("use", hidden("used"))];
        let said = |play: &mut Play| {
            play.go(0.1);
            play.world.centerprint.take().map(|p| p.0)
        };
        let left = |play: &Play, name| play.world.ents[play.find(name)].key("count").map(str::to_owned).unwrap();
        let mut play = Play::new("breaks", &entities, &scripts());
        let vase = play.find("vase");
        play.world.hurt_at(vase, 5., None, "bullet", None);
        assert_eq!((said(&mut play).as_deref(), left(&play, "ouch").as_str(), left(&play, "end").as_str()), (Some("hurt"), "8", "9"));
        play.world.hurt_at(vase, 50., None, "bullet", None);
        let kept = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
        let mut back = Play::new("breaks-back", &entities, &scripts());
        savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
        for play in [&mut play, &mut back] {
            assert_eq!((said(play).as_deref(), left(play, "end").as_str()), (Some("broken"), "8"));
            play.world.hurt_at(vase, 50., None, "bullet", None);
            play.world.fire_named("vase", None);
            assert_eq!((said(play), left(play, "end").as_str(), left(play, "ouch").as_str()), (None, "8", "8"));
        }
        let mut used = Play::new("breaks-used", &entities, &scripts());
        used.world.fire_named("vase", None);
        assert!(said(&mut used).is_some());
        assert_eq!((used.world.ents[vase].version, left(&used, "end").as_str()), (Version::Broken, "8"));
    }

    /// TC-2 (C2): a level saved in the middle of a script goes on from there.
    #[test]
    fn a_level_saved_in_the_middle_of_a_script_goes_on() {
        let entities = [START, RUNNER, &[("classname", "func_static"), ("targetname", "plate"), ("origin", "0 0 0")][..], &[("classname", "target_scriptrunner"), ("targetname", "late"), ("usescript", "b"), ("delay", "2")]];
        let script = || vec![say(30, &["late"]), say(26, &["SET_PLAYER_LOCKED", "true"]), affect("plate", 56.), wait(500.), (21, vec![word(14), number(0.), number(0.), number(80.), number(1000.)]), end(), wait(1200.), say(29, &["there"])];
        let scripts = [("a", script()), ("b", vec![say(26, &["SET_PLAYER_LOCKED", "false"])])];
        let mut play = Play::new("saved", &entities, &scripts);
        play.go(1.);
        let kept = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
        let save: savestate::Save = serde_json::from_str(&kept).unwrap();
        let mut back = Play::new("restored", &entities, &scripts);
        savestate::apply(&save, &mut back.world, None, &mut back.assets);
        assert!(back.world.frozen);
        for play in [&mut play, &mut back] {
            let plate = play.find("plate");
            assert!(play.world.centerprint.is_none());
            play.go(0.4);
            assert!(play.world.centerprint.is_some());
            play.go(0.5);
            assert_eq!(play.world.ents[plate].origin.z, 80.);
            assert!(play.world.frozen);
            play.go(0.5);
            assert!(!play.world.frozen);
        }
    }

    /// TC-2 (R-EF-006.C1, C2, C3): who has no name is there from the start as the list has them; who
    /// has one comes when called, as often as told, and goes where the script sends them.
    #[test]
    fn characters_come_when_they_are_called() {
        let list = "MadeUp\n{\n height 60\n playerteam TEAM_A\n}\n";
        let entities = [
            START,
            RUNNER,
            &[("classname", "NPC_Kind"), ("npc_type", "madeup"), ("origin", "300 0 24"), ("angle", "90"), ("health", "7")][..],
            &[("classname", "NPC_Kind"), ("npc_type", "madeup"), ("origin", "300 99 24"), ("spawnflags", "512")],
            &[("classname", "NPC_Kind"), ("npc_type", "madeup"), ("origin", "-200 0 24"), ("targetname", "call"), ("npc_targetname", "ann"), ("count", "2"), ("spawnscript", "b")],
            &[("classname", "waypoint"), ("targetname", "there"), ("origin", "-200 200 24")],
        ];
        let sent = vec![affect("ann", 56.), say(41, &["go"]), say(26, &["navgoal", "there"]), end(), say(42, &["go"]), say(23, &["go"]), say(29, &["there"]), end()];
        let scripts = [("a", vec![say(30, &["call"]), wait(200.), sent[0].clone()].into_iter().chain(sent[1..].iter().cloned()).collect()), ("b", vec![say(26, &["SET_HEALTH", "55"])])];
        let mut play = Play::with("called", &entities, &scripts, &[("ext_data/npcs.cfg", list)]);
        let people = |world: &World| world.ents.iter().enumerate().filter(|(_, e)| e.figure.is_some() && !e.removed).map(|(id, _)| id).collect::<Vec<_>>();
        let there = people(&play.world);
        assert_eq!(there.len(), 1, "one waits to be called, and one is for another skill");
        let e = &play.world.ents[there[0]];
        let state = &e.figure.as_ref().unwrap().state;
        assert_eq!((state.health, state.height, state.team.as_str()), (7., 60., "a"));
        assert!((e.rotation * Vec3::X).y > 0.99);
        play.go(1.);
        let ann = play.find("ann");
        assert_eq!(people(&play.world).len(), 2);
        assert_eq!(play.world.ents[ann].figure.as_ref().unwrap().state.health, 55.);
        assert!(play.world.ents[ann].origin.y > 50. && play.world.centerprint.is_none(), "on the way");
        play.go(1.5);
        assert!(play.world.ents[ann].origin.y > 190. && play.world.centerprint.is_some());
        // A saved game keeps her, and still calls her before where she came from.
        let kept = serde_json::to_string(&savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new())).unwrap();
        let mut back = Play::with("called-back", &entities, &scripts, &[("ext_data/npcs.cfg", list)]);
        savestate::apply(&serde_json::from_str(&kept).unwrap(), &mut back.world, None, &mut back.assets);
        back.go(0.1);
        assert_eq!(people(&back.world).len(), 2);
        assert_eq!(back.world.ents[ann].origin, play.world.ents[ann].origin);
        assert_eq!(back.world.stage.state.as_ref().and_then(|s| s.downcast_ref::<Level>()).unwrap().names["ann"][0], ann);
        for _ in 0..2 {
            play.world.fire_named("call", None);
            play.go(0.1);
        }
        assert_eq!(people(&play.world).len(), 3, "two come and no more");
    }

    /// TC (R-EF-004): on each skill what its flags leave out isn't there, whatever it is, scripts
    /// are told the skill, and a save keeps it.
    #[test]
    fn a_skill_leaves_its_own_out_and_is_told_and_kept() {
        use crate::bsp::Difficulty;
        let flagged = ["256", "512", "1024"].map(|flag| [("classname", "NPC_Kind"), ("npc_type", "madeup"), ("origin", "300 0 24"), ("spawnflags", flag)]);
        let others = ["func_static", "misc_model_breakable", "item_hypo", "target_relay"];
        let others = others.map(|class| [("classname", class), ("targetname", class), ("origin", "0 99 9"), ("spawnflags", "256")]);
        let entities = [&flagged[0][..], &flagged[1], &flagged[2], &others[0], &others[1], &others[2], &others[3]];
        let entities: Vec<_> = entities.iter().map(|keys| keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()).collect();
        let map = Bsp { entities, ..Bsp::two_boxes() };
        for (skill, difficulty) in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard].into_iter().enumerate() {
            let mut world = World::new_by(&Bsp { difficulty, entities: map.entities.clone(), ..Bsp::two_boxes() }, &super::super::RULES);
            let gone: Vec<bool> = (0..7).map(|id| world.ents[id].removed).collect();
            let easy = skill == 0;
            assert_eq!(gone, [skill == 0, skill == 1, skill == 2, easy, easy, easy, easy], "skill {skill}");
            assert_eq!(super::super::skill::of(&world), skill);
            let player = world.player;
            let mut assets = folder("skill", &[], &[]);
            let told = Scene { world: &mut world, assets: &mut assets, solid: None, level: &mut Level::default(), trace: false }.get(player, "SET_SKILL");
            assert!(matches!(told, Some(Value::Number(n)) if n == skill as f32));
            let kept = serde_json::to_string(&savestate::capture(&world, None, "m", Vec3::ZERO, 0., 0., Vec::new())).unwrap();
            assert_eq!(serde_json::from_str::<savestate::Save>(&kept).unwrap().skill, Some(skill as f32));
            // TC-19 (R-EF-004.C34): the limit is kept too, and a save without one has the usual.
            world.handicap = 200.;
            let kept = serde_json::to_string(&savestate::capture(&world, None, "m", Vec3::ZERO, 0., 0., Vec::new())).unwrap();
            assert_eq!(serde_json::from_str::<savestate::Save>(&kept).unwrap().handicap, Some(200.));
        }
    }
}
