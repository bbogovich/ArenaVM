//! What a weapon's, projectile's or explosion's definition plays when it goes off: the sounds and
//! effects on its clips, read from the definition's own events.
use super::world::{sound_path, Event, World};
use crate::arena::actors::rig::{sections, ClipEvent, EmitterDef, Sections, When};
use crate::arena::actors::Actor;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

pub mod debris;
pub mod beaming;
pub mod tubes;
pub mod wreck;

#[derive(Default)]
pub struct Fx {
    /// Definitions with no skeleton of their own (projectiles, explosions), by path.
    models: BTreeMap<String, Option<Rc<Sections>>>,
    /// The shader each temporary model draws with.
    shaders: BTreeMap<String, String>,
    /// What each temporary model looks like, but for sprites.
    pieces: BTreeMap<String, Option<Rc<Piece>>>,
    pub particles: Vec<Particle>,
    pub beams: Vec<Beam>,
    pub tubes: Vec<tubes::Tube>,
    emitters: Vec<Emitter>,
    glints: Vec<Glint>,
    /// The game's kinds of lens flare, once one is asked for.
    flares: Option<BTreeMap<String, Rc<super::flare::Kind>>>,
    /// Lasting effects out of the view's sight, which give nothing off until they can be seen.
    dormant: std::collections::BTreeSet<usize>,
    looked_at: f32,
    /// The last shot let go, for the effects of the clip that fired it.
    pub shot: Option<Shot>,
    pub next_flying: u64,
}

/// A shot: who fired it, from where to where, whether it hit someone, and when.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub owner: usize,
    pub from: Vec3,
    pub to: Vec3,
    pub hit: bool,
    pub time: f32,
}

/// `models/` in front of a definition's path, as the data often leaves it out.
pub fn model_path(path: &str) -> String {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    if path.starts_with("models/") {
        path
    } else {
        format!("models/{path}")
    }
}

/// A definition's sections, read once.
pub fn model(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<Sections>> {
    let path = model_path(path);
    if let Some(found) = world.fx.models.get(&path) {
        return found.clone();
    }
    let found = crate::arena::models::expand(assets, &path).ok().map(|text| Rc::new(sections(&text)));
    world.fx.models.insert(path, found.clone());
    found
}

/// The sound file a `sound` event names: a path, or an alias. An alias with no entry of its own
/// picks at random among those that add a number to it (`snd_wrist` among `snd_wrist1`..`3`).
pub fn alias(aliases: &BTreeMap<String, Vec<String>>, name: &str) -> Option<String> {
    let key = name.to_ascii_lowercase();
    let pick = |list: &[String]| (!list.is_empty()).then(|| list[macroquad::rand::gen_range(0, list.len())].clone());
    if let Some(list) = aliases.get(&key) {
        return pick(list);
    }
    let numbered = aliases
        .iter()
        .filter(|(k, _)| k.strip_prefix(key.as_str()).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())))
        .flat_map(|(_, v)| v.iter().cloned())
        .collect::<Vec<_>>();
    if let Some(found) = pick(&numbered) {
        return Some(found);
    }
    key.contains('/').then_some(key)
}

/// The sound file a `sound` or `loopsound` event names, through the model's aliases.
pub fn event_sound(aliases: &BTreeMap<String, Vec<String>>, event: &ClipEvent) -> Option<String> {
    alias(aliases, event.args.first()?).map(|path| sound_path(&path))
}

/// A `sound` or `loopsound` event at a place, with nothing to keep a loop going: it plays once.
pub fn sound_event(world: &mut World, aliases: &BTreeMap<String, Vec<String>>, event: &ClipEvent, at: Vec3) {
    if let Some(path) = event_sound(aliases, event) {
        world.events.push(Event::Sound(path, at));
    }
}

/// What an explosion's clip does besides showing: `earthquake magnitude duration [distance]`,
/// `doradiusdamage damage means radius [knockback]` and `explosionattack model [tag]`, another
/// explosion (the flash of a plasma container). An explosion's own `radiusdamage` is done only when
/// a weapon sets it off, not when a script puts it in the level (gamex86.dll `0x1035493c`).
fn blast_event(world: &mut World, event: &ClipEvent, at: Vec3, by: Option<usize>) {
    let word = |i: usize| event.args.get(i).map_or("", |w| w.trim_matches('"'));
    let number = |i: usize| word(i).parse::<f32>().unwrap_or(0.);
    match event.command.as_str() {
        "earthquake" => world.quake_at(at, number(0), number(1), number(2)),
        "doradiusdamage" => {
            let means = word(1).to_ascii_lowercase();
            world.harms.push(super::quake::Harm { at, by, damage: number(0), radius: number(2), means, flat: false });
        }
        _ => {
            let model = word(0).replace('\\', "/");
            world.bursts.push((model, at));
        }
    }
}

/// A projectile or explosion goes off at `at`: what its resting clip does as it starts.
/// `normal` is the way the surface it hit faces.
pub fn burst(world: &mut World, assets: &mut Assets, path: &str, at: Vec3, normal: Vec3) {
    burst_sized(world, assets, path, at, normal, 1.);
}

/// The same, `size` times as big.
pub fn burst_sized(world: &mut World, assets: &mut Assets, path: &str, at: Vec3, normal: Vec3, size: f32) {
    let Some(model) = model(world, assets, path) else { return };
    let Some(clip) = model.clips.get("idle").or_else(|| model.clips.values().next()) else { return };
    for event in &clip.events {
        if !matches!(event.when, When::First | When::Entry | When::Frame(0)) {
            continue;
        }
        match event.command.as_str() {
            "sound" | "loopsound" => sound_event(world, &model.aliases, event, at),
            "earthquake" | "doradiusdamage" | "explosionattack" => blast_event(world, event, at, None),
            "originspawn" => {
                let spawn = read_spawn(world, assets, &event.block.clone().unwrap_or_default());
                spawn_particles(world, &spawn, Frame { at, axes: facing_axes(normal), size }, None, false, Some(normal));
            }
            _ => {}
        }
    }
}

/// A transporter's beam on a character: its shader, drawn over the body.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TransportBeam {
    pub shader: String,
    begun: f32,
    /// How long it takes to gather, and then to clear.
    gathers: f32,
    clears: f32,
    /// At full strength from its beginning to its end.
    #[serde(default)]
    steady: bool,
}

impl TransportBeam {
    /// How strong it is at `now`: it gathers over the effect's first stage and clears over its
    /// second.
    pub fn strength(&self, now: f32) -> f32 {
        let t = now - self.begun;
        if self.steady {
            return if t < self.gathers + self.clears { 1. } else { 0. };
        }
        let up = if self.gathers > 0. { t / self.gathers } else { 1. };
        let down = if self.clears > 0. { (self.gathers + self.clears - t) / self.clears } else { 0. };
        up.min(down).clamp(0., 1.)
    }
}

/// Seconds a body takes to give way to the beam at its strongest (assumed; the game swaps them at
/// once).
const BODY_SWAP: f32 = 0.1;

