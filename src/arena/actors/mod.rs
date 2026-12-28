//! Characters and animated props in play: what each is doing, posed and skinned each frame.
pub mod cin;
pub mod fsm;
pub mod nav;
pub mod rig;
use crate::assets::Assets;
use crate::skeletal::{Animation, Transform};
use macroquad::prelude::*;
use rig::{ClipEvent, Rig, When};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

/// Where the renderer finds a surface's vertices, in the character's own space.
pub struct LiveSurface {
    pub positions: Vec<Vec3>,
    /// The light on each vertex; empty for one lit evenly.
    pub colors: Vec<[u8; 4]>,
    pub min: Vec3,
    pub max: Vec3,
}
pub type LiveHandle = Rc<RefCell<LiveSurface>>;

/// Seconds to blend between clips when the definition doesn't say.
const CROSSFADE: f32 = 0.2;
/// How fast a facial shape reaches what is asked of it, per second.
const MORPH_RATE: f32 = 14.;
/// Lip-sync files hold one row for each twentieth of a second.
const LIP_RATE: f32 = 20.;
/// Degrees a second a character turns to face where it's going.
const TURN_RATE: f32 = 360.;

pub struct Track {
    pub name: String,
    pub animation: Rc<Animation>,
    pub events: Vec<ClipEvent>,
    pub time: f32,
    pub looping: bool,
    started: bool,
    pub finished: bool,
    /// When `done` counts its time through from.
    since: f32,
    /// Stopped where it is, letting none of its events go.
    held: bool,
}

impl Track {
    fn new(rig: &Rig, name: &str, animation: Rc<Animation>, looping: bool) -> Self {
        let key = name.to_ascii_lowercase();
        Self {
            events: rig.clips.get(&key).map(|c| c.events.clone()).unwrap_or_default(),
            name: key,
            animation,
            time: 0.,
            looping,
            started: false,
            finished: false,
            since: 0.,
            held: false,
        }
    }
    /// Move on by `dt`, handing back the events it passed. A clip's first frame counts as passed
    /// when it starts, so an event on frame 0 goes off once for each play.
    pub fn advance(&mut self, dt: f32, out: &mut Vec<ClipEvent>) {
        if self.held {
            return;
        }
        let frame_time = self.animation.frame_time;
        let frames = self.animation.frames.len() as f32;
        let before = self.time / frame_time;
        let first = !self.started;
        self.started = true;
        if !self.finished {
            self.time += dt;
        }
        let duration = self.animation.duration();
        if !self.looping && self.time >= duration {
            self.time = duration;
        }
        let after = self.time / frame_time;
        for event in &self.events {
            let fire = match event.when {
                // A looping clip starts again each cycle, and so does what's on its first frame.
                When::First => {
                    first || (self.looping && (after / frames).floor() > (before / frames).floor())
                }
                When::Entry => first,
                When::Every => after.floor() > before.floor() || first,
                When::Last if self.looping => (after / frames).floor() > (before / frames).floor(),
                When::Last => !self.finished && after >= frames && !first,
                When::Exit => false,
                When::Frame(n) => {
                    // A frame past the clip's end goes off as it ends: the tricorder's `raise`
                    // has ten frames and opens with a sound on frame 13.
                    let n = (n as f32).min(frames);
                    (first && n == 0.) || {
                        // A looping clip passes its frames again on every cycle.
                        let cycle = |t: f32| if self.looping { (t / frames).floor() } else { 0. };
                        let at = |t: f32| if self.looping { t.rem_euclid(frames) } else { t };
                        if cycle(after) > cycle(before) {
                            n > at(before) || n <= at(after)
                        } else {
                            n > at(before) && n <= at(after)
                        }
                    }
                }
            };
            if fire {
                out.push(event.clone());
            }
        }
        if !self.looping && self.time >= duration {
            self.finished = true;
        }
    }
    /// Keep on with this clip, round again, rather than start it afresh: a clip that hands on to
    /// itself as it ends (`last anim fire_idle`) loops without being left, so nothing of its
    /// `exit` goes off and what it started at its entry keeps going.
    pub fn repeat(&mut self) {
        self.looping = true;
        if self.finished || self.time >= self.animation.duration() {
            self.time = 0.;
            self.since = 0.;
            self.finished = false;
        }
    }
    /// Asked for again while it goes round: it carries on, and is `done` after one more time
    /// through.
    pub fn renew(&mut self) {
        if self.looping {
            self.since = self.time;
        }
    }
    pub fn pose(&self) -> Vec<Transform> {
        self.animation.sample(self.time, self.looping)
    }
    /// True once it has played through at least once.
    pub fn done(&self) -> bool {
        self.finished || self.time - self.since >= self.animation.duration()
    }
}

/// Where a ray meets a triangle, from either side.
fn ray_triangle(from: Vec3, direction: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let across = direction.cross(ac);
    let det = ab.dot(across);
    if det.abs() < 1e-8 {
        return None;
    }
    let to = from - a;
    let u = to.dot(across) / det;
    let turned = to.cross(ab);
    let v = direction.dot(turned) / det;
    let t = ac.dot(turned) / det;
    (u >= 0. && v >= 0. && u + v <= 1. && t >= 0.).then_some(t)
}

/// A `.lip` file: which mouth, brow and face shapes each row of a spoken line asks for.
#[derive(Default)]
pub struct Lip {
    pub rows: Vec<Vec<String>>,
    next: usize,
    time: f32,
}

pub fn parse_lip(text: &str) -> Lip {
    let mut rows = Vec::new();
    for line in text.lines().skip(1) {
        let mut words = line.split_whitespace();
        if words.next().and_then(|w| w.parse::<u32>().ok()).is_none() {
            continue;
        }
        rows.push(words.map(str::to_ascii_lowercase).collect());
    }
    Lip { rows, next: 0, time: 0. }
}

/// The lines of a `.dlg`: sound file to the words said, under the same name as played.
pub fn parse_dialogue(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut parts = line.trim().splitn(2, char::is_whitespace);
        let (Some(_), Some(rest)) = (parts.next(), parts.next()) else { continue };
        let rest = rest.trim_start();
        let Some((file, words)) = rest.split_once(char::is_whitespace) else { continue };
        if file.contains('/') && file.contains('.') {
            let path = crate::arena::script::world::sound_path(file);
            out.push((path, words.trim().to_owned()));
        }
    }
    out
}

