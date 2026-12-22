//! What characters say when the player uses them, and what they call out in a fight.
//!
//! A script or a model gives a character its lines in two steps: `alias` names each line's sound,
//! and `dialog` registers a set of them, every alias that begins with the set's name, with when
//! it may be used. Using the character picks the first set whose conditions hold and says its
//! next line (gamex86.dll: the choice `0x100e2844`, the `Talk` behaviour `0x1004e07c` and
//! `0x1004e558`). First the player says a greeting, when one is registered ("Cadet."); then the
//! character turns to the player, or only its head, as `settalkwatchmode` says, answers, and
//! turns back once the player has gone.
//!
//! State machines ask for a remark by its context (`incontext "incombat"`, `0x100e32a8`).
//!
//! Not done, as no script uses them: `radiusdialog`, `contextresponse`, and the `anxious` dialog
//! mode, in which a character speaks up on its own (`setdialogmode` is only ever `normal`).
use super::acting;
use super::lang::Value;
use super::vm::{float, text};
use super::world::World;
use crate::arena::actors::Actor;
use crate::assets::Assets;
use serde::{Deserialize, Serialize};

/// How far the player goes before a character they talked to turns back, in units (gamex86.dll
/// `0x104f950c`, squared).
const LEAVES: f32 = 100.;
/// The least time between one character's remarks, and what chance adds to it, in seconds
/// (gamex86.dll Actor constructor, `+0x620`; `0x100e32a8`).
const REMARK_GAP: (f32, f32) = (15., 1.);