/// `displayeffect what kind`: a transporter or a fade, as the gameplay database's object of the two
/// names together gives it (gamex86.dll `0x101e25a4`); some data gives both in one word, with a
/// hyphen. `EffectTime` is how long the shader gathers, with the sparkle and sound. Then a
/// transported body is there, or gone, and the shader clears over `TransportTime`; a faded one
/// comes or goes over `FadeTime`. The transporting clips are the characters' plain idles.
/// `Immobilize` and `HideFeatures` aren't done.
pub fn display_effect(world: &mut World, assets: &mut Assets, id: usize, what: &str, kind: &str) {
    let name = format!("{what}{kind}").replace(['-', ' '], "").to_ascii_lowercase();
    let clips = world.rules.clips;
    let Some(what) = ["fadein", "fadeout"].into_iter().chain(clips.effects.iter().copied()).find(|w| name.starts_with(w)) else { return };
    let coming = what.ends_with("in");
    let name = match world.rules.effect_kind {
        Some(kind) if name == what => format!("{what}{kind}"),
        _ => name,
    };
    let Some(def) = world.gameplay.object(&name).cloned() else { return };
    let (now, number) = (world.time, |key: &str| def.number(key).unwrap_or(0.).max(0.));
    let (from, to) = if coming { (0., 1.) } else { (world.ents[id].alpha.unwrap_or(1.), 0.) };
    let fades = what.starts_with("fade");
    let gathers = number("EffectTime");
    let clears = number(if fades { "FadeTime" } else { "TransportTime" });
    let e = &mut world.ents[id];
    e.alpha_fade = Some(if fades { (from, to, now + gathers, clears) } else { (from, to, now + (gathers - BODY_SWAP).max(0.), BODY_SWAP) });
    if fades && gathers <= 0. {
        return;
    }
    let shader = def.text("ShaderName").or(clips.effect_shader).unwrap_or_default().to_ascii_lowercase();
    e.beam = Some(TransportBeam { shader, begun: now, gathers, clears, steady: false });
    // The sparkle comes at the bone `EffectPosName` gives; `centroid` is the middle.
    let e = &world.ents[id];
    let bone = def.text("EffectPosName").and_then(|name| e.actor.as_ref()?.bone(name));
    let at = bone.map_or_else(|| world.middle_of(id), |b| e.origin + e.rotation * b.translation);
    let sound = def.text("SoundName").and_then(|name| alias(&world.ents[id].actor.as_ref()?.rig.aliases, name));
    if let Some(sound) = sound {
        world.events.push(Event::Sound(sound_path(&sound), at));
    }
    let Some(rig) = def.text("EffectName").and_then(|model| super::acting::rig_for(world, assets, model)) else { return };
    // Sparks on `NumEffects` bones picked at random, which they follow (assumed of `AttachEffect`),
    // or one sparkle in the middle.
    let bones = world.ents[id].actor.as_ref().filter(|_| def.text("EffectPosName").is_some_and(|p| p.eq_ignore_ascii_case("randombone")));
    let bones = bones.map(|a| a.rig.skeleton.bones.iter().map(|b| b.name.clone()).collect::<Vec<_>>()).filter(|b| !b.is_empty());
    let spots: Vec<Option<String>> = match bones {
        Some(bones) => (0..number("NumEffects") as usize).map(|_| Some(bones[macroquad::rand::gen_range(0, bones.len())].clone())).collect(),
        None => vec![None],
    };
    for bone in spots {
        let bound = bone.is_some().then_some((id, Vec3::ZERO));
        let sparkle = world.add_named(super::world::Ent { class: "effect".into(), origin: at, start_origin: at, solid: false, bound, bound_bone: bone, ..Default::default() });
        super::acting::give_body(world, assets, sparkle, rig.clone(), 1., None);
        world.ents[sparkle].over_at = Some(now + gathers);
    }
}

/// A number in a temporary model's settings: fixed, or picked at random each time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pick {
    low: f32,
    high: f32,
    /// Either sign, at random (`crandomrange`).
    signed: bool,
}

impl Pick {
    fn fixed(value: f32) -> Self {
        Self { low: value, high: value, signed: false }
    }
    fn sample(&self) -> f32 {
        let v = if self.high > self.low { macroquad::rand::gen_range(self.low, self.high) } else { self.low };
        if self.signed && macroquad::rand::gen_range(0, 2) == 0 {
            -v
        } else {
            v
        }
    }
}

/// Read one number from `words`, which may be `random N`, `crandom N`, `randomrange a b`,
/// `crandomrange a b` or a plain number. Hands back how many words it used.
fn pick(words: &[String]) -> (Pick, usize) {
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
    match words.first().map(|w| w.to_ascii_lowercase()).as_deref() {
        Some("random") => (Pick { low: 0., high: number(1), signed: false }, 2),
        Some("crandom") => (Pick { low: -number(1), high: number(1), signed: false }, 2),
        Some("randomrange") => (Pick { low: number(1), high: number(2), signed: false }, 3),
        Some("crandomrange") => (Pick { low: number(1), high: number(2), signed: true }, 3),
        Some(_) => (Pick::fixed(number(0)), 1),
        None => (Pick::default(), 0),
    }
}

fn picks(words: &[String]) -> [Pick; 3] {
    let mut out = [Pick::default(); 3];
    let mut at = 0;
    for slot in &mut out {
        let (p, used) = pick(&words[at.min(words.len())..]);
        *slot = p;
        at += used.max(1);
    }
    out
}

fn sample3(p: &[Pick; 3]) -> Vec3 {
    vec3(p[0].sample(), p[1].sample(), p[2].sample())
}

/// The settings of one temporary model or emitter, from its `( ... )` block.
#[derive(Clone, Debug)]
pub struct Spawn {
    /// The shader drawn: a sprite's (`name.spr`), or the first surface of a model definition.
    pub shader: String,
    count: u32,
    life: Pick,
    scale: Pick,
    scale_rate: f32,
    scale_updown: bool,
    alpha: f32,
    color: Vec3,
    /// Seconds into its life it starts fading out (`dofade`), or from the start (`fade`).
    fade_after: Option<f32>,
    fade_in: f32,
    velocity: Pick,
    randvel: [Pick; 3],
    randvel_axis: [Pick; 3],
    accel: Vec3,
    offset: [Pick; 3],
    offset_axis: [Pick; 3],
    roll: Pick,
    /// All three of `angles`: the way each beam of `originbeamspawn` goes.
    angles: [Pick; 3],
    /// All three of `avelocity`; sprites only roll.
    spin: [Pick; 3],
    roll_rate: Pick,
    /// It lies along the way it travels.
    align: bool,
    piece: Option<Rc<Piece>>,
    /// The marks it leaves where it bounces: how many at most, their shader and radius
    /// (`bouncedecal`, `decalshader`, `decalradius`).
    marks: u32,
    mark_shader: String,
    mark_radius: f32,
    /// Seconds before its size starts to change (`scaledelay`).
    scale_delay: f32,
    hardlink: bool,
    trace_length: f32,
    hit_world: bool,
    hit_entities: bool,
    collision: bool,
    bounce: f32,
    /// Beams: their shader, length and width (`scale`).
    pub beam_shader: String,
    beam_length: f32,
    spawn_rate: f32,
    start_off: bool,
    flare: Option<super::flare::Flare>,
    /// The light it gives: colour and radius (`dlight`).
    light: Option<(Vec3, f32)>,
}

impl Default for Spawn {
    fn default() -> Self {
        Self {
            shader: String::new(),
            count: 1,
            life: Pick::fixed(1.),
            scale: Pick::fixed(1.),
            scale_rate: 0.,
            scale_updown: false,
            alpha: 1.,
            color: Vec3::ONE,
            fade_after: None,
            fade_in: 0.,
            velocity: Pick::default(),
            randvel: [Pick::default(); 3],
            randvel_axis: [Pick::default(); 3],
            accel: Vec3::ZERO,
            offset: [Pick::default(); 3],
            offset_axis: [Pick::default(); 3],
            roll: Pick::default(),
            angles: [Pick::default(); 3],
            roll_rate: Pick::default(),
            align: false,
            piece: None,
            marks: 0,
            mark_shader: String::new(),
            mark_radius: 10.,
            scale_delay: 0.,
            spin: Default::default(),
            hardlink: false,
            trace_length: 4096.,
            hit_world: true,
            hit_entities: false,
            collision: false,
            bounce: 0.,
            beam_shader: String::new(),
            beam_length: 4096.,
            spawn_rate: 0.,
            start_off: false,
            flare: None,
            light: None,
        }
    }
}

/// The shader a temporary model draws with: `name.spr` is the shader `name`; a model definition
/// draws with its first surface's shader.
pub(super) fn model_shader(world: &mut World, assets: &mut Assets, model: &str) -> String {
    let lower = model.replace('\\', "/").to_ascii_lowercase();
    if let Some(name) = lower.strip_suffix(".spr") {
        return name.to_owned();
    }
    if !lower.ends_with(".tik") {
        return lower;
    }
    let key = format!("shader:{}", model_path(&lower));
    if let Some(found) = world.fx.shaders.get(&key) {
        return found.clone();
    }
    let shader = crate::arena::models::expand(assets, &model_path(&lower))
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let w = line.split_whitespace().collect::<Vec<_>>();
                (w.len() >= 4 && w[0].eq_ignore_ascii_case("surface") && w[2].eq_ignore_ascii_case("shader")).then(|| w[3].to_ascii_lowercase())
            })
        })
        .map(|s| s.strip_suffix(".spr").map(str::to_owned).unwrap_or(s))
        .unwrap_or_default();
    world.fx.shaders.insert(key, shader.clone());
    shader
}