fn pinned_morph() -> &'static Option<Vec<(String, f32)>> {
    static PIN: std::sync::OnceLock<Option<Vec<(String, f32)>>> = std::sync::OnceLock::new();
    PIN.get_or_init(|| {
        let text = std::env::var("ARENAVM_MORPH").ok()?;
        let words: Vec<&str> = text.split_whitespace().collect();
        Some(words.chunks(2).map(|c| (c[0].to_ascii_lowercase(), c.get(1).and_then(|w| w.parse().ok()).unwrap_or(1.))).collect())
    })
}

/// Somewhere to walk to, over a list of points.
pub struct Walk {
    pub path: VecDeque<Vec3>,
    pub clip: String,
    /// Clip to go back to on arrival.
    pub after: Option<String>,
    /// Careful walkers check for walls; a scripted walk is trusted to be clear.
    pub careful: bool,
    /// Turned to its enemy rather than the way it goes, while it has one.
    pub faces_enemy: bool,
    pub stalled: f32,
    pub failed: bool,
}

/// A node the player kept a character off: it stopped short of it, and goes the rest of the way
/// once it can (`acting::go_on`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Short {
    /// The node, and the clip it was walking there in.
    pub end: Vec3,
    pub clip: String,
    /// Where it stands; moved from there by anything else, it stays where that put it.
    pub at: Vec3,
    /// While it goes the rest of the way, how it stood before, to stand so again.
    pub facing: Option<f32>,
}

/// `damagemodifier ( kind , value , multiplier [, chance , minpain , maxpain] )`: harm that matches
/// is multiplied; past the chance (1 unless given) it does none (gamex86.dll event `0x104d8a40`,
/// the kinds' own functions `0x101bbb58` to `0x101bc0c8`). The two for pain are not used here.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DamageModifier {
    /// `actortype`, `targetname`, `damagetype`, `name`, `tikiname` or `group`.
    pub kind: String,
    pub value: String,
    pub multiplier: f32,
    pub chance: f32,
}

impl DamageModifier {
    pub fn read(args: &[String]) -> Option<Self> {
        let [kind, value, rest @ ..] = args else { return None };
        let number = |i: usize| rest.get(i).and_then(|a| a.trim().parse::<f32>().ok());
        Some(Self { kind: kind.to_ascii_lowercase(), value: value.to_ascii_lowercase(), multiplier: number(0)?, chance: number(1).unwrap_or(1.) })
    }
}

/// Which way a clip carries a body that walks no route.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drift {
    /// The way the clip itself travels, turned as the body faces.
    Clip,
    /// This heading in the world, at the clip's speed.
    Heading(f32),
}

pub struct Actor {
    /// Died with no death thread of its own, and none named since: one named now is still run.
    pub unheard_death: bool,
    pub rig: Rc<Rig>,
    /// What the running game calls the animations asked of it.
    pub clips: &'static crate::games::Clips,
    pub scale: f32,
    pub live: Vec<LiveHandle>,
    pub body: Option<Track>,
    fading: Option<(Track, f32, f32)>,
    pub torso: Option<Track>,
    pub walk: Option<Walk>,
    pub short: Option<Short>,
    /// Moved by its clip with no route to walk, as a dodge is.
    pub drift: Option<Drift>,
    pub turn: Option<f32>,
    /// A behaviour's own turn speed, in the game's units (`RotateToEntity`, `Watch`,
    /// `WatchEntity`), while it runs; `None` is the usual rate. See `turn_rate_for`.
    pub turn_speed: Option<f32>,
    pub head_target: Option<usize>,
    head: (f32, f32),
    pub facing: f32,
    /// What the face is asked to do, and what it shows now.
    targets: BTreeMap<String, f32>,
    weights: BTreeMap<String, f32>,
    pub lip: Option<Lip>,
    mouth: Option<String>,
    /// Shapes the spoken line's expressions set, cleared by its `MORPH_Base` or its end, and
    /// whether a whole expression (not only lids or brows) set each.
    lip_shapes: Vec<(String, bool)>,
    next_blink: f32,
    blink: f32,
    /// World pose of every bone, from the last time it was skinned, in the character's space.
    pub global: Vec<Transform>,
    deltas: Vec<Vec<Vec3>>,
    pub ai: bool,
    pub health: f32,
    pub max_health: f32,
    /// `maxbosshealth`: the health that fills its bar on the screen (`updatebosshealth`).
    pub boss_health: f32,
    /// `immortal`: hurt like anyone, but never below 1 health (gamex86.dll `0x102f04d9`).
    pub immortal: bool,
    /// `nodamage`, `god`: nothing harms it.
    pub invulnerable: bool,
    /// `havething`: the numbered things it has, for `HAS_THING`.
    pub things: std::collections::BTreeSet<i32>,
    /// The player can push it aside by walking into it (`pushable`); on unless a script says not.
    pub pushable: bool,
    pub actor_type: String,
    /// The name its definition gives its kind (`name "AttrexianM4Pistol"`): characters with the
    /// same one are told when one of them dies (`notifyothersatdeath`).
    pub type_name: String,
    /// Named flags (`setactorflag`, `setturretmode`, `disable`, `cripple`, `in_alcove`,
    /// `notifyothersatdeath`, `flags +notarget`), by the game's own flag names. See [`FLAG_ALIASES`].
    pub flags: BTreeSet<String>,
    /// How far away someone aiming at it puts it in their cone of fire
    /// (`setcheckconeoffiredistance`; the game's default is 128).
    pub cone_distance: f32,
    /// `damagemodifier`: whose harm, or what kind, counts for more or less.
    pub modifiers: Vec<DamageModifier>,
    /// `armor "ShieldArmor"`.
    pub guard: Option<Guard>,
    /// How tall its definition makes the box it moves about in (`setsize`), if it says.
    pub height: Option<f32>,
    pub statemap: String,
    pub tendencies: BTreeMap<String, f32>,
    pub weapons: Vec<String>,
    pub weapon: String,
    pub hold: Option<String>,
    pub brain: Option<Box<crate::arena::script::brain::Brain>>,
    /// A script gave it a clip to play: its own machine waits until then.
    pub scripted_until: f32,
    /// The carried weapon's entity.
    pub carried: Option<usize>,
    pub carried_name: String,
    /// Models fixed to its bones.
    pub attached: Vec<Attached>,
    /// When its weapon has finished its last shot and can fire again, and how many it has fired.
    pub weapon_ready: f32,
    pub shots: u32,
    /// The clip a streaming weapon was set firing in: it fires on until that ends.
    pub stream: Option<String>,
    /// Its aim's spread now, for weapons whose spread narrows shot by shot.
    pub spread_now: Option<f32>,
    /// Set going by a push trigger: its velocity, until it lands or hits something. Not saved.
    pub thrown: Option<Vec3>,
    /// Events of clips that were left, handed back with the next ones.
    pending: Vec<ClipEvent>,
    /// A sound a clip's `loopsound` keeps going, with that clip's name: it lasts while the clip
    /// does.
    pub clip_loop: Option<(String, String)>,
}

