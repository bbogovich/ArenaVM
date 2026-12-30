//! Running compiled level scripts. Each entity runs its own commands in order; `affect` hands a
//! block of them to another. It knows nothing of the engine: what a command does to the level goes
//! through [`Host`], which answers when that will be over. Nothing waits for anything but a time or
//! a signal, so no script hangs on something this engine doesn't do yet.
//!
//! The meaning of each command was read from the game's program without running it; what that left
//! open is marked assumed.
use super::ibi::{Compare, Expr, Kind, Op, Script, Shot};
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Text(String),
    Number(f32),
    Vector(Vec3),
}

impl Value {
    pub fn text(&self) -> String {
        match self {
            Value::Text(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Vector(v) => format!("{} {} {}", v.x, v.y, v.z),
        }
    }
    /// As a number: a string counts as what it spells.
    pub fn number(&self) -> f32 {
        match self {
            Value::Text(text) => text.trim().parse().ok().filter(|n: &f32| n.is_finite()).unwrap_or(0.),
            Value::Number(number) => *number,
            Value::Vector(_) => 0.,
        }
    }
    pub fn vector(&self) -> Option<Vec3> {
        match self {
            Value::Vector(v) => Some(*v),
            Value::Text(text) => {
                let n: Vec<f32> = text.split_whitespace().filter_map(|n| n.parse().ok()).collect();
                (n.len() == 3).then(|| Vec3::from_slice(&n))
            }
            Value::Number(_) => None,
        }
    }
}

/// Something a script does to the level. Times are in seconds.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Sound { channel: String, path: String },
    Move { to: Vec3, angles: Option<Vec3>, time: f32 },
    Rotate { angles: Vec3, time: f32 },
    Set { key: String, value: Value },
    Print(String),
    Use(String),
    Kill(String),
    Remove(String),
    /// Its words as written: times are still in milliseconds.
    Camera(Shot, Vec<Value>),
    Play { kind: String, path: String },
}

/// Whether one that a script speaks to is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum There {
    Yes,
    /// It may have been called just now, and then is there before this tick is over.
    Soon,
    No,
}

/// The level the scripts run in.
pub trait Host {
    fn now(&self) -> f32;
    fn script(&mut self, name: &str) -> Option<Rc<Script>>;
    /// The entity a script calls by this name; `me` runs the script.
    fn find(&mut self, name: &str, me: usize) -> Option<usize>;
    fn tag(&mut self, name: &str, angles: bool) -> Option<Vec3>;
    /// Something the game knows about the one running the script.
    fn get(&mut self, me: usize, name: &str) -> Option<Value>;
    /// From 0 to 1.
    fn random(&mut self) -> f32;
    /// Do it, and say when it will be over: now, or earlier, for what is done at once.
    fn act(&mut self, me: usize, act: Act) -> f32;
    /// What was just done has no end that is known yet: a number to ask `pending` about.
    fn begun(&mut self) -> Option<u32> {
        None
    }
    /// Whether what `me` began under this number is still going on.
    fn pending(&self, _me: usize, _begun: u32) -> bool {
        false
    }
    /// Whether the one a script calls by this name is there to be told something.
    fn there(&self, _me: usize, _name: &str) -> There {
        There::Yes
    }
    /// Something is wrong with a script. The same is said once.
    fn wrong(&mut self, me: usize, what: String);
    /// A command is about to run, for a log; `on` says that its script has run on without a pause
    /// since before, and has been logged doing so.
    fn trace(&mut self, _me: usize, _op: &Op, _on: bool) {}
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Wait {
    Until(f32),
    Group(String),
    Signal(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum Block {
    /// A script, or a block handed over by another: the commands under it are another matter.
    Whole,
    Inner,
    /// Rounds left, without end below 0.
    Loop(usize, i32),
    Task,
}

/// Commands being gone through: where in which script, up to where, and what is waited for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Frame {
    script: String,
    next: usize,
    end: usize,
    block: Block,
    /// The task these commands count towards.
    task: Option<String>,
    wait: Option<Wait>,
}

/// A named set of commands, run by `do`, over when all it began is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Task {
    script: String,
    start: usize,
    end: usize,
    until: f32,
    /// What it began that has no known end; none in a save from before any had.
    #[serde(default)]
    pending: Vec<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Runner {
    /// The last is the one being run.
    frames: Vec<Frame>,
    tasks: BTreeMap<String, Task>,
}

/// What one is told that may have been called just now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Told {
    frames: Vec<Frame>,
    /// It drops all that one did before.
    afresh: bool,
}

/// Everything about a level's scripts that a saved game has to keep.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Machine {
    runners: BTreeMap<usize, Runner>,
    signals: BTreeSet<String>,
    variables: BTreeMap<String, Value>,
    /// By the place where who is told comes from.
    #[serde(default)]
    told: BTreeMap<usize, Told>,
    /// Those whose scripts ran on without a pause the last time.
    #[serde(skip)]
    running_on: BTreeSet<usize>,
}