/// What a temporary model with a definition of its own looks like: its mesh, standing still (chunks
/// of flesh and stone, sparks), and what it gives off as it flies (a chunk's spray).
#[derive(Debug, Default)]
pub struct Piece {
    pub surfaces: Vec<Look>,
    /// Its length and width if it is a splinter: at least twice as long, along its forward, as it
    /// is wide (sparks, drops of blood).
    splinter: Option<Vec2>,
    trails: Vec<Spawn>,
}

#[derive(Debug)]
pub struct Look {
    pub shader: String,
    pub vertices: Vec<(Vec3, Vec2)>,
    pub indices: Vec<u16>,
}

fn piece(world: &mut World, assets: &mut Assets, model_name: &str) -> Option<Rc<Piece>> {
    let path = model_path(&model_name.replace('\\', "/").to_ascii_lowercase());
    if !path.ends_with(".tik") {
        return None;
    }
    if let Some(found) = world.fx.pieces.get(&path) {
        return found.clone();
    }
    // One that gives itself off ends here.
    world.fx.pieces.insert(path.clone(), None);
    let mut out = Piece::default();
    if let Some(parsed) = crate::arena::models::expand(assets, &path).ok().and_then(|text| crate::arena::models::parse(&text).ok()) {
        let file = parsed.animations.iter().find(|(_, file)| file.ends_with(".tan")).map(|(_, file)| file.clone());
        let mesh = file.and_then(|file| crate::arena::models::read_any(assets, &parsed.path, &file).ok()).and_then(|b| crate::tan::Model::parse(&b).ok());
        for surface in mesh.iter().flat_map(|m| &m.surfaces) {
            let shader = parsed.skins.get(&surface.name.to_ascii_lowercase()).or_else(|| parsed.skins.get("all"));
            let (Some(shader), Some(points)) = (shader, surface.frames.first()) else { continue };
            let shader = shader.to_ascii_lowercase();
            let shader = shader.strip_suffix(".spr").map(str::to_owned).unwrap_or(shader);
            let vertices = points.iter().zip(&surface.uv).map(|(p, uv)| (*p * parsed.scale, *uv)).collect();
            out.surfaces.push(Look { shader, vertices, indices: surface.indices.clone() });
        }
        let points = out.surfaces.iter().flat_map(|s| &s.vertices).map(|v| v.0);
        let (lo, hi) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let (size, wide) = (hi - lo, (hi - lo).y.max((hi - lo).z));
        out.splinter = (size.is_finite() && wide > 0. && size.x >= wide * 2.).then(|| vec2(size.x, wide));
    }
    if let Some(model) = model(world, assets, &path) {
        for def in model.emitters.iter().filter(|d| !d.kind.contains("beam")) {
            let spawn = read_spawn(world, assets, &def.block);
            if spawn.spawn_rate > 0. && !spawn.start_off {
                out.trails.push(spawn);
            }
        }
    }
    let found = (!out.surfaces.is_empty() || !out.trails.is_empty()).then(|| Rc::new(out));
    world.fx.pieces.insert(path, found.clone());
    found
}

pub fn read_spawn(world: &mut World, assets: &mut Assets, block: &[Vec<String>]) -> Spawn {
    let mut s = Spawn::default();
    for line in block {
        let Some(key) = line.first().map(|w| w.to_ascii_lowercase()) else { continue };
        let rest = &line[1..];
        let number = |i: usize| rest.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
        match key.as_str() {
            "model" => {
                s.shader = rest.first().map(|m| model_shader(world, assets, m)).unwrap_or_default();
                s.piece = rest.first().and_then(|m| piece(world, assets, m));
            }
            "count" => s.count = number(0).max(1.) as u32,
            "life" => s.life = pick(rest).0,
            "scale" => s.scale = pick(rest).0,
            "scalemin" => s.scale.low = number(0),
            "scalemax" => s.scale.high = number(0),
            "scalerate" => s.scale_rate = number(0),
            "scaleupdown" => s.scale_updown = true,
            "alpha" => s.alpha = number(0),
            "color" | "colorrange" => s.color = vec3(number(0), number(1), number(2)),
            "dofade" => s.fade_after = Some(number(0)),
            "fade" => s.fade_after = Some(0.),
            "fadein" => s.fade_in = number(0),
            "velocity" => s.velocity = pick(rest).0,
            "randvel" => s.randvel = picks(rest),
            "randvelaxis" => s.randvel_axis = picks(rest),
            "accel" => s.accel = vec3(number(0), number(1), number(2)),
            "offset" => s.offset = picks(rest),
            "offsetalongaxis" => s.offset_axis = picks(rest),
            "angles" => {
                s.angles = picks(rest);
                s.roll = s.angles[2];
            }
            "avelocity" => {
                s.spin = picks(rest);
                s.roll_rate = s.spin[2];
            }
            // `bouncedecal most temporary`; the data never asks for temporary ones. All marks are
            // turned at random, though a few don't say `orientation random`.
            "bouncedecal" => s.marks = rest.first().map_or(1, |_| number(0).max(0.) as u32),
            "decalshader" => s.mark_shader = rest.first().map(|w| w.to_ascii_lowercase()).unwrap_or_default(),
            "decalradius" => s.mark_radius = number(0),
            "scaledelay" => s.scale_delay = number(0),
            "align" => s.align = true,
            "hardlink" | "parentlink" => s.hardlink = true,
            "tracelength" => s.trace_length = number(0),
            "hitworld" => s.hit_world = number(0) != 0.,
            "hitentities" => s.hit_entities = number(0) != 0.,
            "collision" => s.collision = true,
            "bouncefactor" => s.bounce = number(0),
            "beamshader" => s.beam_shader = rest.first().map(|m| model_shader(world, assets, m)).unwrap_or_default(),
            "beamlength" => s.beam_length = number(0),
            "spawnrate" => s.spawn_rate = number(0),
            "startoff" => s.start_off = true,
            // `dlight r g b radius [kind of light]`. A few beams put a strength before the radius.
            "dlight" => {
                let (color, fourth, fifth) = (vec3(number(0), number(1), number(2)), number(3), number(4));
                s.light = Some(if fourth <= 1. && fifth > 1. { (color * fourth, fifth) } else { (color, fourth) }).filter(|l| l.1 > 0.);
            }
            "lensflare" => {
                let file = world.rules.files.flares;
                let kinds = world.fx.flares.get_or_insert_with(|| file.and_then(|file| assets.read(file).ok()).map(|b| super::flare::parse(&String::from_utf8_lossy(&b))).unwrap_or_default());
                let kind = rest.first().and_then(|n| kinds.get(&n.to_ascii_lowercase()));
                s.flare = kind.map(|k| super::flare::Flare { kind: k.clone(), color: vec3(number(1), number(2), number(3)), scale: number(4) });
            }
            _ => {}
        }
    }
    s
}

/// Who a linked effect or an emitter rides on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Owner {
    Ent(usize),
    Flying(u64),
}

pub struct Particle {
    pub shader: String,
    pub at: Vec3,
    velocity: Vec3,
    accel: Vec3,
    born: f32,
    dies: f32,
    scale: f32,
    scale_rate: f32,
    scale_updown: bool,
    alpha: f32,
    color: Vec3,
    fade_after: Option<f32>,
    fade_in: f32,
    roll: f32,
    roll_rate: f32,
    /// Lies flat against what it hit, facing this way.
    facing: Option<Vec3>,
    /// The model it is, if not a sprite, and whether it lies along the way it travels.
    piece: Option<Rc<Piece>>,
    align: bool,
    angles: Vec3,
    spin: Vec3,
    scale_delay: f32,
    /// When each of the piece's own emitters next gives something off.
    due: Vec<f32>,
    /// Rides on its owner, at this place in the owner's own space.
    link: Option<(Owner, Vec3)>,
    bounce: Option<f32>,
    /// The marks it can still leave, and what they look like.
    marks: u32,
    mark: Option<Rc<(String, f32)>>,
    /// A size in world units rather than a scale of its image, as impact marks give.
    absolute: bool,
    pub overlay: bool,
}

pub struct Beam {
    pub shader: String,
    pub from: Vec3,
    pub to: Vec3,
    pub width: f32,
    born: f32,
    dies: f32,
    fade: bool,
}