/// How close an aimer must be to put a character in its cone of fire, unless the character's
/// definition says otherwise (`DefaultStrategos`, gamex86.dll `0x102d7f20`).
pub const CONE_DISTANCE: f32 = 128.;

/// Commands that set one named flag, and the flag they set (gamex86.dll's actor flag names, table
/// at `0x103b17e0`). With no argument they set it; `0` clears it.
pub const FLAG_ALIASES: &[(&str, &str)] = &[
    ("notifyothersatdeath", "notifyothersatdeath"),
    ("setturretmode", "turretmode"),
    ("disable", "disabled"),
    ("cripple", "crippled"),
    ("in_alcove", "inalcove"),
    ("immortal", "immortal"),
    ("fly", "fly"),
];

/// Shield armour (`armor "ShieldArmor"`): while some is left it takes a hit's whole harm on
/// itself; the hit that uses it up goes through (gamex86.dll `0x10125c60`).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Guard {
    pub amount: f32,
    /// Raised (`setmyarmorstatus`).
    pub up: bool,
    /// How much of a stopped hit still harms (`setmyarmormultiplier`).
    pub multiplier: f32,
    /// The bearings, from the way it faces, that it covers (`usearmordirection`); all if none.
    pub cover: Option<(f32, f32)>,
    /// Kinds of harm it doesn't stop (`noprotection`).
    pub open_to: Vec<String>,
}

impl Guard {
    fn read(server: &[(String, Vec<String>)], shield: Option<&str>) -> Option<Self> {
        let is = |a: Option<&String>, word: &str| a.is_some_and(|a| a.eq_ignore_ascii_case(word));
        server.iter().find(|(c, a)| c == "armor" && shield.is_some_and(|shield| is(a.first(), shield)))?;
        let mut guard = Self { amount: 0., up: true, multiplier: 0., cover: None, open_to: vec!["suicide".into()] };
        for (_, args) in server.iter().filter(|(c, _)| c == "armorcommand") {
            let number = |i: usize| args.get(i).and_then(|a| a.parse::<f32>().ok());
            if is(args.first(), "noprotection") {
                guard.open_to.extend(args.get(1).map(|a| a.to_ascii_lowercase()));
            } else if is(args.first(), "usearmordirection") {
                guard.cover = number(1).zip(number(2));
            }
        }
        Some(guard)
    }
    /// What gets through of a hit from `bearing` degrees off the way it faces, and whether it was
    /// stopped.
    pub fn take(&mut self, amount: f32, means: &str, bearing: f32) -> (f32, bool) {
        if !self.up || amount <= 0. || self.amount <= 0. || self.open_to.iter().any(|m| m.eq_ignore_ascii_case(means)) {
            return (amount, false);
        }
        if self.cover.is_some_and(|(lo, hi)| bearing < lo || bearing > hi) {
            return (amount, false);
        }
        self.amount = (self.amount - amount).max(0.);
        if self.amount <= 0. {
            (amount, false)
        } else {
            (amount * self.multiplier, true)
        }
    }
}

/// A model fixed to one of a character's bones: a shield on an arm, an eyepiece, a glass.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Attached {
    pub model: String,
    pub bone: String,
    pub scale: f32,
    pub offset: Vec3,
    /// Pitch, yaw and roll, in degrees.
    pub turn: Vec3,
    /// The clip it plays, over and over if it is an `idle` one.
    pub clip: String,
    /// The entity that shows it, and the clip that entity was last told to play.
    #[serde(skip)]
    pub ent: Option<usize>,
    #[serde(skip)]
    pub playing: String,
}

impl Attached {
    /// `attachmodel model bone [scale targetname detach_at_death removetime fadeintime
    /// fadeoutdelay fadetime offset angles]` (gamex86.dll `0x104d9680`). The times and the
    /// detaching aren't acted on; the data hardly uses them.
    fn read(args: &[String]) -> Option<Self> {
        let [model, bone, rest @ ..] = args else { return None };
        let vector = |i: usize| {
            let n = rest.get(i).map(|v| v.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>()).unwrap_or_default();
            if let [x, y, z] = n[..] { vec3(x, y, z) } else { Vec3::ZERO }
        };
        Some(Self {
            model: model.clone(),
            bone: bone.to_ascii_lowercase(),
            scale: rest.first().and_then(|s| s.trim().parse().ok()).filter(|s| *s > 0.).unwrap_or(1.),
            offset: vector(7),
            turn: vector(8),
            clip: "idle".into(),
            ..Self::default()
        })
    }
}

/// The top of the box a definition gives its character: `setsize "-18 -18 0" "18 18 48"`.
fn height(server: &[(String, Vec<String>)]) -> Option<f32> {
    let (_, args) = server.iter().rev().find(|(command, _)| command == "setsize")?;
    crate::bsp::vector(args.get(1)?).map(|top| top.z).filter(|z| *z > 0.)
}