/// Commands one entity runs before the others have their turn and time goes on: the game calls a
/// script that runs more than 256 a runaway.
const AT_ONCE: usize = 256;
/// Blocks and scripts inside each other.
const DEEPEST: usize = 64;

impl Machine {
    /// Run a script on an entity: at the next step, before what that is doing (assumed).
    pub fn start(&mut self, host: &mut dyn Host, me: usize, name: &str) -> bool {
        let Some(script) = host.script(name) else { return false };
        let frames = &mut self.runners.entry(me).or_default().frames;
        if frames.len() >= DEEPEST {
            host.wrong(me, format!("too many scripts at once: {name}"));
            return false;
        }
        frames.push(Frame { script: name.to_owned(), next: 0, end: script.ops.len(), block: Block::Whole, task: None, wait: None });
        true
    }
    pub fn stop(&mut self, me: usize) {
        self.runners.remove(&me);
    }
    /// What was told to who comes from a place is for the one who has. Says whether there was any.
    pub fn hand_over(&mut self, from: usize, to: usize) -> bool {
        let Some(told) = self.told.remove(&from) else { return false };
        let runner = self.runners.entry(to).or_default();
        if told.afresh {
            runner.frames.clear();
        }
        runner.frames.extend(told.frames);
        true
    }
    /// Nobody came after all: what they were told is lost.
    pub fn nobody_came(&mut self) {
        self.told.clear();
    }
    /// The same for everyone of whom this is so.
    pub fn stop_all(&mut self, of: impl Fn(usize) -> bool) {
        self.runners.retain(|&me, _| !of(me));
    }
    /// Someone sent off has got there, or won't: what waited for that is over.
    pub fn arrived(&mut self, me: usize, now: f32) {
        for task in self.runners.get_mut(&me).into_iter().flat_map(|r| r.tasks.values_mut()) {
            if task.until > super::characters::UNTIL_THERE / 2. {
                task.until = now;
            }
        }
    }
    /// How many entities have commands left.
    pub fn running(&self) -> usize {
        self.runners.values().filter(|r| !r.frames.is_empty()).count()
    }
    /// Who still waits, in which script, at which command, and for what.
    #[cfg(test)]
    pub fn waiting(&self) -> Vec<(usize, String, usize, String)> {
        let frames = self.runners.iter().flat_map(|(me, r)| r.frames.iter().map(move |f| (*me, f)));
        frames.filter_map(|(me, f)| f.wait.as_ref().map(|w| (me, f.script.clone(), f.next, format!("{w:?}")))).collect()
    }
    pub fn variable(&self, name: &str) -> Option<&Value> {
        self.variables.get(&name.to_ascii_lowercase())
    }