/// When a set of lines is used.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
enum Kind {
    /// The character's answer when used.
    #[default]
    Answer,
    /// The player's own words before that.
    Greeting,
    /// The answer of a character that is fighting.
    Combat,
    /// Only near the player; no script has any.
    Radius,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
enum Needs {
    /// A script variable that is true, or that isn't.
    Var(String, bool),
    Equals(String, i32),
    /// The remark a state machine asks for.
    Context(String),
    /// An item carried by the player: whether it must be.
    Never,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct Set {
    name: String,
    kind: Kind,
    /// Any line, not the next in order.
    any: bool,
    chance: Option<f32>,
    needs: Vec<Needs>,
    /// The line last said, so the next follows it.
    last: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Line {
    name: String,
    path: String,
    /// Said once and never again (`stop`).
    once: bool,
    said: bool,
    /// The gesture that goes with it (`anim`).
    clip: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
enum Watch {
    #[default]
    Turn,
    Head,
    Ignore,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// The player's greeting is being said, until then.
    Greeted(f32),
    /// It answers as soon as it faces the player.
    Turning,
    Answered,
}

#[derive(Clone, Copy, Debug)]
struct Conversation {
    stage: Stage,
    watch: Watch,
    /// The way it faced, and what its head watched, before.
    facing: f32,
    head: Option<usize>,
}

/// Everything a character has to say, and how it behaves as it does.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Lines {
    sets: Vec<Set>,
    lines: Vec<Line>,
    watch: Watch,
    /// The chance that it makes a remark it is asked for (`talkiness`).
    talkiness: f32,
    /// When it may next make one.
    quiet_until: f32,
    /// One of its group has just made this remark, so it lets it pass once.
    passed: Option<String>,
    #[serde(skip)]
    with_player: Option<Conversation>,
}

impl Default for Lines {
    fn default() -> Self {
        // A character's talkiness when nothing gives one is assumed: nearly all are given one.
        Self { sets: Vec::new(), lines: Vec::new(), watch: Watch::Turn, talkiness: 1., quiet_until: 0., passed: None, with_player: None }
    }
}

/// A line picked: its sound and its gesture.
type Picked = (String, Option<String>);

impl Lines {
    fn add_set(&mut self, words: &[String]) {
        let mut words = words.iter();
        let Some(name) = words.next() else { return };
        let mut set = Set { name: name.to_ascii_lowercase(), ..Set::default() };
        while let Some(word) = words.next() {
            let word = word.to_ascii_lowercase();
            let mut operand = || words.next().map(|w| w.to_ascii_lowercase()).unwrap_or_default();
            match word.as_str() {
                "randompick" => set.any = true,
                "radiusdialog" => set.kind = Kind::Radius,
                "greetingdialog" => set.kind = Kind::Greeting,
                "combatdialog" => set.kind = Kind::Combat,
                "random" => set.chance = operand().parse().ok(),
                "depends" => set.needs.push(Needs::Var(operand(), true)),
                "dependsnot" => set.needs.push(Needs::Var(operand(), false)),
                "dependsint" => {
                    let name = operand();
                    let value = operand().parse::<f32>().unwrap_or(0.) as i32;
                    set.needs.push(Needs::Equals(name, value));
                }
                "contextinitiator" => set.needs.push(Needs::Context(operand())),
                // Items and answers to others' remarks: nothing in the game's data uses them.
                "playerhas" | "playerhasnot" | "has" | "has_not" | "contextresponse" => {
                    operand();
                    set.needs.push(Needs::Never);
                }
                _ => {}
            }
        }
        // Registered again, it takes the old one's place.
        self.sets.retain(|s| s.name != set.name || s.kind != set.kind || s.needs != set.needs);
        self.sets.push(set);
    }
    fn add_line(&mut self, words: &[String]) {
        let [name, path, options @ ..] = words else { return };
        let has = |word: &str| options.iter().position(|o| o.eq_ignore_ascii_case(word));
        let line = Line {
            name: name.to_ascii_lowercase(),
            path: path.clone(),
            once: has("stop").is_some(),
            said: false,
            clip: has("anim").and_then(|i| options.get(i + 1)).cloned(),
        };
        self.lines.retain(|l| l.name != line.name);
        let at = self.lines.partition_point(|l| l.name < line.name);
        self.lines.insert(at, line);
    }
    /// The next line of a set, or any of it, leaving out those said for good.
    fn pick(&mut self, set: usize, roll: impl Fn(usize) -> usize) -> Option<Picked> {
        let set = &mut self.sets[set];
        let left = (0..self.lines.len()).filter(|&i| self.lines[i].name.starts_with(&set.name) && !(self.lines[i].once && self.lines[i].said)).collect::<Vec<_>>();
        let first = *left.first()?;
        let i = if set.any {
            left[roll(left.len()).min(left.len() - 1)]
        } else {
            left.into_iter().find(|&i| set.last.as_ref().is_none_or(|last| self.lines[i].name > *last)).unwrap_or(first)
        };
        let line = &mut self.lines[i];
        line.said = true;
        set.last = Some(line.name.clone());
        Some((line.path.clone(), line.clip.clone()))
    }
    /// Whether using it could get an answer at all.
    pub fn answers(&self) -> bool {
        self.sets.iter().any(|s| matches!(s.kind, Kind::Answer | Kind::Combat) && !s.needs.iter().any(|n| matches!(n, Needs::Context(_) | Needs::Never)))
    }
    /// Break off with the player; gives back what its head watched before.
    pub fn break_off(&mut self) -> Option<Option<usize>> {
        self.with_player.take().map(|c| c.head)
    }
}

fn chance(of: f32) -> bool {
    of >= 1. || macroquad::rand::gen_range(0f32, 1.) < of
}

/// The first set of this kind whose conditions hold and that has a line left to say.
fn choose(world: &mut World, id: usize, kind: Kind, context: Option<&str>) -> Option<Picked> {
    let sets = world.ents[id].lines.as_ref()?.sets.clone();
    for (i, set) in sets.iter().enumerate() {
        if set.kind != kind && context.is_none() {
            continue;
        }
        let asked = set.needs.iter().any(|n| matches!(n, Needs::Context(_)));
        let holds = asked == context.is_some()
            && set.needs.iter().all(|need| match need {
                Needs::Var(name, wanted) => world.script_number(name).is_some_and(|v| v != 0.) == *wanted,
                Needs::Equals(name, value) => world.script_number(name).is_some_and(|v| v as i32 == *value),
                Needs::Context(c) => context.is_some_and(|x| x.eq_ignore_ascii_case(c)),
                Needs::Never => false,
            })
            && set.chance.is_none_or(chance);
        if holds {
            let lines = world.ents[id].lines.as_mut()?;
            if let Some(found) = lines.pick(i, |n| macroquad::rand::gen_range(0, n)) {
                return Some(found);
            }
        }
    }
    None
}

/// The lines a model's own definition gives (`shared-dialog-borg.tik`).
pub fn from_model(world: &mut World, id: usize, server: &[(String, Vec<String>)]) {
    if world.ents[id].lines.is_some() {
        return;
    }
    let mut lines = Lines::default();
    for (command, args) in server {
        match command.as_str() {
            "alias" | "aliascache" => lines.add_line(args),
            "dialog" => lines.add_set(args),
            "talkiness" => lines.talkiness = args.first().and_then(|a| a.parse().ok()).unwrap_or(1.),
            _ => {}
        }
    }
    // Models name plenty of other sounds too; only one with lines to say keeps them.
    if lines.sets.is_empty() {
        lines.lines.clear();
    }
    world.ents[id].lines = Some(Box::new(lines));
}

/// A script's commands about what a character says. False when it isn't one.
pub fn command(world: &mut World, id: usize, name: &str, args: &[Value]) -> bool {
    if !matches!(name, "alias" | "dialog" | "settalkwatchmode" | "setdialogmode" | "talkiness") {
        return false;
    }
    let words = args.iter().map(|v| text(Some(v))).collect::<Vec<_>>();
    let lines = world.ents[id].lines.get_or_insert_with(Default::default);
    match name {
        "alias" => lines.add_line(&words),
        "dialog" => lines.add_set(&words),
        "talkiness" => lines.talkiness = float(args.first()),
        "settalkwatchmode" => {
            lines.watch = match words.first().map(|w| w.to_ascii_lowercase()).as_deref() {
                Some("ignore") => Watch::Ignore,
                Some("headwatchonly") => Watch::Head,
                Some("turnto") => Watch::Turn,
                _ => lines.watch,
            }
        }
        // Only ever `normal`: it speaks when spoken to.
        _ => {}
    }
    true
}

/// The sound a name stands for, when it is one of the character's own lines.
pub fn path_of(world: &World, id: usize, name: &str) -> Option<String> {
    let lines = world.ents[id].lines.as_ref()?;
    lines.lines.iter().find(|l| l.name.eq_ignore_ascii_case(name)).map(|l| l.path.clone())
}

/// A state machine asks for a remark in this context.
pub fn remark(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, context: &str) {
    let now = world.time;
    let busy = world.ents[id].talking(now);
    let Some(lines) = world.ents[id].lines.as_mut() else { return };
    if !chance(lines.talkiness) || busy || now < lines.quiet_until {
        return;
    }
    if lines.passed.as_deref().is_some_and(|p| p.eq_ignore_ascii_case(context)) {
        lines.passed = None;
        return;
    }
    let Some((path, _)) = choose(world, id, Kind::Answer, Some(context)) else { return };
    for other in world.group_of(id) {
        if other != id {
            if let Some(lines) = &mut world.ents[other].lines {
                lines.passed = Some(context.to_owned());
            }
        }
    }
    if let Some(lines) = &mut world.ents[id].lines {
        lines.quiet_until = now + REMARK_GAP.0 + macroquad::rand::gen_range(0., REMARK_GAP.1);
    }
    trace(world, id, actor, &format!("remarks \"{context}\" {path}"));
    acting::call_out(world, assets, id, actor, &path);
}

/// ARENAVM_TRACE_TALK: print what characters used by the player do, and the remarks they make.
fn trace(world: &World, id: usize, actor: &Actor, what: &str) {
    if std::env::var_os("ARENAVM_TRACE_TALK").is_some() {
        println!("talk {:7.2} {} facing {:.0} {what}", world.time, world.ents[id].name, actor.facing);
    }
}

fn toward_player(world: &World, id: usize) -> f32 {
    let d = world.ents[world.player].origin - world.ents[id].origin;
    d.y.atan2(d.x).to_degrees()
}

/// The player has used this character.
fn begin(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor) {
    let now = world.time;
    if world.ents[id].talking(now) || actor.health <= 0. || world.cinematic || world.cin_run.is_some() {
        return;
    }
    let Some(lines) = &world.ents[id].lines else { return };
    let before = lines.with_player;
    if matches!(before, Some(Conversation { stage: Stage::Greeted(_) | Stage::Turning, .. })) {
        return;
    }
    // One in a fight answers over its shoulder.
    if actor.brain.as_ref().is_some_and(|b| b.enemy.is_some()) {
        if let Some((path, _)) = choose(world, id, Kind::Combat, None).or_else(|| choose(world, id, Kind::Answer, None)) {
            acting::say(world, assets, id, Some(actor), &path);
        }
        return;
    }
    // One that a script is walking somewhere goes on walking.
    let led = actor.walk.as_ref().is_some_and(|w| !w.careful);
    let watch = if led && lines.watch == Watch::Turn { Watch::Head } else { lines.watch };
    if !led && actor.walk.take().is_some() {
        actor.rest(assets);
    }
    let stage = match choose(world, id, Kind::Greeting, None) {
        Some((path, _)) => {
            let player = world.player;
            acting::say_from(world, assets, player, &path);
            Stage::Greeted(world.ents[player].speaking_until)
        }
        None => Stage::Turning,
    };
    let (facing, head) = before.map_or((actor.facing, actor.head_target), |b| (b.facing, b.head));
    if watch != Watch::Ignore {
        actor.head_target = Some(world.player);
    }
    if let Some(lines) = &mut world.ents[id].lines {
        lines.with_player = Some(Conversation { stage, watch, facing, head });
    }
    trace(world, id, actor, &format!("used: {stage:?} {watch:?}"));
}

/// A character's part in a conversation, each frame.
pub fn tick(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor) {
    if world.talk_to == Some(id) {
        world.talk_to = None;
        begin(world, assets, id, actor);
    }
    let Some(mut now_with) = world.ents[id].lines.as_ref().and_then(|l| l.with_player) else { return };
    let now = world.time;
    let fighting = actor.brain.as_ref().is_some_and(|b| b.enemy.is_some());
    let gone = world.ents[world.player].origin.distance(world.ents[id].origin) > LEAVES;
    let over = now_with.stage == Stage::Answered && !world.ents[id].talking(now) && gone;
    if over || fighting || actor.health <= 0. || world.cinematic || world.cin_run.is_some() {
        if now_with.watch != Watch::Ignore {
            actor.head_target = now_with.head;
        }
        if over && now_with.watch == Watch::Turn && actor.walk.is_none() {
            actor.turn = Some(now_with.facing);
        }
        if let Some(lines) = &mut world.ents[id].lines {
            lines.with_player = None;
        }
        trace(world, id, actor, "done");
        return;
    }
    let want = toward_player(world, id);
    let off = (want - actor.facing + 180.).rem_euclid(360.) - 180.;
    let turns = now_with.watch == Watch::Turn;
    if let Stage::Greeted(until) = now_with.stage {
        if now >= until {
            now_with.stage = Stage::Turning;
        }
    }
    if turns && !matches!(now_with.stage, Stage::Greeted(_)) && off.abs() > 2. {
        actor.turn = Some(want);
    }
    if now_with.stage == Stage::Turning && (!turns || off.abs() < 10.) {
        now_with.stage = Stage::Answered;
        if let Some((path, clip)) = choose(world, id, Kind::Answer, None) {
            trace(world, id, actor, &format!("answers {path}"));
            acting::say(world, assets, id, Some(actor), &path);
            if let Some(clip) = clip {
                actor.play_torso(assets, &clip, false);
            }
        }
    }
    // Its own mind waits until it has finished.
    if now_with.stage != Stage::Answered || world.ents[id].talking(now) {
        actor.scripted_until = actor.scripted_until.max(now + 0.2);
    }
    if let Some(lines) = &mut world.ents[id].lines {
        lines.with_player = Some(now_with);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }
    fn said(lines: &mut Lines, set: usize) -> Option<String> {
        lines.pick(set, |_| 0).map(|p| p.0)
    }
    #[test]
    fn lines_go_in_order_and_those_said_once_are_not_said_again() {
        let mut l = Lines::default();
        // As the Academy's Telsia: three lines once each, and then the last for good.
        for line in ["generalTelsia1 a stop", "generalTelsia2 b stop", "generalTelsia3 c", "other1 x"] {
            l.add_line(&words(line));
        }
        l.add_set(&words("generalTelsia dependsnot level.telsiaInCourtyard"));
        assert_eq!((0..5).filter_map(|_| said(&mut l, 0)).collect::<String>(), "abccc");
        // Without `stop` they go round.
        l.add_line(&words("talkA d"));
        l.add_line(&words("talkB e"));
        l.add_set(&words("talk"));
        assert_eq!((0..5).filter_map(|_| said(&mut l, 1)).collect::<String>(), "deded");
        // And a set whose lines are all said has nothing more to say.
        l.add_line(&words("found1 f stop"));
        l.add_set(&words("found"));
        assert_eq!((said(&mut l, 2).as_deref(), said(&mut l, 2)), (Some("f"), None));
    }
    #[test]
    fn a_set_is_used_only_when_its_conditions_hold() {
        let mut w = World::default();
        let id = w.add_named(crate::arena::script::world::Ent { name: "guard".into(), ..Default::default() });
        for (name, args) in [
            ("alias", vec!["no1", "no"]),
            ("alias", vec!["yes1", "yes"]),
            ("alias", vec!["hail1", "hail"]),
            ("alias", vec!["shout1", "shout"]),
            ("dialog", vec!["no", "dependsint", "level.access", "0"]),
            ("dialog", vec!["yes", "dependsint", "level.access", "1"]),
            ("dialog", vec!["hail", "greetingdialog"]),
            ("dialog", vec!["shout", "randompick", "contextinitiator", "incombat"]),
        ] {
            let args = args.into_iter().map(|a| Value::Str(a.into())).collect::<Vec<_>>();
            assert!(command(&mut w, id, name, &args));
        }
        let say = |w: &mut World, kind, context| choose(w, id, kind, context).map(|p| p.0);
        assert_eq!(say(&mut w, Kind::Answer, None), None, "the variable isn't there yet");
        w.set_level_number("access", 0.);
        assert_eq!(say(&mut w, Kind::Answer, None).as_deref(), Some("no"));
        w.set_level_number("access", 1.);
        assert_eq!(say(&mut w, Kind::Answer, None).as_deref(), Some("yes"));
        assert_eq!(say(&mut w, Kind::Greeting, None).as_deref(), Some("hail"));
        assert_eq!(say(&mut w, Kind::Answer, Some("incombat")).as_deref(), Some("shout"));
        assert_eq!(say(&mut w, Kind::Answer, Some("postcombat")), None);
    }
    #[test]
    fn what_a_character_has_said_is_kept_in_a_save() {
        let mut l = Lines::default();
        l.add_line(&words("a1 first stop"));
        l.add_line(&words("a2 second stop"));
        l.add_set(&words("a"));
        said(&mut l, 0);
        let mut back: Lines = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
        assert_eq!(said(&mut back, 0).as_deref(), Some("second"));
        assert_eq!(said(&mut back, 0), None);
    }
}