impl Actor {
    /// A command that sets or clears named flags, or changes the models attached to it. False if
    /// `name` isn't one.
    pub fn flag_command(&mut self, name: &str, args: &[String]) -> bool {
        let on = |a: Option<&String>| a.is_none_or(|v| v.trim().parse::<f32>().map_or(true, |n| n != 0.) && !v.trim().eq_ignore_ascii_case("false"));
        let name = name.to_ascii_lowercase();
        if name == "setactorflag" {
            let Some(flag) = args.first() else { return true };
            self.set_flag(&flag.to_ascii_lowercase(), on(args.get(1)));
        } else if name == "flags" {
            // `+notarget`, `-god`...: the entity flags, kept with the actor's own.
            for arg in args {
                let arg = arg.trim().to_ascii_lowercase();
                if let Some(flag) = arg.strip_prefix('+') {
                    self.set_flag(flag, true);
                } else if let Some(flag) = arg.strip_prefix('-') {
                    self.set_flag(flag, false);
                }
            }
        } else if name == "attachmodel" {
            self.attached.extend(Attached::read(args));
        } else if name == "removeattachedmodel" {
            // Its entity goes when `acting` finds nothing uses it.
            self.attached.retain(|a| !args.first().is_some_and(|bone| a.bone.eq_ignore_ascii_case(bone)));
            // The game takes off whatever rides that bone (gamex86.dll `0x101d7900`), so this is how
            // scenes take the gun from a hand. With a third word only that model goes.
            if args.first().is_some_and(|bone| self.clips.hand.is_some_and(|hand| bone.eq_ignore_ascii_case(hand))) && args.len() < 3 {
                self.weapon = "none".into();
            }
        } else if name == "attachanim" {
            let [clip, bone, ..] = args else { return true };
            for attached in self.attached.iter_mut().filter(|a| a.bone.eq_ignore_ascii_case(bone)) {
                attached.clip = clip.to_ascii_lowercase();
            }
        } else if name == "damagemodifier" {
            self.modifiers.extend(DamageModifier::read(args));
        } else if matches!(name.as_str(), "addtomyarmor" | "setmyarmoramount" | "setmyarmorstatus" | "setmyarmormultiplier") {
            // Means nothing to one with no such armour.
            let Some(guard) = &mut self.guard else { return true };
            let number = args.first().and_then(|a| a.trim().parse::<f32>().ok()).unwrap_or(0.);
            match name.as_str() {
                "addtomyarmor" => guard.amount += number,
                "setmyarmoramount" => guard.amount = number,
                "setmyarmorstatus" => guard.up = on(args.first()),
                _ => guard.multiplier = number,
            }
        } else if name == "setcheckconeoffiredistance" {
            if let Some(d) = args.first().and_then(|a| a.trim().parse().ok()) {
                self.cone_distance = d;
            }
        } else if let Some((_, flag)) = FLAG_ALIASES.iter().find(|(c, _)| *c == name) {
            self.set_flag(flag, on(args.first()));
        } else {
            return false;
        }
        true
    }
    /// Set or clear a named flag; those ArenaVM keeps in their own fields go there too.
    pub fn set_flag(&mut self, flag: &str, on: bool) {
        match flag {
            "immortal" => self.immortal = on,
            "god" => self.invulnerable = on,
            "pushable" => self.pushable = on,
            _ => {}
        }
        if on {
            self.flags.insert(flag.to_owned());
        } else {
            self.flags.remove(flag);
        }
    }
    pub fn flag(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }
    pub fn new(rig: Rc<Rig>, scale: f32) -> Self {
        let bones = rig.skeleton.bones.len();
        let rules = crate::games::active().rules;
        Self {
            clips: rules.clips,
            scale: rig.scale * scale,
            live: Vec::new(),
            body: None,
            fading: None,
            torso: None,
            walk: None,
            short: None,
            drift: None,
            turn: None,
            turn_speed: None,
            head_target: None,
            head: (0., 0.),
            facing: 0.,
            targets: BTreeMap::new(),
            weights: BTreeMap::new(),
            lip: None,
            mouth: None,
            lip_shapes: Vec::new(),
            next_blink: 2. + macroquad::rand::gen_range(0., 4.),
            blink: 0.,
            global: vec![Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO }; bones],
            deltas: Vec::new(),
            ai: false,
            health: 100.,
            max_health: 100.,
            boss_health: 0.,
            unheard_death: false,
            immortal: false,
            invulnerable: false,
            things: Default::default(),
            pushable: true,
            actor_type: String::new(),
            type_name: rig
                .server
                .iter()
                // What it includes comes first, with the name of the kind it is made from.
                .rev()
                .find(|(c, _)| c == "name")
                .and_then(|(_, a)| a.first())
                .map(|n| n.to_ascii_lowercase())
                .unwrap_or_default(),
            flags: BTreeSet::new(),
            cone_distance: CONE_DISTANCE,
            modifiers: Vec::new(),
            guard: Guard::read(&rig.server, rules.classes.shield_armor),
            height: height(&rig.server),
            statemap: String::new(),
            tendencies: BTreeMap::new(),
            weapons: Vec::new(),
            weapon: String::new(),
            hold: None,
            brain: None,
            scripted_until: 0.,
            carried: None,
            carried_name: String::new(),
            attached: Vec::new(),
            weapon_ready: 0.,
            stream: None,
            shots: 0,
            spread_now: None,
            thrown: None,
            pending: Vec::new(),
            clip_loop: None,
            rig,
        }
    }
    /// The clip a character rests in: its own `idle`, or the nearest it has.
    pub fn rest_clip(&self) -> Option<String> {
        let clips = &self.rig.clips;
        if clips.contains_key("idle") {
            return Some("idle".into());
        }
        clips
            .keys()
            .find(|name| name.starts_with("idle"))
            .or_else(|| clips.keys().next())
            .cloned()
    }
    /// Start a clip on the whole body, blending from whatever was playing. False if it has no
    /// such clip, and then what it's doing doesn't change.
    pub fn play(&mut self, assets: &mut Assets, name: &str, looping: bool) -> bool {
        let Some((key, animation)) = self.find_clip(assets, name) else { return false };
        let blend = self.rig.clips.get(&key).and_then(|c| c.crossblend).unwrap_or(CROSSFADE);
        // It goes by the name asked for, so asking again finds it playing.
        let next = Track { name: name.to_ascii_lowercase(), ..Track::new(&self.rig, &key, animation, looping) };
        if let Some(previous) = self.body.replace(next) {
            self.pending.extend(previous.events.iter().filter(|e| e.when == When::Exit).cloned());
            self.fading = (blend > 0.).then_some((previous, 0., blend));
        }
        true
    }
    /// Stop the clip it is in where it is.
    pub fn hold_still(&mut self) {
        self.fading = None;
        if let Some(track) = &mut self.body {
            track.held = true;
        }
    }
    /// Stop its clip on one of its frames.
    pub fn hold_at(&mut self, frame: f32) {
        if let Some(track) = &mut self.body {
            let last = track.animation.frames.len().saturating_sub(1) as f32;
            track.time = frame.clamp(0., last) * track.animation.frame_time;
        }
        self.hold_still();
    }
    pub fn held(&self) -> bool {
        self.body.as_ref().is_some_and(|t| t.held)
    }
    /// The clip by this name, or failing that one of those that are the name with a number, picked
    /// at random: the lurker's machines ask for `sidestep_left`, `idle` and `pain`, and its file
    /// has only `sidestep_left2`, `idle1` and so on (derived from the files; each equally likely
    /// is assumed).
    fn find_clip(&self, assets: &mut Assets, name: &str) -> Option<(String, Rc<Animation>)> {
        let key = name.to_ascii_lowercase();
        if let Some(found) = self.rig.clip(assets, &key) {
            return Some((key, found));
        }
        if key.is_empty() || self.rig.clips.contains_key(&key) {
            return None;
        }
        let numbered = |k: &&String| k.strip_prefix(&key).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let found: Vec<_> = self.rig.clips.keys().filter(numbered).collect();
        let chosen = (!found.is_empty()).then(|| found[macroquad::rand::gen_range(0, found.len())].clone())?;
        let animation = self.rig.clip(assets, &chosen)?;
        Some((chosen, animation))
    }
    pub fn play_torso(&mut self, assets: &mut Assets, name: &str, looping: bool) -> bool {
        let Some((key, animation)) = self.find_clip(assets, name) else { return false };
        self.torso = Some(Track { name: name.to_ascii_lowercase(), ..Track::new(&self.rig, &key, animation, looping) });
        true
    }
    pub fn rest(&mut self, assets: &mut Assets) {
        let clip = self.hold.clone().or_else(|| self.rest_clip());
        if let Some(clip) = clip {
            self.play(assets, &clip, true);
        }
    }
    /// A named shape or expression, or all of them if `name` is empty.
    pub fn morph(&mut self, name: &str, amount: Option<f32>) {
        let key = name.to_ascii_lowercase();
        if let Some(list) = self.rig.expressions.get(&key) {
            for (shape, weight) in list.clone() {
                self.targets.insert(shape, weight * amount.unwrap_or(1.));
            }
        } else if key.starts_with("morph_") {
            self.targets.insert(key, amount.unwrap_or(1.));
        }
    }
    pub fn unmorph(&mut self, name: &str) {
        if name.is_empty() {
            self.targets.clear();
            return;
        }
        let key = name.to_ascii_lowercase();
        if let Some(list) = self.rig.expressions.get(&key) {
            for (shape, _) in list.clone() {
                self.targets.remove(&shape);
            }
        } else {
            self.targets.remove(&key);
        }
    }
    pub fn speak(&mut self, lip: Option<Lip>) {
        self.clear_mouth();
        self.clear_lip_shapes(false);
        self.lip = lip;
    }
    /// The face as shown now, for `ARENAVM_TRACE_FACE`: lip row reached and every shape's weight.
    pub fn face_report(&self) -> String {
        let lip = self.lip.as_ref().map_or("-".to_owned(), |l| format!("{}/{}", l.next, l.rows.len()));
        let shapes: Vec<String> = self.weights.iter().filter(|(_, w)| **w > 0.05).map(|(k, w)| format!("{k}={w:.2}")).collect();
        let found = self.rig.morphs.iter().map(|m| m.targets.len()).sum::<usize>();
        let (lo, hi) = self.live.iter().map(|h| h.borrow()).fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), l| (lo.min(l.min.z), hi.max(l.max.z)));
        format!("mesh z {lo:.0}..{hi:.0} lip {lip} shapes in rig {found} shown {}", shapes.join(" "))
    }
    fn clear_lip_shapes(&mut self, only_whole: bool) {
        let (gone, kept) = std::mem::take(&mut self.lip_shapes).into_iter().partition(|(_, whole)| *whole || !only_whole);
        self.lip_shapes = kept;
        for (shape, _) in gone {
            self.targets.remove(&shape);
        }
    }
    fn clear_mouth(&mut self) {
        if let Some(mouth) = self.mouth.take() {
            self.targets.remove(&mouth);
        }
    }
    fn face(&mut self, dt: f32) {
        if let Some(mut lip) = self.lip.take() {
            lip.time += dt;
            while lip.next < lip.rows.len() && lip.next as f32 / LIP_RATE <= lip.time {
                for word in lip.rows[lip.next].clone() {
                    match word.as_str() {
                        "morph_mouth_base" => self.clear_mouth(),
                        "morph_eyes_base" => {
                            self.targets.retain(|k, _| !k.contains("brow") && !k.contains("lid"));
                        }
                        // The face back to rest: the mouth and what the line's expressions set.
                        "morph_base" | "exp_base" | "exp_morph_base" => {
                            self.clear_mouth();
                            self.clear_lip_shapes(false);
                        }
                        // Only one shape that moves the lips shows at a time, unlike brows and lids.
                        w if self.clips.mouth.contains(&w) => {
                            self.clear_mouth();
                            self.targets.insert(w.to_owned(), 1.);
                            self.mouth = Some(w.to_owned());
                        }
                        w => {
                            let shapes = match self.rig.expressions.get(w) {
                                Some(list) => list.iter().map(|(shape, _)| shape.clone()).collect(),
                                None if w.starts_with("morph_") => vec![w.to_owned()],
                                None => Vec::new(),
                            };
                            // A whole expression replaces the line's last one; one that only
                            // moves lids or brows goes on top of it.
                            let whole = shapes.iter().any(|k| !k.contains("lid") && !k.contains("brow"));
                            if whole {
                                self.clear_lip_shapes(true);
                            }
                            self.morph(w, None);
                            self.lip_shapes.extend(shapes.into_iter().map(|k| (k, whole)));
                        }
                    }
                }
                lip.next += 1;
            }
            if lip.next >= lip.rows.len() {
                self.clear_mouth();
                self.clear_lip_shapes(false);
            } else {
                self.lip = Some(lip);
            }
        }
        // People blink, whatever else their face is doing.
        self.next_blink -= dt;
        if self.next_blink <= 0. {
            self.blink = 0.18;
            self.next_blink = 2. + macroquad::rand::gen_range(0., 5.);
        }
        self.blink = (self.blink - dt).max(0.);
        let blinking = self.blink > 0.;
        for &key in self.clips.blink {
            let asked = self.targets.get(key).copied().unwrap_or(0.);
            let shown = self.weights.entry(key.to_owned()).or_default();
            *shown += ((if blinking { 1f32 } else { asked }) - *shown) * (dt * 30.).min(1.);
        }
        let rate = (dt * MORPH_RATE).min(1.);
        for (key, value) in &self.targets {
            if !key.contains("lid-") {
                let shown = self.weights.entry(key.clone()).or_default();
                *shown += (*value - *shown) * rate;
            }
        }
        for (key, shown) in &mut self.weights {
            if !self.targets.contains_key(key) && !key.contains("lid-") {
                *shown -= *shown * rate;
            }
        }
        self.weights.retain(|_, v| v.abs() > 0.002);
        // ARENAVM_MORPH="<shape> <weight> ...": show only those shapes, to look at them.
        if let Some(pinned) = pinned_morph() {
            self.weights = pinned.iter().cloned().collect();
        }
    }
    /// Where each of the rig's shapes moves its vertices at full weight, in the character's
    /// space under the current pose: count moved, mean and largest move, where they sit, the
    /// mean stored offset, the mean move above and below their middle, and the bones they ride.
    pub fn shape_report(&self) -> Vec<String> {
        let rig = &self.rig;
        let mut names: Vec<&String> = rig.morphs.iter().flat_map(|m| m.targets.keys()).collect();
        names.sort();
        names.dedup();
        let mut out = Vec::new();
        for name in names {
            let (mut n, mut sum, mut big, mut at) = (0, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
            let (mut raw, mut bones, mut moves) = (Vec3::ZERO, std::collections::BTreeSet::new(), Vec::new());
            for &index in &rig.drawn {
                let Some((set, start)) = rig.surface_morphs[index] else { continue };
                let Some(rows) = rig.morphs[set].targets.get(name) else { continue };
                for (j, vertex) in rig.skeleton.surfaces[index].vertices.iter().enumerate() {
                    let Some(&id) = rig.morphs[set].vertex.get(start + j) else { continue };
                    let Some((_, delta)) = rows.iter().find(|(r, _)| *r == id) else { continue };
                    let place = |d: Vec3| -> Vec3 { vertex.weights.iter().map(|w| self.global[w.bone].point(w.offset + d) * w.amount).sum() };
                    let rest = place(Vec3::ZERO);
                    let moved = place(*delta) - rest;
                    n += 1;
                    sum += moved;
                    raw += *delta;
                    at += rest;
                    bones.extend(vertex.weights.iter().map(|w| rig.skeleton.bones[w.bone].name.clone()));
                    moves.push((rest, moved));
                    if std::env::var("ARENAVM_TRACE_SHAPES").is_ok_and(|v| v == "vertices") {
                        let (p, d) = (rest, *delta);
                        out.push(format!("vertex {name} {index} {j} {} {} {} {} {} {} {} {} {}", p.x, p.y, p.z, moved.x, moved.y, moved.z, d.x, d.y, d.z));
                    }
                    if moved.length() > big.length() {
                        big = moved;
                    }
                }
            }
            if n > 0 {
                let centre = at / n as f32;
                let half = |above: bool| {
                    let l: Vec<Vec3> = moves.iter().filter(|(p, m)| (p.z > centre.z) == above && m.length() > 0.05).map(|(_, m)| *m).collect();
                    (l.len(), l.iter().copied().sum::<Vec3>() / l.len().max(1) as f32)
                };
                out.push(format!("{name}: {n} vertices, mean move {:.2}, largest {:.2}, around {:.1}", sum / n as f32, big, centre));
                out.push(format!("  raw mean delta {:.2}; above centre {:?}, below {:?}; bones {:?}", raw / n as f32, half(true), half(false), bones));
            }
        }
        out
    }
    /// Run the clock on the clips and face, and hand back what their events asked for.
    pub fn advance(&mut self, dt: f32) -> Vec<ClipEvent> {
        let mut events = std::mem::take(&mut self.pending);
        if let Some(track) = &mut self.body {
            track.advance(dt, &mut events);
        }
        if let Some(track) = &mut self.torso {
            track.advance(dt, &mut events);
        }
        if let Some((track, age, time)) = &mut self.fading {
            let mut ignored = Vec::new();
            track.advance(dt, &mut ignored);
            *age += dt;
            if *age >= *time {
                self.fading = None;
            }
        }
        self.face(dt);
        events
    }
    fn local_pose(&self) -> Vec<Transform> {
        let bones = self.rig.skeleton.bones.len();
        let mut pose = match &self.body {
            Some(track) => track.pose(),
            None => vec![Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO }; bones],
        };
        if let Some((track, age, time)) = &self.fading {
            let t = (age / time).clamp(0., 1.);
            for (now, then) in pose.iter_mut().zip(track.pose()) {
                *now = then.blend(*now, t);
            }
        }
        if let Some(track) = &self.torso {
            for ((now, over), upper) in pose.iter_mut().zip(track.pose()).zip(&self.rig.upper) {
                if *upper {
                    *now = over;
                }
            }
        }
        pose
    }
    /// Turn the head towards a point, in the character's space, within what a neck can do.
    fn aim_head(&mut self, pose: &mut [Transform], look: Option<Vec3>, dt: f32) {
        let Some(head) = self.rig.head else { return };
        let global = self.rig.skeleton.global_pose(pose);
        let at = global[head].translation * self.scale;
        let wanted = look.map_or((0., 0.), |p| {
            let d = p - at;
            let yaw = d.y.atan2(d.x);
            let pitch = d.z.atan2(d.truncate().length());
            if yaw.abs() > 2.4 {
                (0., 0.)
            } else {
                (yaw.clamp(-1.1, 1.1), pitch.clamp(-0.5, 0.5))
            }
        });
        let rate = (dt * 6.).min(1.);
        self.head.0 += (wanted.0 - self.head.0) * rate;
        self.head.1 += (wanted.1 - self.head.1) * rate;
        if self.head.0.abs() + self.head.1.abs() < 0.001 {
            return;
        }
        let turn = Quat::from_rotation_z(self.head.0) * Quat::from_rotation_y(-self.head.1);
        let r = global[head].rotation;
        pose[head].rotation = (pose[head].rotation * (r.inverse() * turn * r)).normalize();
    }
    /// Pose every bone, then write out the vertices of what is drawn. `look` is in the
    /// character's own space.
    pub fn skin(&mut self, look: Option<Vec3>, dt: f32, draw: bool) {
        let mut pose = self.local_pose();
        self.aim_head(&mut pose, look, dt);
        self.global = self.rig.skeleton.global_pose(&pose);
        if !draw || self.live.is_empty() {
            return;
        }
        let rig = self.rig.clone();
        self.deltas.resize_with(rig.morphs.len(), Vec::new);
        for (set, morphs) in rig.morphs.iter().enumerate() {
            let deltas = &mut self.deltas[set];
            deltas.clear();
            deltas.resize(morphs.count, Vec3::ZERO);
            for (name, weight) in &self.weights {
                if let Some(rows) = morphs.targets.get(name) {
                    for (id, delta) in rows {
                        deltas[*id as usize] += *delta * *weight;
                    }
                }
            }
        }
        let offset = rig.offset * self.scale;
        for (&index, handle) in rig.drawn.iter().zip(&self.live) {
            let surface = &rig.skeleton.surfaces[index];
            let morph = rig.surface_morphs[index];
            let mut live = handle.borrow_mut();
            live.positions.resize(surface.vertices.len(), Vec3::ZERO);
            let (mut lo, mut hi) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for (j, vertex) in surface.vertices.iter().enumerate() {
                let delta = morph
                    .and_then(|(set, start)| {
                        let id = *rig.morphs[set].vertex.get(start + j)? as usize;
                        self.deltas[set].get(id).copied()
                    })
                    .unwrap_or(Vec3::ZERO);
                let p: Vec3 = vertex
                    .weights
                    .iter()
                    .map(|w| self.global[w.bone].point(w.offset + delta) * w.amount)
                    .sum();
                let p = p * self.scale + offset;
                live.positions[j] = p;
                lo = lo.min(p);
                hi = hi.max(p);
            }
            live.min = lo;
            live.max = hi;
        }
    }
    pub fn clip_length(&self, assets: &mut Assets, name: &str) -> Option<f32> {
        self.rig.clip(assets, name).map(|a| a.duration())
    }
    /// The box round what is drawn now, in the model's own space (scaled, before its turn and
    /// origin). None until it has been posed for drawing.
    pub fn drawn_bounds(&self) -> Option<(Vec3, Vec3)> {
        let (lo, hi) = self.live.iter().map(|h| h.borrow()).fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), l| (lo.min(l.min), hi.max(l.max)));
        (lo.x <= hi.x).then_some((lo, hi))
    }
    /// How far along a ray (in the model's own space, `direction` one unit long) what is drawn is
    /// met, if it is.
    pub fn drawn_hit(&self, from: Vec3, direction: Vec3) -> Option<f32> {
        let mut best = None::<f32>;
        for (&index, handle) in self.rig.drawn.iter().zip(&self.live) {
            let live = handle.borrow();
            if crate::arena::script::arsenal::ray_box(from, direction, live.min, live.max).is_none() {
                continue;
            }
            for corners in self.rig.skeleton.surfaces[index].indices.chunks_exact(3) {
                let [Some(a), Some(b), Some(c)] = [0, 1, 2].map(|i| live.positions.get(corners[i] as usize).copied()) else { continue };
                if let Some(t) = ray_triangle(from, direction, a, b, c).filter(|t| best.is_none_or(|b| *t < b)) {
                    best = Some(t);
                }
            }
        }
        best
    }
    /// The name of the bone nearest a point in the character's own space.
    pub fn nearest_bone(&self, point: Vec3) -> Option<String> {
        self.global
            .iter()
            .zip(&self.rig.skeleton.bones)
            .filter(|(_, b)| b.name.starts_with("Bip01"))
            .min_by(|a, b| {
                let d = |t: &Transform| (t.translation * self.scale).distance_squared(point);
                d(a.0).total_cmp(&d(b.0))
            })
            .map(|(_, b)| b.name.clone())
    }
    /// Where a bone is now, in the character's own space.
    pub fn bone(&self, name: &str) -> Option<Transform> {
        let at = self.rig.skeleton.bones.iter().position(|b| b.name.eq_ignore_ascii_case(name))?;
        let mut t = *self.global.get(at)?;
        t.translation *= self.scale;
        Some(t)
    }
}