    /// Run what is ready to.
    pub fn step(&mut self, host: &mut dyn Host) {
        let mut turn: VecDeque<usize> = self.runners.keys().copied().collect();
        let mut done = BTreeMap::<usize, usize>::new();
        let mut running_on = BTreeSet::new();
        while let Some(me) = turn.pop_front() {
            let count = done.entry(me).or_default();
            while self.ready(host, me) {
                if *count >= AT_ONCE {
                    let at = self.runners[&me].frames.last().map_or(String::new(), |f| f.script.clone());
                    host.wrong(me, format!("{at} runs on without a pause"));
                    running_on.insert(me);
                    break;
                }
                *count += 1;
                if let Some(other) = self.command(host, me) {
                    turn.push_back(other);
                }
            }
        }
        self.running_on = running_on;
        self.runners.retain(|_, r| !(r.frames.is_empty() && r.tasks.is_empty()));
    }

    /// Whether the entity has a command to run now: ends what is over on the way.
    fn ready(&mut self, host: &mut dyn Host, me: usize) -> bool {
        loop {
            let Some(runner) = self.runners.get_mut(&me) else { return false };
            let Some(frame) = runner.frames.last_mut() else { return false };
            let over = match &frame.wait {
                None => true,
                Some(Wait::Until(time)) => host.now() >= *time,
                Some(Wait::Group(name)) => runner.tasks.get(name).is_none_or(|t| host.now() >= t.until && !t.pending.iter().any(|&begun| host.pending(me, begun))),
                Some(Wait::Signal(name)) => self.signals.remove(name),
            };
            if !over {
                return false;
            }
            frame.wait = None;
            if frame.next < frame.end {
                return true;
            }
            match &mut frame.block {
                Block::Loop(start, left) if *left != 1 => {
                    *left = (*left - 1).max(-1);
                    frame.next = *start;
                    // One without a command in it would never end.
                    if frame.next < frame.end {
                        return true;
                    }
                    runner.frames.pop();
                }
                _ => {
                    runner.frames.pop();
                }
            }
        }
    }

    fn value(&mut self, host: &mut dyn Host, me: usize, expr: &Expr) -> Option<Value> {
        let value = match expr {
            Expr::Text(text) => Some(Value::Text(text.clone())),
            Expr::Number(number) => Some(Value::Number(*number)),
            Expr::Vector(vector) => Some(Value::Vector(*vector)),
            Expr::Random(low, high) => Some(Value::Number(low + (high - low) * host.random())),
            Expr::Get(kind, name) => {
                let found = self.variable(name).cloned().or_else(|| host.get(me, name));
                found.and_then(|v| match kind {
                    Kind::Text => Some(Value::Text(v.text())),
                    Kind::Number => Some(Value::Number(v.number())),
                    Kind::Vector => v.vector().map(Value::Vector),
                })
            }
            Expr::Tag(name, angles) => {
                let name = self.value(host, me, name)?.text();
                host.tag(&name, *angles).map(Value::Vector)
            }
        };
        if value.is_none() {
            host.wrong(me, format!("nothing known of {expr:?}"));
        }
        value
    }

    /// Numbers compare with numbers and like with like; only numbers are more or less. Strings are
    /// equal whatever their case (assumed).
    fn compare(a: &Value, how: Compare, b: &Value) -> Option<bool> {
        let equal = match (a, b) {
            (Value::Number(a), Value::Number(b)) => match how {
                Compare::Greater => return Some(a > b),
                Compare::Less => return Some(a < b),
                _ => a == b,
            },
            (Value::Text(a), Value::Text(b)) => a.eq_ignore_ascii_case(b),
            (Value::Vector(a), Value::Vector(b)) => a == b,
            _ => return None,
        };
        match how {
            Compare::Equal => Some(equal),
            Compare::Unequal => Some(!equal),
            _ => None,
        }
    }