/// A light that lasts a moment, as a muzzle flash gives (`tagdlight tag r g b radius seconds`).
struct Glint {
    owner: Owner,
    tag: Option<String>,
    light: (Vec3, f32),
    dies: f32,
}

struct Emitter {
    name: String,
    owner: Owner,
    tag: Option<String>,
    kind: String,
    spawn: Rc<Spawn>,
    on: bool,
    due: f32,
    /// How much of its flare shows: it fades as something comes between, and back.
    glow: f32,
}

/// A frame to spawn in: a place and its forward, left and up.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) at: Vec3,
    pub(super) axes: Quat,
    /// How large its owner is: sizes, offsets and speeds are multiplied by it (cgamex86.dll
    /// `0x300153c4`). The definition's own `scale` is left out (assumed).
    size: f32,
}

/// Something to draw this frame.
pub enum Shape {
    /// A sprite: its centre, scale of its image (or size, if `absolute`), roll in degrees, and the
    /// way it faces if it lies flat.
    Sprite { center: Vec3, scale: f32, absolute: bool, roll: f32, facing: Option<Vec3> },
    Beam { from: Vec3, to: Vec3, width: f32 },
    /// One surface of a small model.
    Piece { piece: Rc<Piece>, surface: usize, at: Vec3, turn: Quat, scale: f32 },
    /// A splinter, its image's top at the tail.
    Streak { tail: Vec3, head: Vec3, width: f32 },
    /// A quad by its corners: top left, top right, bottom right, bottom left.
    Quad { corners: [Vec3; 4] },
}

pub struct Draw {
    pub shader: String,
    pub shape: Shape,
    pub color: [u8; 4],
}

/// The most effects alive at once; past it, the oldest go first.
const MAX_PARTICLES: usize = 3000;

fn spawn_particles(world: &mut World, spawn: &Spawn, frame: Frame, link: Option<(Owner, Frame)>, overlay: bool, facing: Option<Vec3>) {
    if spawn.shader.is_empty() && spawn.piece.is_none() {
        return;
    }
    let now = world.time;
    for _ in 0..spawn.count {
        let offset = (sample3(&spawn.offset) + frame.axes * sample3(&spawn.offset_axis)) * frame.size;
        let at = frame.at + offset;
        let velocity = frame.axes * (Vec3::X * spawn.velocity.sample() + sample3(&spawn.randvel_axis)) + sample3(&spawn.randvel);
        let velocity = velocity * frame.size;
        let link = link.filter(|_| spawn.hardlink).map(|(owner, base)| (owner, base.axes.inverse() * (at - base.at)));
        world.fx.particles.push(Particle {
            shader: spawn.shader.clone(),
            at,
            velocity,
            accel: spawn.accel,
            born: now,
            dies: now + spawn.life.sample().max(0.01),
            scale: spawn.scale.sample() * frame.size,
            scale_rate: spawn.scale_rate,
            scale_updown: spawn.scale_updown,
            alpha: spawn.alpha,
            color: spawn.color,
            fade_after: spawn.fade_after,
            fade_in: spawn.fade_in,
            roll: spawn.roll.sample(),
            roll_rate: spawn.roll_rate.sample(),
            align: spawn.align,
            angles: sample3(&spawn.angles),
            marks: if spawn.mark_shader.is_empty() { 0 } else { spawn.marks },
            mark: (spawn.marks > 0).then(|| Rc::new((spawn.mark_shader.clone(), spawn.mark_radius))),
            spin: sample3(&spawn.spin),
            scale_delay: spawn.scale_delay,
            due: spawn.piece.as_ref().map(|p| vec![0.; p.trails.len()]).unwrap_or_default(),
            piece: spawn.piece.clone(),
            facing: if spawn.align { facing.or(Some(frame.axes * Vec3::X)) } else { None },
            link,
            bounce: spawn.collision.then_some(spawn.bounce),
            absolute: false,
            overlay,
        });
    }
    let extra = world.fx.particles.len().saturating_sub(MAX_PARTICLES);
    world.fx.particles.drain(..extra);
}

/// Where an entity's tag is, with its axes. The entity's own place if it has no such tag.
pub(super) fn tag_frame(world: &World, id: usize, actor: Option<&Actor>, tag: &str) -> Frame {
    let e = &world.ents[id];
    let size = actor.map_or(1., |a| a.scale / a.rig.scale.max(0.001));
    match actor.and_then(|a| a.bone(tag)) {
        Some(bone) => Frame { at: e.origin + e.rotation * bone.translation, axes: e.rotation * bone.rotation, size },
        None => Frame { at: e.origin, axes: e.rotation, size },
    }
}

/// Axes whose forward is `forward`, with up as near the world's up as it allows.
fn facing_axes(forward: Vec3) -> Quat {
    let f = forward.normalize_or_zero();
    if f == Vec3::ZERO {
        return Quat::IDENTITY;
    }
    let left = Vec3::Z.cross(f).try_normalize().unwrap_or(Vec3::Y);
    let up = f.cross(left);
    Quat::from_mat3(&Mat3::from_cols(f, left, up))
}

/// Where the shot from this entity went: the player's hands use the shot just fired, or the view
/// line; anything else uses the last shot it fired.
fn shot_end(world: &World, solid: Option<&Solid>, id: usize, from: Vec3, length: f32) -> Option<(Vec3, Vec3, bool)> {
    let shot = world.fx.shot.filter(|s| s.owner == id && world.time - s.time < 0.25);
    let (start, direction, reach) = match shot {
        Some(s) => (s.from, (s.to - s.from).normalize_or_zero(), s.from.distance(s.to) + 2.),
        None if world.arsenal.view_ent == Some(id) => (world.arsenal.eye, world.arsenal.forward, length),
        None => (from, world.ents[id].rotation * Vec3::X, length),
    };
    let end = start + direction * reach.min(length.max(1.));
    let trace = solid.map(|s| s.shot_sweep(start, end, Vec3::ZERO));
    match trace.filter(|t| t.fraction < 1.) {
        Some(t) => Some((start.lerp(end, t.fraction), t.normal, shot.is_some_and(|s| s.hit))),
        None if shot.is_some_and(|s| s.hit) => shot.map(|s| (s.to, -direction, true)),
        None => None,
    }
}

/// A character's weapon fires from `from` to `to`: the start of the weapon's own firing clip
/// shows it, its muzzle flash, beam and impacts. A beam emitter the clip turns on gives one beam.
/// True if it showed anything, so the shot needs no line of its own.
pub fn weapon_fire(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, weapon: usize, from: Vec3, to: Vec3, hit: bool) -> bool {
    let Some(actor) = world.ents.get_mut(weapon).and_then(|e| e.actor.take()) else { return false };
    world.fx.shot = Some(Shot { owner: weapon, from, to, hit, time: world.time });
    let mut shown = false;
    let clip = world.rules.clips.muzzle.iter().find_map(|&n| actor.rig.clips.get(n));
    for event in clip.map(|c| c.events.clone()).unwrap_or_default() {
        if !matches!(event.when, When::First | When::Entry | When::Frame(0) | When::Every) {
            continue;
        }
        if event.command == "emitteron" {
            let name = event.args.first().map(|n| n.to_ascii_lowercase()).unwrap_or_default();
            let def = actor.rig.emitters.iter().find(|d| d.kind.contains("beam") && d.args.last().is_some_and(|n| n.eq_ignore_ascii_case(&name)));
            if let Some(def) = def {
                let spawn = read_spawn(world, assets, &def.block);
                let tag = def.args.first().map(String::as_str).unwrap_or("");
                let start = tag_frame(world, weapon, Some(&actor), tag).at;
                let now = world.time;
                world.fx.beams.push(Beam { shader: spawn.beam_shader.clone(), from: start, to, width: spawn.scale.sample(), born: now, dies: now + 0.1, fade: true });
                shown = true;
            }
        } else if matches!(event.command.as_str(), "tagspawn" | "tagbeamspawn" | "tagtraceimpactspawn") {
            shown |= clip_event(world, assets, solid, weapon, &actor, &event);
        } else if event.command == "tagdlight" {
            clip_event(world, assets, solid, weapon, &actor, &event);
        }
    }
    world.ents[weapon].actor = Some(actor);
    shown
}