/// Turn from `from` towards `to`, in degrees, by up to `step` (none if it isn't positive).
pub fn turn_towards(from: f32, to: f32, step: f32) -> f32 {
    let delta = (to - from + 180.).rem_euclid(360.) - 180.;
    let step = step.max(0.);
    from + delta.clamp(-step, step)
}
pub const fn turn_rate() -> f32 {
    TURN_RATE
}
/// The game's default turn speed (gamex86.dll movement component, `0x10117726`: 60). Its unit
/// isn't known, so a behaviour's speed turns at that share of `TURN_RATE` (assumed).
const GAME_TURN_SPEED: f32 = 60.;
/// Degrees a second for a turn speed in the game's units, or the usual rate.
pub fn turn_rate_for(speed: Option<f32>) -> f32 {
    speed.filter(|s| *s > 0.).map_or(TURN_RATE, |s| TURN_RATE * s / GAME_TURN_SPEED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skeletal::Frame;

    fn clip(frames: usize) -> Rc<Animation> {
        Rc::new(Animation {
            frames: (0..frames)
                .map(|_| Frame { pose: vec![], delta: Vec3::X, min: Vec3::ZERO, max: Vec3::ZERO })
                .collect(),
            frame_time: 0.05,
            distance: 0.,
        })
    }
    fn track(frames: usize, looping: bool, when: Vec<When>) -> Track {
        Track {
            name: "t".into(),
            animation: clip(frames),
            events: when.into_iter().map(|when| ClipEvent { when, command: "x".into(), args: vec![], block: None }).collect(),
            time: 0.,
            looping,
            started: false,
            finished: false,
            since: 0.,
            held: false,
        }
    }
    fn count(t: &mut Track, dt: f32) -> usize {
        let mut out = Vec::new();
        t.advance(dt, &mut out);
        out.len()
    }

    #[test]
    fn events_go_off_once_as_the_clip_passes_them() {
        let mut t = track(10, false, vec![When::Frame(0), When::Frame(5)]);
        assert_eq!(count(&mut t, 0.05), 1, "frame 0 on the first step");
        assert_eq!(count(&mut t, 0.1), 0);
        assert_eq!(count(&mut t, 0.1), 1, "frame 5 passed");
        assert_eq!(count(&mut t, 0.1), 0);
    }

    #[test]
    fn a_looping_clip_fires_its_events_each_cycle() {
        let mut t = track(10, true, vec![When::Frame(5)]);
        let mut fired = 0;
        for _ in 0..200 {
            fired += count(&mut t, 0.05);
        }
        assert_eq!(fired, 20, "200 frames of a ten frame loop");
    }

    #[test]
    fn a_frame_past_the_end_goes_off_as_the_clip_ends() {
        let mut t = track(10, false, vec![When::Frame(13)]);
        assert_eq!(count(&mut t, 0.3), 0);
        assert_eq!(count(&mut t, 0.3), 1, "at the end");
        assert_eq!(count(&mut t, 0.3), 0, "once");
        let mut looped = track(10, true, vec![When::Frame(36)]);
        let fired: usize = (0..45).map(|_| count(&mut looped, 0.05)).sum();
        assert_eq!(fired, 4, "once a cycle");
    }

    #[test]
    fn a_clip_that_hands_on_to_itself_keeps_going_round() {
        let mut t = track(10, false, vec![When::Frame(0), When::Frame(5), When::Entry]);
        assert_eq!(count(&mut t, 0.01), 2, "frame 0 and entry");
        assert_eq!(count(&mut t, 1.), 1, "frame 5");
        assert!(t.done());
        t.repeat();
        assert!(!t.done() && t.looping);
        let fired: usize = (0..9).map(|_| count(&mut t, 0.05)).sum();
        assert_eq!(fired, 1, "frame 5 again, but not its entry");
    }

    #[test]
    fn a_looping_clip_asked_for_again_is_done_after_another_time_through() {
        let mut t = track(10, true, vec![]);
        count(&mut t, 0.7);
        assert!(t.done());
        t.renew();
        assert!(!t.done() && t.time > 0.6, "it doesn't start over");
        count(&mut t, 0.3);
        assert!(!t.done());
        count(&mut t, 0.3);
        assert!(t.done());
    }

    #[test]
    fn a_clip_played_once_ends_and_says_so() {
        let mut t = track(4, false, vec![When::First, When::Last]);
        assert_eq!(count(&mut t, 0.01), 1, "first");
        assert!(!t.done());
        assert_eq!(count(&mut t, 1.), 1, "last");
        assert!(t.done());
        assert_eq!(count(&mut t, 1.), 0, "nothing after the end");
    }

    #[test]
    fn named_flags_come_from_every_command_that_sets_them() {
        let mut rig = Rig::fixture(&[]);
        rig.server.push(("name".into(), vec!["AttrexianM4Pistol".into()]));
        let mut actor = Actor::new(Rc::new(rig), 1.);
        assert_eq!(actor.type_name, "attrexianm4pistol", "the definition's name is its kind");
        let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(actor.flag_command("setactorflag", &words(&["inalcove", "1"])));
        assert!(actor.flag("inalcove"));
        assert!(actor.flag_command("setActorFlag", &words(&["InAlcove", "0"])));
        assert!(!actor.flag("inalcove"), "0 clears it, and names are not case-sensitive");
        assert!(actor.flag_command("notifyothersatdeath", &[]));
        actor.weapon = "rifle".into();
        actor.flag_command("removeattachedmodel", &words(&["tag_lhand"]));
        assert_eq!(actor.weapon, "rifle");
        actor.flag_command("removeattachedmodel", &words(&["tag_rhand"]));
        assert_eq!(actor.weapon, "none", "a scene takes the gun from its hand");
        assert!(actor.flag("notifyothersatdeath"), "no argument sets it");
        actor.flag_command("setturretmode", &words(&["1"]));
        actor.flag_command("disable", &words(&["1"]));
        actor.flag_command("cripple", &words(&["1"]));
        assert!(actor.flag("turretmode") && actor.flag("disabled") && actor.flag("crippled"));
        actor.flag_command("flags", &words(&["+notarget", "-blood"]));
        assert!(actor.flag("notarget"));
        actor.flag_command("flags", &words(&["-notarget"]));
        assert!(!actor.flag("notarget"));
        actor.flag_command("setactorflag", &words(&["immortal", "1"]));
        assert!(actor.immortal, "a flag ArenaVM keeps in a field reaches it");
        assert_eq!(actor.cone_distance, CONE_DISTANCE);
        actor.flag_command("setcheckconeoffiredistance", &words(&["1024"]));
        assert_eq!(actor.cone_distance, 1024.);
        assert!(!actor.flag_command("walkto", &words(&["node1"])), "other commands are not flags");
    }

    #[test]
    fn a_spoken_expression_ends_with_its_line_or_its_morph_base() {
        let mut rig = Rig::fixture(&[]);
        rig.expressions.insert("exp_laugh".into(), vec![("morph_e".into(), 1.), ("morph_m-b-p".into(), 0.35)]);
        rig.expressions.insert("exp_fear".into(), vec![("morph_brows-up".into(), 1.), ("morph_q-w".into(), 1.)]);
        rig.expressions.insert("exp_eyes_relaxed".into(), vec![("morph_lid-lshut".into(), 0.25)]);
        let mut actor = Actor::new(Rc::new(rig), 1.);
        actor.speak(Some(parse_lip("h\n0 exp_Laugh\n1 EXP_Eyes_Relaxed exp_Fear\n2\n")));
        actor.face(0.06);
        let mut shown: Vec<&String> = actor.targets.keys().collect();
        shown.sort();
        assert_eq!(shown, ["morph_brows-up", "morph_lid-lshut", "morph_q-w"], "fear replaces laugh, the lids stay");
        actor.speak(Some(parse_lip("h\n0 exp_Laugh\n1 MORPH_A-I\n2 MORPH_Base\n3 exp_Laugh\n4\n")));
        actor.face(0.06);
        assert!(actor.targets.contains_key("morph_e") && actor.targets.contains_key("morph_a-i"));
        actor.face(0.05);
        assert!(actor.targets.is_empty(), "MORPH_Base puts the face back to rest: {:?}", actor.targets);
        actor.face(0.05);
        assert!(actor.targets.contains_key("morph_e"));
        actor.face(0.1);
        assert!(actor.targets.is_empty(), "the line has ended: {:?}", actor.targets);
    }

    #[test]
    fn lip_rows_keep_their_shapes_in_lower_case() {
        let lip = parse_lip("Frame# heading\r\n0 MORPH_A-I   \r\n1 \r\n2 MORPH_C-T   exp_Serious\r\nnot a row\r\n");
        assert_eq!(lip.rows.len(), 3);
        assert_eq!(lip.rows[0], ["morph_a-i"]);
        assert!(lip.rows[1].is_empty());
        assert_eq!(lip.rows[2], ["morph_c-t", "exp_serious"]);
    }

    #[test]
    fn dialogue_files_give_words_by_sound() {
        let d = parse_dialogue("DIALOG\n70\tlocalization/sound/dialog/a/b.mp3 Hull breach on deck 15.\r\nbad\n");
        assert_eq!(d, [("sound/dialog/a/b.mp3".to_owned(), "Hull breach on deck 15.".to_owned())]);
    }

    #[test]
    fn turning_takes_the_short_way_round() {
        assert_eq!(turn_towards(350., 10., 5.), 355.);
        assert_eq!(turn_towards(10., 350., 5.), 5.);
        assert_eq!(turn_towards(0., 2., 5.), 2.);
        // A step of no time (or a broken one) turns nothing rather than panicking.
        assert_eq!(turn_towards(0., 90., -1.), 0.);
        assert_eq!(turn_towards(0., 90., f32::NAN), 0.);
    }
    #[test]
    fn a_ray_meets_a_triangle_inside_its_edges_and_ahead_only() {
        let [a, b, c] = [vec3(10., -5., 0.), vec3(10., 5., 0.), vec3(10., 0., 10.)];
        assert_eq!(ray_triangle(vec3(0., 0., 2.), Vec3::X, a, b, c), Some(10.));
        assert_eq!(ray_triangle(vec3(20., 0., 2.), -Vec3::X, a, b, c), Some(10.), "from behind too");
        assert!(ray_triangle(vec3(0., 4., 9.), Vec3::X, a, b, c).is_none(), "past its edge");
        assert!(ray_triangle(vec3(0., 0., 2.), -Vec3::X, a, b, c).is_none(), "behind the eye");
        assert!(ray_triangle(vec3(0., 0., 2.), Vec3::Y, a, b, c).is_none(), "along it");
    }
}