    /// Run the next command of an entity, which has one. Returns another that has to run too.
    fn command(&mut self, host: &mut dyn Host, me: usize) -> Option<usize> {
        let frame = self.runners.get_mut(&me)?.frames.last_mut()?;
        let (name, at, task) = (frame.script.clone(), frame.next, frame.task.clone());
        let within = task.clone();
        let Some(script) = host.script(&name).filter(|s| at < s.ops.len()) else {
            frame.next = frame.end;
            host.wrong(me, format!("{name} is not what it was"));
            return None;
        };
        let (op, end) = (&script.ops[at], script.ends[at]);
        frame.next = end + 1;
        if *op == Op::End {
            return None;
        }
        host.trace(me, op, self.running_on.contains(&me));
        let inner = |start: usize, end: usize, block: Block, task: Option<String>| Frame { script: name.clone(), next: start, end, block, task, wait: None };
        let mut act = None;
        match op {
            Op::Affect(who, flush) => {
                let who = self.value(host, me, who)?.text();
                let found = host.find(&who, me);
                let there = found.map_or(There::No, |other| host.there(other, &who));
                let Some(other) = found.filter(|_| there != There::No) else {
                    host.wrong(me, format!("{name} affects {who}, who isn't there"));
                    return None;
                };
                if there == There::Soon {
                    let told = self.told.entry(other).or_default();
                    if *flush {
                        *told = Told { frames: Vec::new(), afresh: true };
                    }
                    if told.frames.len() < DEEPEST {
                        told.frames.push(inner(at + 1, end, Block::Whole, None));
                    }
                    return None;
                }
                let runner = self.runners.entry(other).or_default();
                // What it was doing is dropped, but not the rest of this very script (assumed).
                if *flush && other != me {
                    runner.frames.clear();
                }
                if runner.frames.len() < DEEPEST {
                    runner.frames.push(inner(at + 1, end, Block::Whole, None));
                }
                return Some(other);
            }
            Op::Loop(count) => {
                let count = self.value(host, me, count)?.number() as i32;
                if count != 0 {
                    self.push(host, me, inner(at + 1, end, Block::Loop(at + 1, count), task));
                }
            }
            Op::If(a, how, b) => {
                let (a, b) = (self.value(host, me, a), self.value(host, me, b));
                let truth = a.as_ref().zip(b.as_ref()).and_then(|(a, b)| Self::compare(a, *how, b));
                if truth.is_none() {
                    host.wrong(me, format!("{name} compares {a:?} with {b:?}"));
                }
                let other = matches!(script.ops.get(end + 1), Some(Op::Else)).then(|| (end + 1, script.ends[end + 1]));
                if let Some((_, end)) = other {
                    self.runners.get_mut(&me)?.frames.last_mut()?.next = end + 1;
                }
                if truth == Some(true) {
                    self.push(host, me, inner(at + 1, end, Block::Inner, task));
                } else if let Some((at, end)) = other {
                    self.push(host, me, inner(at + 1, end, Block::Inner, task));
                }
            }
            // One without its `if`: passed over.
            Op::Else | Op::End => {}
            Op::Task(called) => {
                let task = Task { script: name.clone(), start: at + 1, end, until: 0., pending: Vec::new() };
                self.runners.get_mut(&me)?.tasks.insert(called.to_ascii_lowercase(), task);
            }
            Op::Do(called) => {
                let called = called.to_ascii_lowercase();
                let Some(task) = self.runners.get_mut(&me)?.tasks.get_mut(&called) else {
                    host.wrong(me, format!("{name} has no task {called}"));
                    return None;
                };
                (task.until, task.pending) = (host.now(), Vec::new());
                let frame = Frame { script: task.script.clone(), next: task.start, end: task.end, block: Block::Task, task: Some(called), wait: None };
                self.push(host, me, frame);
            }
            Op::Run(what) => {
                let what = self.value(host, me, what)?.text();
                match host.script(&what) {
                    Some(script) => self.push(host, me, Frame { script: what, next: 0, end: script.ops.len(), block: Block::Whole, task, wait: None }),
                    None => host.wrong(me, format!("{name} runs {what}, which isn't there")),
                }
            }
            Op::Wait(what) => {
                let wait = match self.value(host, me, what)? {
                    Value::Text(called) => {
                        let called = called.to_ascii_lowercase();
                        if !self.runners[&me].tasks.contains_key(&called) {
                            host.wrong(me, format!("{name} waits for {called}, which is no task"));
                            return None;
                        }
                        Wait::Group(called)
                    }
                    value => Wait::Until(host.now() + value.number() / 1000.),
                };
                self.runners.get_mut(&me)?.frames.last_mut()?.wait = Some(wait);
            }
            Op::WaitSignal(what) => {
                let what = self.value(host, me, what)?.text().to_ascii_lowercase();
                self.runners.get_mut(&me)?.frames.last_mut()?.wait = Some(Wait::Signal(what));
            }
            Op::Signal(what) => {
                let what = self.value(host, me, what)?.text().to_ascii_lowercase();
                self.signals.insert(what);
            }
            // All it was to do but the script this is in (assumed).
            Op::Flush => {
                let frames = &mut self.runners.get_mut(&me)?.frames;
                let first = frames.iter().rposition(|f| f.block == Block::Whole).unwrap_or(0);
                frames.drain(..first);
            }
            Op::Declare(kind, name) => {
                let value = match kind {
                    Kind::Text => Value::Text(String::new()),
                    Kind::Number => Value::Number(0.),
                    Kind::Vector => Value::Vector(Vec3::ZERO),
                };
                // The level's scripts share them (assumed), so one that is there stays.
                self.variables.entry(name.to_ascii_lowercase()).or_insert(value);
            }
            Op::Free(name) => {
                self.variables.remove(&name.to_ascii_lowercase());
            }
            Op::Set(key, value) => {
                let value = self.value(host, me, value)?;
                match self.variables.get_mut(&key.to_ascii_lowercase()) {
                    Some(variable) => match variable {
                        Value::Number(number) => {
                            let text = value.text();
                            let more = text.strip_prefix('+').and_then(|n| n.trim().parse::<f32>().ok());
                            *number = more.map_or(value.number(), |n| *number + n);
                        }
                        Value::Text(text) => *text = value.text(),
                        Value::Vector(vector) => *vector = value.vector().unwrap_or(*vector),
                    },
                    None => act = Some(Act::Set { key: full_name(key), value }),
                }
            }
            Op::Sound(channel, path) => act = Some(Act::Sound { channel: channel.clone(), path: self.value(host, me, path)?.text() }),
            Op::Move { to, angles, time } => {
                let Some(to) = self.value(host, me, to)?.vector() else {
                    host.wrong(me, format!("{name} moves to no place"));
                    return None;
                };
                let angles = match angles {
                    Some(angles) => self.value(host, me, angles)?.vector(),
                    None => None,
                };
                act = Some(Act::Move { to, angles, time: self.value(host, me, time)?.number() / 1000. });
            }
            Op::Rotate(angles, time) => act = Some(Act::Rotate { angles: self.value(host, me, angles)?.vector()?, time: self.value(host, me, time)?.number() / 1000. }),
            Op::Print(text) => act = Some(Act::Print(self.value(host, me, text)?.text())),
            Op::Use(what) => act = Some(Act::Use(self.value(host, me, what)?.text())),
            Op::Kill(what) => act = Some(Act::Kill(self.value(host, me, what)?.text())),
            Op::Remove(what) => {
                let what = self.value(host, me, what)?.text();
                let gone = host.find(&what, me).filter(|&gone| gone != me);
                act = Some(Act::Remove(what));
                if let Some(gone) = gone {
                    self.stop(gone);
                }
            }
            Op::Camera(shot, words) => {
                let words = words.iter().map(|w| self.value(host, me, w)).collect::<Option<Vec<_>>>()?;
                act = Some(Act::Camera(*shot, words));
            }
            Op::Play(kind, path) => act = Some(Act::Play { kind: kind.clone(), path: self.value(host, me, path)?.text() }),
        }
        if let Some(act) = act {
            let (until, begun) = (host.act(me, act), host.begun());
            if let Some(task) = within.and_then(|t| self.runners.get_mut(&me)?.tasks.get_mut(&t)) {
                task.until = task.until.max(until);
                task.pending.extend(begun);
            }
        }
        None
    }