/// An effect event on a clip of entity `id`, whose body is `actor`. False if it isn't one.
pub fn clip_event(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &Actor, event: &ClipEvent) -> bool {
    let tag = event.args.first().map(String::as_str).unwrap_or("");
    let overlay = world.arsenal.view_ent == Some(id);
    let block = || event.block.clone().unwrap_or_default();
    let shows = matches!(event.command.as_str(), "tagspawn" | "originspawn" | "originbeamspawn" | "tagbeamspawn" | "tagtraceimpactspawn");
    if shows && world.fx.dormant.contains(&id) {
        return false;
    }
    match event.command.as_str() {
        "tagspawn" | "originspawn" => {
            let frame = if event.command == "tagspawn" { tag_frame(world, id, Some(actor), tag) } else { Frame { size: tag_frame(world, id, Some(actor), "").size, ..tag_frame(world, id, None, "") } };
            let spawn = read_spawn(world, assets, &block());
            let base = tag_frame(world, id, None, "");
            spawn_particles(world, &spawn, frame, Some((Owner::Ent(id), base)), overlay && spawn.hardlink, None);
        }
        "tagtraceimpactspawn" => {
            let spawn = read_spawn(world, assets, &block());
            let from = tag_frame(world, id, Some(actor), tag).at;
            if let Some((at, normal, entity)) = shot_end(world, solid, id, from, spawn.trace_length) {
                if (entity && spawn.hit_entities) || (!entity && spawn.hit_world) {
                    let frame = Frame { at: at + normal * 1.5, axes: facing_axes(normal), size: actor.scale / actor.rig.scale.max(0.001) };
                    spawn_particles(world, &spawn, frame, None, false, Some(normal));
                }
            }
        }
        "tagbeamspawn" => {
            let spawn = read_spawn(world, assets, &block());
            let frame = tag_frame(world, id, Some(actor), tag);
            let to = shot_end(world, solid, id, frame.at, spawn.beam_length).map_or(frame.at + frame.axes * Vec3::X * spawn.beam_length, |s| s.0);
            let now = world.time;
            world.fx.beams.push(Beam {
                shader: spawn.beam_shader.clone(),
                from: frame.at,
                to,
                width: spawn.scale.sample(),
                born: now,
                dies: now + spawn.life.sample().max(0.02),
                fade: spawn.fade_after.is_some(),
            });
        }
        "emitteron" | "emitteroff" => {
            let on = event.command == "emitteron";
            let name = tag.to_ascii_lowercase();
            if on && !world.fx.emitters.iter().any(|e| e.owner == Owner::Ent(id) && e.name == name) {
                add_emitters(world, assets, &actor.rig.emitters, Owner::Ent(id));
            }
            for e in world.fx.emitters.iter_mut().filter(|e| e.owner == Owner::Ent(id) && e.name == name) {
                e.on = on;
            }
        }
        "originbeamspawn" => {
            let spawn = read_spawn(world, assets, &block());
            beams_out(world, &spawn, tag_frame(world, id, None, ""), actor.scale / actor.rig.scale.max(0.001));
        }
        "earthquake" | "doradiusdamage" | "explosionattack" => {
            let at = if event.command == "explosionattack" && event.args.len() > 1 { tag_frame(world, id, Some(actor), &event.args[1]).at } else { world.ents[id].origin };
            blast_event(world, event, at, Some(id));
        }
        // `traceattack damage range means [knockback [tag]]`: harm to the first thing in its way (m5l2b's
        // armed tripwires; gamex86.dll `0x101def0c`).
        "traceattack" => {
            let number = |i: usize| event.args.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
            let from = match event.args.get(4) {
                Some(tag) => tag_frame(world, id, Some(actor), tag),
                None => tag_frame(world, id, None, ""),
            };
            let way = from.axes * Vec3::X;
            let (mut reach, mut who) = super::arsenal::trace(world, solid, from.at, way, number(1), id);
            if let Some(t) = super::arsenal::reaches_player(world, id, from.at, way).filter(|t| *t <= reach) {
                (reach, who) = (t, Some(world.player));
            }
            if let Some(who) = who {
                let means = event.args.get(2).map(|m| m.trim_matches('"').to_ascii_lowercase()).unwrap_or_default();
                world.hurt_at(who, number(0), Some(id), &means, Some(from.at + way * reach));
            }
        }
        "tagdlight" | "origindlight" => {
            let args = &event.args[(event.command == "tagdlight") as usize..];
            let number = |i: usize| args.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
            let light = (vec3(number(0), number(1), number(2)), number(3));
            let (owner, dies) = (Owner::Ent(id), world.time + number(4).max(0.05));
            let tag = (event.command == "tagdlight").then(|| tag.to_owned());
            world.fx.glints.push(Glint { owner, tag, light, dies });
        }
        "swipeon" | "swipeoff" => {}
        _ => return false,
    }
    true
}

/// `originbeamspawn`: `count` streaks from one place, each `beamlength` long and going its own way
/// (`angles`), as an explosion throws out fire.
fn beams_out(world: &mut World, spawn: &Spawn, frame: Frame, size: f32) {
    let now = world.time;
    for _ in 0..spawn.count {
        let from = frame.at + (sample3(&spawn.offset) + frame.axes * sample3(&spawn.offset_axis)) * size;
        let way = frame.axes * (super::world::turn(sample3(&spawn.angles)) * Vec3::X);
        world.fx.beams.push(Beam {
            shader: spawn.beam_shader.clone(),
            from,
            to: from + way * spawn.beam_length * size,
            width: spawn.scale.sample() * size,
            born: now,
            dies: now + spawn.life.sample().max(0.02),
            fade: spawn.fade_after.is_some(),
        });
    }
}

/// An owner's emitters, as its definition sets them up. Those that don't start off run at once.
pub(super) fn add_emitters(world: &mut World, assets: &mut Assets, defs: &[EmitterDef], owner: Owner) {
    for def in defs {
        if world.fx.emitters.iter().any(|e| e.owner == owner && Some(&e.name) == def.args.last().map(|n| n.to_ascii_lowercase()).as_ref()) {
            continue;
        }
        let (tag, name) = match (def.kind.as_str(), def.args.as_slice()) {
            ("tagemitter" | "tagbeamemitter", [tag, name, ..]) => (Some(tag.clone()), name.clone()),
            (_, [name, ..]) => (None, name.clone()),
            _ => continue,
        };
        let spawn = read_spawn(world, assets, &def.block);
        world.fx.emitters.push(Emitter {
            name: name.to_ascii_lowercase(),
            owner,
            tag,
            kind: def.kind.clone(),
            on: !spawn.start_off,
            spawn: Rc::new(spawn),
            due: 0.,
            glow: 0.,
        });
    }
}

/// A projectile takes off: its emitters, and what its resting clip spawns as it starts. False if
/// its definition shows nothing of it in flight.
pub fn launch(world: &mut World, assets: &mut Assets, path: &str, id: u64, at: Vec3, direction: Vec3) -> bool {
    let Some(model) = model(world, assets, path) else { return false };
    let before = (world.fx.emitters.len(), world.fx.particles.len());
    add_emitters(world, assets, &model.emitters, Owner::Flying(id));
    let frame = Frame { at, axes: facing_axes(direction), size: 1. };
    let Some(clip) = model.clips.get("idle").or_else(|| model.clips.values().next()) else { return world.fx.emitters.len() > before.0 };
    for event in clip.events.iter().filter(|e| matches!(e.when, When::First | When::Entry | When::Frame(0))) {
        if event.command == "originspawn" {
            let spawn = read_spawn(world, assets, &event.block.clone().unwrap_or_default());
            spawn_particles(world, &spawn, frame, Some((Owner::Flying(id), frame)), false, None);
        }
    }
    world.fx.emitters.len() > before.0 || world.fx.particles.len() > before.1
}

/// An impact mark where a projectile hit a wall, from its `impactmarkshader` and radius. Marks
/// stay for 10 seconds (assumed) and fade over the last 2.
pub fn mark(world: &mut World, shader: &str, radius: f32, at: Vec3, normal: Vec3) {
    mark_colored(world, shader, radius, at, normal, Vec3::ONE);
}

fn mark_colored(world: &mut World, shader: &str, radius: f32, at: Vec3, normal: Vec3, color: Vec3) {
    let now = world.time;
    world.fx.particles.push(Particle {
        shader: shader.to_owned(),
        at: at + normal * 0.5,
        velocity: Vec3::ZERO,
        accel: Vec3::ZERO,
        born: now,
        dies: now + 10.,
        scale: radius * 2.,
        scale_rate: 0.,
        scale_updown: false,
        alpha: 1.,
        color,
        fade_after: Some(8.),
        fade_in: 0.,
        roll: macroquad::rand::gen_range(0., 360.),
        roll_rate: 0.,
        piece: None,
        align: false,
        angles: Vec3::ZERO,
        spin: Vec3::ZERO,
        scale_delay: 0.,
        due: Vec::new(),
        facing: Some(normal),
        link: None,
        bounce: None,
        marks: 0,
        mark: None,
        absolute: true,
        overlay: false,
    });
}

/// A mote of light that drifts from `at` for `life` seconds, `size` world units across, fading
/// over the last half.
pub fn mote(world: &mut World, shader: &str, at: Vec3, velocity: Vec3, size: f32, life: f32) {
    let now = world.time;
    world.fx.particles.push(Particle {
        shader: shader.to_owned(),
        at,
        velocity,
        accel: Vec3::ZERO,
        born: now,
        dies: now + life,
        scale: size,
        scale_rate: 0.,
        scale_updown: false,
        alpha: 1.,
        color: Vec3::ONE,
        fade_after: Some(life * 0.5),
        fade_in: 0.2,
        roll: macroquad::rand::gen_range(0., 360.),
        roll_rate: 0.,
        piece: None,
        align: false,
        angles: Vec3::ZERO,
        spin: Vec3::ZERO,
        scale_delay: 0.,
        due: Vec::new(),
        facing: None,
        link: None,
        bounce: None,
        marks: 0,
        mark: None,
        absolute: true,
        overlay: false,
    });
}

/// The patch of shield that stops a hit on adaptive armour, facing where it came from. Drawn flat
/// with the shader of one of the three `fx-borg-sheild` models, at about their size (assumed); the
/// fade is assumed too.
pub fn shield(world: &mut World, shield: super::adaption::Shield) {
    let Some(armour) = world.rules.adaptive else { return };
    let now = world.time;
    world.fx.particles.push(Particle {
        shader: (armour.shield_shader)(),
        at: shield.at,
        velocity: Vec3::ZERO,
        accel: Vec3::ZERO,
        born: now,
        dies: now + shield.life,
        scale: 28.,
        scale_rate: 0.,
        scale_updown: false,
        alpha: 1.,
        color: Vec3::ONE,
        fade_after: Some(shield.life * 0.5),
        fade_in: 0.,
        roll: macroquad::rand::gen_range(0., 360.),
        roll_rate: 0.,
        piece: None,
        align: false,
        angles: Vec3::ZERO,
        spin: Vec3::ZERO,
        scale_delay: 0.,
        due: Vec::new(),
        facing: Some(shield.toward),
        link: None,
        bounce: None,
        marks: 0,
        mark: None,
        absolute: true,
        overlay: false,
    });
}

fn owner_frame(world: &World, owner: Owner, tag: Option<&str>) -> Option<Frame> {
    match owner {
        Owner::Ent(id) => {
            let e = world.ents.get(id).filter(|e| !e.removed)?;
            Some(tag_frame(world, id, e.actor.as_deref(), tag.unwrap_or("")))
        }
        Owner::Flying(fid) => world.flying.iter().find(|f| f.id == fid).map(|f| Frame { at: f.at, axes: facing_axes(f.velocity), size: 1. }),
    }
}

impl Fx {
    /// How much is going on, for the frame trace.
    pub fn summary(&self) -> String {
        format!("particles {}  beams {}  emitters {}  effects out of sight {}", self.particles.len(), self.beams.len(), self.emitters.len(), self.dormant.len())
    }
}

/// The lasting effects within `reach` and what each is doing, for `ARENAVM_TRACE_FX`.
pub fn near(world: &World, from: Vec3, reach: f32) -> Vec<String> {
    let effects = (0..world.ents.len()).filter(|&id| world.ents[id].origin.distance(from) < reach && world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect));
    effects
        .map(|id| {
            let e = &world.ents[id];
            let emitters = world.fx.emitters.iter().filter(|m| m.owner == Owner::Ent(id)).map(|m| format!("{}{}", m.name, if m.on { "" } else { " off" })).collect::<Vec<_>>();
            let given = world.fx.particles.iter().filter(|p| p.at.distance(e.origin) < 160.).count();
            format!(
                "fx {id} {} at {:.0} clip {} {}{}{} particles near {given} emitters {emitters:?}",
                e.key("model").unwrap_or("-"),
                e.origin,
                e.actor.as_ref().and_then(|a| a.body.as_ref()).map_or("-", |t| t.name.as_str()),
                if e.removed { "removed " } else { "" },
                if e.hidden { "hidden " } else { "" },
                if world.fx.dormant.contains(&id) { "out of sight" } else { "" },
            )
        })
        .collect()
}

/// Work out which lasting effects can't be seen, by `seen` (a box in the world), five times a
/// second: a level holds dozens, each giving off a hundred particles or more.
pub fn look(world: &mut World, seen: impl Fn(Vec3, Vec3) -> bool) {
    if (world.time - world.fx.looked_at).abs() < 0.2 && world.fx.looked_at > 0. {
        return;
    }
    world.fx.looked_at = world.time;
    let reach = world.fx.emitters.iter().filter(|e| e.kind.contains("beam")).filter_map(|e| match e.owner {
        Owner::Ent(id) => Some((id, e.spawn.beam_length)),
        Owner::Flying(_) => None,
    });
    let reach = reach.collect::<BTreeMap<_, _>>();
    world.fx.dormant = (0..world.ents.len())
        .filter(|&id| world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect && !a.rig.once()) && !world.ents[id].removed)
        .filter(|id| {
            let room = Vec3::splat(reach.get(id).copied().unwrap_or(0.).max(96.));
            !seen(world.ents[*id].origin - room, world.ents[*id].origin + room)
        })
        .collect();
}

/// Whether an effect gives anything off now: not while hidden, or shown only in another view
/// mode, or out of sight. Anything that isn't an effect does.
fn gives_off(world: &World, id: usize, effect: bool) -> bool {
    !effect || (!world.fx.dormant.contains(&id) && world.render_id(id).is_some())
}

/// The moving lights in the level now: those of emitters and muzzle flashes, and those scripts
/// have turned on (`lightOn`).
pub fn lights(world: &World) -> Vec<crate::lighting::Light> {
    let light = |at: Vec3, (color, radius): (Vec3, f32)| crate::lighting::Light { position: at, color, radius, only_models: false, flare: false };
    let mut out = Vec::new();
    for e in world.fx.emitters.iter().filter(|e| e.on) {
        let Some(own) = e.spawn.light else { continue };
        if let Owner::Ent(id) = e.owner {
            if !gives_off(world, id, world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect)) {
                continue;
            }
        }
        out.extend(owner_frame(world, e.owner, e.tag.as_deref()).map(|f| light(f.at, own)));
    }
    for g in world.fx.glints.iter().filter(|g| g.dies > world.time) {
        out.extend(owner_frame(world, g.owner, g.tag.as_deref()).map(|f| light(f.at, g.light)));
    }
    out.extend(world.ents.iter().filter(|e| e.light.on && !e.removed).map(|e| light(e.origin, (e.light.color, e.light.radius))));
    out
}

/// The lens flares on the view now. Walls hide them, and one on a character or a weapon shows only
/// while its tag points towards the view (assumed: nothing here tests against a model's own body).
pub fn flares(world: &mut World, solid: Option<&Solid>, lens: &super::flare::Lens, dt: f32) -> Vec<Draw> {
    let mut out = Vec::new();
    let mut emitters = std::mem::take(&mut world.fx.emitters);
    for e in emitters.iter_mut() {
        let Some(flare) = &e.spawn.flare else { continue };
        let owner = match e.owner {
            Owner::Ent(id) => Some(id),
            Owner::Flying(_) => None,
        };
        let shown = e.on && owner.is_none_or(|id| world.arsenal.view_ent != Some(id) && gives_off(world, id, true));
        let frame = if shown { owner_frame(world, e.owner, e.tag.as_deref()) } else { None };
        let Some(frame) = frame else {
            e.glow = 0.;
            continue;
        };
        let strength = flare.strength(lens, frame.at);
        let effect = owner.is_none_or(|id| world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect));
        let clear = strength > 0.
            && (effect || (frame.axes * Vec3::X).dot(lens.eye - frame.at) > 0.)
            && solid.is_none_or(|s| s.shot_sweep(lens.eye, frame.at, Vec3::ZERO).fraction > 0.99);
        let step = dt / flare.kind.fade.max(0.001);
        e.glow = (e.glow + if clear { step } else { -step }).clamp(0., 1.);
        flare.draws(lens, frame.at, strength * e.glow, &mut out);
    }
    world.fx.emitters = emitters;
    out
}