    fn push(&mut self, host: &mut dyn Host, me: usize, frame: Frame) {
        let frames = &mut self.runners.entry(me).or_default().frames;
        if frames.len() < DEEPEST {
            frames.push(frame);
        } else {
            host.wrong(me, format!("{} calls itself without end", frame.script));
        }
    }
}

/// The one name a key is known by. Scripts may leave `SET_` off, and shorten a few further.
pub fn full_name(key: &str) -> String {
    let key = key.to_ascii_uppercase();
    if key.starts_with("SET_") {
        return key;
    }
    let name = match key.as_str() {
        "BSTATE" | "BEHAVIORSTATE" => "BEHAVIOR_STATE",
        "DEFAULTBSTATE" => "DEFAULT_BSTATE",
        "TEMPBEHAVIOR" => "TEMP_BSTATE",
        "DESIREDYAW" => "DYAW",
        "DESIREDPITCH" => "DPITCH",
        "CAMERAGROUP" => "CAMERA_GROUP",
        "PLAYERWIDTH" => "PLAYER_WIDTH",
        "PLAYERTEAM" => "PLAYER_TEAM",
        "ENEMYTEAM" => "ENEMY_TEAM",
        "COPYORIGIN" => "COPY_ORIGIN",
        "LOOKTARGET" => "LOOK_TARGET",
        name => name,
    };
    format!("SET_{name}")
}