/// Move every effect on by `dt`, run the emitters, and let the spent ones go.
pub fn tick(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let now = world.time;
    world.fx.glints.retain(|g| g.dies > now);
    // Emitters: beams follow their tag to where the view or shot points; others spawn at a rate.
    let mut emitters = std::mem::take(&mut world.fx.emitters);
    emitters.retain(|e| owner_frame(world, e.owner, None).is_some());
    for e in emitters.iter_mut().filter(|e| e.on) {
        if let Owner::Ent(id) = e.owner {
            if !gives_off(world, id, world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect)) {
                continue;
            }
        }
        let Some(frame) = owner_frame(world, e.owner, e.tag.as_deref()) else { continue };
        let Owner::Ent(id) = e.owner else {
            if e.spawn.spawn_rate > 0. {
                e.due += dt * e.spawn.spawn_rate;
                while e.due >= 1. {
                    e.due -= 1.;
                    let base = owner_frame(world, e.owner, None).unwrap_or(frame);
                    spawn_particles(world, &e.spawn, frame, Some((e.owner, base)), false, None);
                }
            }
            continue;
        };
        if e.kind.contains("beam") {
            // An effect's beam goes where its tag points, a weapon's where its shot went.
            let effect = world.ents[id].actor.as_ref().is_some_and(|a| a.rig.effect);
            let to = if effect {
                let end = frame.at + frame.axes * Vec3::X * e.spawn.beam_length;
                solid.map_or(end, |s| frame.at.lerp(end, s.shot_sweep(frame.at, end, Vec3::ZERO).fraction))
            } else {
                shot_end(world, solid, id, frame.at, e.spawn.beam_length).map_or(frame.at + world.arsenal.forward * e.spawn.beam_length, |s| s.0)
            };
            world.fx.beams.push(Beam {
                shader: e.spawn.beam_shader.clone(),
                from: frame.at,
                to,
                width: e.spawn.scale.sample(),
                born: now,
                dies: now + dt.max(0.001) * 1.5,
                fade: false,
            });
        } else if e.spawn.spawn_rate > 0. {
            e.due += dt * e.spawn.spawn_rate;
            let overlay = world.arsenal.view_ent == Some(id);
            while e.due >= 1. {
                e.due -= 1.;
                let base = tag_frame(world, id, None, "");
                spawn_particles(world, &e.spawn, frame, Some((e.owner, base)), overlay && e.spawn.hardlink, None);
            }
        }
    }
    world.fx.emitters = emitters;
    world.fx.beams.retain(|b| b.dies > now);
    world.fx.tubes.retain(|t| t.dies > now);
    let mut particles = std::mem::take(&mut world.fx.particles);
    for p in particles.iter_mut().filter(|p| p.dies > now) {
        let Some(piece) = p.piece.clone() else { continue };
        let axes = p.velocity.try_normalize().map_or(Quat::IDENTITY, facing_axes);
        for (trail, due) in piece.trails.iter().zip(&mut p.due) {
            *due += dt * trail.spawn_rate;
            while *due >= 1. {
                *due -= 1.;
                spawn_particles(world, trail, Frame { at: p.at, axes, size: 1. }, None, p.overlay, None);
            }
        }
    }
    let given_off = std::mem::take(&mut world.fx.particles);
    let mut marks = Vec::new();
    particles.retain_mut(|p| {
        if p.dies <= now {
            return false;
        }
        if p.born > now {
            return true;
        }
        if let Some((owner, local)) = p.link {
            let Some(base) = owner_frame(world, owner, None) else { return false };
            p.at = base.at + base.axes * local;
            return true;
        }
        p.velocity += p.accel * dt;
        let step = p.velocity * dt;
        if let (Some(bounce), Some(solid)) = (p.bounce, solid) {
            let t = solid.sweep(p.at, p.at + step, Vec3::ZERO);
            if t.fraction < 1. {
                p.at += step * t.fraction + t.normal * 0.1;
                p.velocity = (p.velocity - 2. * p.velocity.dot(t.normal) * t.normal) * bounce;
                if let Some(look) = p.mark.as_ref().filter(|_| p.marks > 0) {
                    p.marks -= 1;
                    marks.push((look.clone(), p.at, t.normal, p.color));
                }
                return true;
            }
        }
        p.at += step;
        true
    });
    particles.extend(given_off);
    world.fx.particles = particles;
    // In the colour of what left them: the bugs' splats are white images.
    for (look, at, normal, color) in marks {
        mark_colored(world, &look.0, look.1, at, normal, color);
    }
}

impl Particle {
    fn draw(&self, now: f32, out: &mut Vec<Draw>) {
        if self.born > now {
            return;
        }
        let age = now - self.born;
        let life = (self.dies - self.born).max(0.001);
        let mut alpha = self.alpha;
        if let Some(after) = self.fade_after {
            if age > after {
                alpha *= 1. - ((age - after) / (life - after).max(0.001)).clamp(0., 1.);
            }
        }
        if self.fade_in > 0. {
            alpha *= (age / self.fade_in).clamp(0., 1.);
        }
        // Scale changes by `scalerate` of its first size a second (assumed); `scaleupdown` grows
        // to its size and back over its life.
        let mut scale = (self.scale * (1. + self.scale_rate * (age - self.scale_delay).max(0.))).max(0.);
        if self.scale_updown {
            scale *= (age / life * std::f32::consts::PI).sin();
        }
        let c = (self.color.clamp(Vec3::ZERO, Vec3::ONE) * 255.).as_uvec3();
        let color = [c.x as u8, c.y as u8, c.z as u8, (alpha.clamp(0., 1.) * 255.) as u8];
        let Some(piece) = &self.piece else {
            let shape = Shape::Sprite { center: self.at, scale, absolute: self.absolute, roll: self.roll + self.roll_rate * age, facing: self.facing };
            out.push(Draw { shader: self.shader.clone(), shape, color });
            return;
        };
        let way = self.velocity.try_normalize().filter(|_| self.align);
        if let (Some(size), Some(way)) = (piece.splinter, way) {
            let half = way * size.x * scale * 0.5;
            out.push(Draw { shader: self.shader.clone(), shape: Shape::Streak { tail: self.at - half, head: self.at + half, width: size.y * scale }, color });
            return;
        }
        let angles = self.angles + self.spin * age;
        let mut turn = Quat::from_rotation_z(angles.y.to_radians()) * Quat::from_rotation_y(angles.x.to_radians()) * Quat::from_rotation_x(angles.z.to_radians());
        if let Some(way) = way.or(self.facing.filter(|_| self.align)) {
            turn = facing_axes(way) * Quat::from_rotation_x(angles.z.to_radians());
        }
        for (surface, look) in piece.surfaces.iter().enumerate() {
            out.push(Draw { shader: look.shader.clone(), shape: Shape::Piece { piece: piece.clone(), surface, at: self.at, turn, scale }, color });
        }
    }
}

/// What to draw: in the world, and over the hands.
pub fn draws(world: &World) -> (Vec<Draw>, Vec<Draw>) {
    let now = world.time;
    let (mut scene, mut over) = (Vec::new(), Vec::new());
    for p in &world.fx.particles {
        p.draw(now, if p.overlay { &mut over } else { &mut scene });
    }
    for b in &world.fx.beams {
        let alpha = if b.fade { 1. - ((now - b.born) / (b.dies - b.born).max(0.001)).clamp(0., 1.) } else { 1. };
        scene.push(Draw { shader: b.shader.clone(), shape: Shape::Beam { from: b.from, to: b.to, width: b.width }, color: [255, 255, 255, (alpha * 255.) as u8] });
    }
    world.fx.tubes.iter().for_each(|t| t.draw(&mut scene));
    super::weather::draws(world, &mut scene);
    (scene, over)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_splinter_lies_along_the_way_it_travels() {
        let mut world = World::default();
        let spawn = Spawn { shader: "spark".into(), align: true, piece: Some(Rc::new(Piece { splinter: Some(vec2(20., 2.)), ..Default::default() })), velocity: Pick::fixed(100.), ..Default::default() };
        let frame = Frame { at: Vec3::ZERO, axes: facing_axes(Vec3::Y), size: 1. };
        spawn_particles(&mut world, &spawn, frame, None, false, None);
        let (scene, _) = draws(&world);
        let Shape::Streak { tail, head, width } = scene[0].shape else { panic!("not a streak") };
        assert!((tail - vec3(0., -10., 0.)).length() < 0.01 && (head - vec3(0., 10., 0.)).length() < 0.01 && width == 2.);
    }

    /// Bugs and lurkers throw out chunks that spray as they fly.
    #[test]
    fn a_chunk_is_drawn_as_its_model_and_gives_off_its_spray() {
        let look = Look { shader: "flesh".into(), vertices: vec![(Vec3::ZERO, Vec2::ZERO); 3], indices: vec![0, 1, 2] };
        let trail = Spawn { shader: "spray".into(), spawn_rate: 10., ..Default::default() };
        let piece = Rc::new(Piece { surfaces: vec![look], trails: vec![trail], ..Default::default() });
        let mut world = World::default();
        let spawn = Spawn { shader: "flesh".into(), piece: Some(piece), scale_rate: -1., scale_delay: 0.5, life: Pick::fixed(9.), ..Default::default() };
        spawn_particles(&mut world, &spawn, Frame { at: Vec3::Z, axes: Quat::IDENTITY, size: 1. }, None, false, None);
        world.time = 0.25;
        tick(&mut world, None, 0.25);
        let (scene, _) = draws(&world);
        assert!(matches!(scene[0].shape, Shape::Piece { scale: 1., .. }), "no smaller before its delay is over");
        assert_eq!(scene.iter().filter(|d| d.shader == "spray").count(), 2);
    }

    #[test]
    fn a_chunk_leaves_no_more_splats_than_it_may_where_it_bounces() {
        let solid = Solid::fixture(&[(vec3(-500., -500., -10.), vec3(500., 500., 0.))]);
        let mut world = World::default();
        let spawn = Spawn { shader: "bit".into(), collision: true, bounce: 0.9, velocity: Pick::fixed(200.), accel: vec3(0., 0., -800.), life: Pick::fixed(9.), marks: 2, mark_shader: "splat".into(), mark_radius: 6., color: Vec3::X, ..Default::default() };
        spawn_particles(&mut world, &spawn, Frame { at: Vec3::Z * 20., axes: facing_axes(Vec3::NEG_Z), size: 1. }, None, false, None);
        for _ in 0..120 {
            world.time += 0.025;
            tick(&mut world, Some(&solid), 0.025);
        }
        let (scene, _) = draws(&world);
        let splats = scene.iter().filter(|d| d.shader == "splat").map(|d| d.color[..3].to_vec()).collect::<Vec<_>>();
        assert_eq!(splats, [[255, 0, 0]; 2], "in its own colour");
    }

    #[test]
    fn a_lasting_effect_out_of_sight_or_hidden_gives_nothing_off() {
        let mut rig = crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]);
        rig.effect = true;
        let mut world = World::default();
        let id = world.add_named(super::super::world::Ent { class: "effect".into(), actor: Some(Box::new(Actor::new(Rc::new(rig), 1.))), ..Default::default() });
        let spawn = Rc::new(Spawn { shader: "steam".into(), spawn_rate: 100., life: Pick::fixed(9.), ..Default::default() });
        world.fx.emitters.push(Emitter { name: "steam".into(), owner: Owner::Ent(id), tag: None, kind: "originemitter".into(), spawn, on: true, due: 0., glow: 0. });
        world.time = 1.;
        look(&mut world, |_, _| false);
        tick(&mut world, None, 0.1);
        assert!(world.fx.particles.is_empty(), "out of sight");
        world.time = 2.;
        look(&mut world, |_, _| true);
        world.ents[id].hidden = true;
        tick(&mut world, None, 0.1);
        assert!(world.fx.particles.is_empty(), "hidden by a script");
        world.ents[id].hidden = false;
        tick(&mut world, None, 0.1);
        assert!(!world.fx.particles.is_empty());
    }

    #[test]
    fn an_explosion_throws_out_its_beams_and_they_go() {
        let mut world = World::default();
        let spawn = Spawn { count: 3, beam_shader: "fire".into(), beam_length: 50., life: Pick::fixed(0.5), ..Default::default() };
        beams_out(&mut world, &spawn, Frame { at: Vec3::Z, axes: facing_axes(Vec3::Y), size: 2. }, 2.);
        assert_eq!(world.fx.beams.len(), 3);
        assert!((world.fx.beams[0].to - vec3(0., 100., 1.)).length() < 0.01);
        world.time = 1.;
        tick(&mut world, None, 0.05);
        assert!(world.fx.beams.is_empty());
    }

    #[test]
    fn an_alias_with_no_entry_picks_among_its_numbered_ones() {
        let mut aliases = BTreeMap::new();
        aliases.insert("snd_wrist1".to_owned(), vec!["a.wav".to_owned()]);
        aliases.insert("snd_wrist2".to_owned(), vec!["a.wav".to_owned()]);
        aliases.insert("snd_wristx".to_owned(), vec!["b.wav".to_owned()]);
        assert_eq!(alias(&aliases, "snd_wrist").as_deref(), Some("a.wav"));
        assert_eq!(alias(&aliases, "sound/x.wav").as_deref(), Some("sound/x.wav"));
        assert_eq!(alias(&aliases, "snd_none"), None);
    }
    /// m1l3's boss is drawn 1.4 times as large in his scenes, and explosions are sized by their
    /// spawner: what they give off grows with them.
    #[test]
    fn an_effect_is_as_large_as_what_gives_it_off() {
        let mut w = World::default();
        let one = |v: f32| Pick { low: v, high: v, ..Default::default() };
        let spawn = Spawn { shader: "x".into(), count: 1, life: one(1.), scale: one(2.), offset: [one(3.), one(0.), one(0.)], velocity: one(10.), ..Default::default() };
        spawn_particles(&mut w, &spawn, Frame { at: Vec3::ZERO, axes: Quat::IDENTITY, size: 3. }, None, false, None);
        let p = &w.fx.particles[0];
        assert_eq!((p.scale, p.at.x, p.velocity.x), (6., 9., 30.));
    }

    #[test]
    fn a_transporter_and_a_fade_take_the_times_their_data_gives() {
        let mut world = World::default();
        let mut assets = Assets::fixture();
        world.gameplay = Rc::new(crate::arena::gameplay::Gameplay::parse(
            "OBJECT TransportInBorg DisplayEffects\n{\n float EffectTime 1\n float TransportTime 2\n string ShaderName transport-borg\n}\nOBJECT FadeInSlow DisplayEffects\n{\n float FadeTime 2.5\n}\n",
        ));
        let id = world.add_named(super::super::world::Ent { alpha: Some(0.), ..Default::default() });
        display_effect(&mut world, &mut assets, id, "TransportIn", "Borg");
        let beam = world.ents[id].beam.clone().unwrap();
        assert_eq!(beam.shader, "transport-borg");
        let strengths = [0., 0.5, 1., 2., 3., 9.].map(|t| beam.strength(t));
        assert_eq!(strengths, [0., 0.5, 1., 0.5, 0., 0.]);
        let (from, to, start, time) = world.ents[id].alpha_fade.unwrap();
        assert_eq!((from, to), (0., 1.));
        assert!((start + time - 1.).abs() < 1e-4, "the body is there once the beam has gathered");

        display_effect(&mut world, &mut assets, id, "FadeIn", "Slow");
        assert_eq!(world.ents[id].alpha_fade, Some((0., 1., 0., 2.5)), "m10l1's informant uncloaks");
        display_effect(&mut world, &mut assets, id, "FadeIn", "Nonsense");
        assert_eq!(world.ents[id].alpha_fade, Some((0., 1., 0., 2.5)));
    }
}