#[cfg(test)]
mod tests {
    use super::super::ibi::made::*;
    use super::*;

    /// A level of names: entity 1 is `kenn`, 2 `door`. A sound takes 2 s, a move its time.
    #[derive(Default)]
    struct Level {
        now: f32,
        scripts: BTreeMap<String, Rc<Script>>,
        log: Vec<String>,
        wrong: Vec<String>,
        /// Commands traced, but for those of a script known to run on.
        traced: usize,
    }
    impl Host for Level {
        fn now(&self) -> f32 {
            self.now
        }
        fn script(&mut self, name: &str) -> Option<Rc<Script>> {
            self.scripts.get(name).cloned()
        }
        fn find(&mut self, name: &str, _: usize) -> Option<usize> {
            ["kenn", "door"].iter().position(|n| *n == name).map(|n| n + 1)
        }
        fn tag(&mut self, name: &str, angles: bool) -> Option<Vec3> {
            (name == "spot").then(|| if angles { Vec3::Y } else { Vec3::X })
        }
        fn get(&mut self, _: usize, name: &str) -> Option<Value> {
            (name == "SET_PARM1").then(|| Value::Text("5".into()))
        }
        fn random(&mut self) -> f32 {
            0.5
        }
        fn act(&mut self, me: usize, act: Act) -> f32 {
            let (what, time) = match act {
                Act::Sound { path, .. } => (path, 2.),
                Act::Move { to, time, .. } => (format!("to {}", to.x), time),
                Act::Set { key, value } => (format!("{key}={}", value.text()), 0.),
                Act::Print(text) | Act::Use(text) => (text, 0.),
                other => (format!("{other:?}"), 0.),
            };
            self.log.push(format!("{me} {what} {:.1}", self.now));
            self.now + time
        }
        fn wrong(&mut self, _: usize, what: String) {
            self.wrong.push(what);
        }
        fn trace(&mut self, _: usize, _: &Op, on: bool) {
            self.traced += usize::from(!on);
        }
    }

    fn level(scripts: &[(&str, &[super::super::ibi::made::Block])]) -> Level {
        let scripts = scripts.iter().map(|(name, blocks)| (name.to_string(), Rc::new(Script::read(&bytes(blocks)).unwrap()))).collect();
        Level { scripts, ..Level::default() }
    }
    fn go(machine: &mut Machine, level: &mut Level, seconds: f32) {
        for _ in 0..(seconds * 10.).round() as usize {
            machine.step(level);
            level.now += 0.1;
        }
    }
    /// What entity 0 does with a script, and what each in turn does with it.
    fn run(blocks: &[super::super::ibi::made::Block], seconds: f32) -> Level {
        let mut level = level(&[("a", blocks)]);
        let mut machine = Machine::default();
        assert!(machine.start(&mut level, 0, "a"));
        go(&mut machine, &mut level, seconds);
        level
    }
    /// Scripts name many keys without their `SET_`.
    #[test]
    fn a_key_has_one_name_however_a_script_writes_it() {
        for (short, full) in [("navgoal", "SET_NAVGOAL"), ("bState", "SET_BEHAVIOR_STATE"), ("desiredYaw", "SET_DYAW"), ("set_health", "SET_HEALTH"), ("anim_both", "SET_ANIM_BOTH")] {
            assert_eq!(full_name(short), full);
        }
        let level = run(&[say(26, &["navgoal", "there"])], 0.5);
        assert!(level.log[0].contains("SET_NAVGOAL"), "{:?}", level.log);
    }
    fn print(what: &str) -> super::super::ibi::made::Block {
        say(29, &[what])
    }

    /// TC-2 (R-EF-004.C2): commands run in order, a wait holds up those after it.
    #[test]
    fn a_wait_holds_up_what_follows() {
        let level = run(&[print("one"), wait(950.), print("two")], 3.);
        assert_eq!(level.log, ["0 one 0.0", "0 two 1.0"]);
    }

    /// TC-2: a task runs when it is done, and waiting for it is waiting for all it began.
    #[test]
    fn waiting_for_a_task_waits_for_what_it_began() {
        let level = run(&[say(41, &["Talk"]), say(20, &["CHAN_VOICE", "hello"]), end(), say(42, &["talk"]), print("meanwhile"), say(23, &["Talk"]), print("after")], 4.);
        assert_eq!(level.log.len(), 3);
        assert_eq!(level.log[..2], ["0 hello 0.0", "0 meanwhile 0.0"]);
        assert!(level.log[2].starts_with("0 after 2."), "{:?}", level.log);
    }

    /// TC-2: a signal sent before anyone waits for it is kept, and ends one wait.
    #[test]
    fn a_signal_is_kept_until_it_is_waited_for() {
        let level = run(&[say(46, &["Go"]), wait(300.), say(47, &["go"]), print("once"), say(47, &["go"]), print("twice")], 3.);
        assert_eq!(level.log.len(), 1);
    }

    /// TC-2: a block for another is run by it, while the one who gave it goes on.
    #[test]
    fn another_runs_its_block_on_its_own() {
        let level = run(&[affect("kenn", 56.), wait(500.), print("kenn"), end(), print("me"), affect("nobody", 56.), print("lost"), end(), print("on")], 2.);
        assert_eq!(level.log[..2], ["0 me 0.0", "0 on 0.0"]);
        assert!(level.log[2].starts_with("1 kenn 0.5") && level.log.len() == 3, "{:?}", level.log);
        assert_eq!(level.wrong.len(), 1);
    }

    /// TC-2: a flushing block drops what the other was doing; an inserted one comes before it.
    #[test]
    fn a_block_replaces_or_comes_before_what_was_being_done() {
        for (how, expected) in [(56., vec!["new"]), (55., vec!["new", "old"])] {
            let level = run(&[affect("kenn", 56.), wait(500.), print("old"), end(), wait(200.), affect("kenn", how), print("new"), end()], 2.);
            let said: Vec<&str> = level.log.iter().filter_map(|l| l.split(' ').nth(1)).collect();
            assert_eq!(said, expected);
        }
    }

    /// TC-2: loops, conditions and the scripts' own variables.
    #[test]
    fn loops_count_and_conditions_choose() {
        let count = || vec![word(36), number(6.), text("n")];
        let level = run(
            &[
                (43, vec![number(6.), text("n")]),
                (27, vec![number(3.)]),
                (26, vec![text("N"), text("+1")]),
                end(),
                (29, count()),
                (38, [count(), vec![word(15), number(5.)]].concat()),
                print("more"),
                end(),
                (39, vec![]),
                print("less"),
                end(),
                (38, vec![word(36), number(6.), text("SET_PARM1"), word(17), number(5.)]),
                print("five"),
                end(),
                (39, vec![]),
                print("other"),
                end(),
                (38, vec![text("five"), word(16), number(5.)]),
                print("nonsense"),
                end(),
            ],
            1.,
        );
        assert_eq!(level.log, ["0 3 0.0", "0 less 0.0", "0 five 0.0"]);
        assert_eq!(level.wrong.len(), 1);
    }

    /// TC-2: a loop without end or pause doesn't stop the game, nor do the others wait for it.
    #[test]
    fn an_endless_loop_leaves_the_others_their_turn() {
        let level = run(&[affect("kenn", 56.), wait(100.), print("kenn"), end(), (27, vec![number(-1.)]), say(46, &["x"]), end()], 1.);
        assert_eq!(level.log.len(), 1);
        assert!(!level.wrong.is_empty());
        assert!(level.traced < 2 * AT_ONCE, "it is logged running on once: {}", level.traced);
        // One that pauses is logged round after round.
        assert_eq!(run(&[(27, vec![number(-1.)]), wait(100.), end()], 1.).traced, 1 + 10);
        run(&[(27, vec![number(-1.)]), end()], 1.);
    }

    /// TC-2: a script runs another as part of itself, but not itself for ever.
    #[test]
    fn a_script_runs_another_in_its_place() {
        let mut level = level(&[("a", &[say(32, &["b"]), print("a")]), ("b", &[wait(200.), print("b")]), ("c", &[say(32, &["c"])])]);
        let mut machine = Machine::default();
        machine.start(&mut level, 0, "a");
        machine.start(&mut level, 5, "c");
        assert!(!machine.start(&mut level, 0, "absent"));
        go(&mut machine, &mut level, 1.);
        assert_eq!(level.log.len(), 2);
        assert!(level.log[0].starts_with("0 b") && level.log[1].starts_with("0 a"));
        assert_eq!(machine.running(), 0);
    }

    /// TC-2: places come from the map's tags, and times are in milliseconds.
    #[test]
    fn a_move_goes_to_a_tag_and_takes_its_time() {
        let level = run(&[say(41, &["m"]), (21, vec![word(49), text("spot"), number(54.), number(700.)]), end(), say(42, &["m"]), say(23, &["m"]), print("there")], 2.);
        assert_eq!(level.log[0], "0 to 1 0.0");
        assert!(level.log[1].starts_with("0 there 0."));
    }

    /// TC-2: put away in the middle of a script and taken out again, it goes on as it would have.
    #[test]
    fn a_saved_machine_goes_on_where_it_was() {
        let script: &[super::super::ibi::made::Block] = &[
            say(41, &["t"]),
            say(20, &["CHAN_VOICE", "long"]),
            end(),
            affect("kenn", 56.),
            (27, vec![number(4.)]),
            wait(700.),
            print("round"),
            end(),
            say(46, &["done"]),
            end(),
            say(42, &["t"]),
            say(23, &["t"]),
            print("spoken"),
            say(47, &["done"]),
            print("end"),
        ];
        let whole = run(script, 6.);
        assert_eq!(whole.log.len(), 7);
        for tenths in [3, 12, 25, 29] {
            let mut level = level(&[("a", script)]);
            let mut machine = Machine::default();
            machine.start(&mut level, 0, "a");
            go(&mut machine, &mut level, tenths as f32 / 10.);
            let kept = serde_json::to_string(&machine).unwrap();
            let mut back: Machine = serde_json::from_str(&kept).unwrap();
            assert_eq!(back, machine);
            go(&mut back, &mut level, 6. - tenths as f32 / 10.);
            assert_eq!(level.log, whole.log);
        }
    }
}
