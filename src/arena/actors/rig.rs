//! A character as data: its skeleton, every clip it may play and the events on them, facial
//! morph targets and what its definition asks for when it spawns. Clips load on first use.
use crate::arena::models;
use crate::assets::Assets;
use crate::skeletal::{Animation, Bone, Frame, Skeleton, Transform};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// When an event on a clip goes off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    First,
    /// Once, as the clip is entered; not again as a looping clip comes round.
    Entry,
    Last,
    /// When the clip is left, whether it finished or something else replaced it.
    Exit,
    Every,
    Frame(u32),
}

/// The lines of a `( ... )` block that follows a command: a temporary model's or an emitter's
/// settings, one line each.
pub type Block = Rc<Vec<Vec<String>>>;

#[derive(Clone, Debug)]
pub struct ClipEvent {
    pub when: When,
    pub command: String,
    pub args: Vec<String>,
    pub block: Option<Block>,
}

/// An emitter a definition sets up in `init { client { ... } }`, such as `tagbeamemitter
/// tag_barrel phaserbeam ( ... )`: the command, its arguments and its settings.
#[derive(Clone, Debug)]
pub struct EmitterDef {
    pub kind: String,
    pub args: Vec<String>,
    pub block: Block,
}

#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub file: String,
    pub events: Vec<ClipEvent>,
    /// `deltadriven`-style clips move the actor by the travel stored in their frames.
    pub crossblend: Option<f32>,
}

/// One `.skm`: for each vertex of the mesh file its morph vertex, and each target's offsets.
#[derive(Default)]
pub struct Morphs {
    pub vertex: Vec<u32>,
    pub count: usize,
    pub targets: BTreeMap<String, Vec<(u32, Vec3)>>,
}

impl Morphs {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let int = |at: usize| -> Result<usize> {
            let bytes = data.get(at..at + 4).context("Morph file is cut short")?;
            let value = i32::from_le_bytes(bytes.try_into()?);
            ensure!(value >= 0, "Negative value in morph file");
            Ok(value as usize)
        };
        let float = |at: usize| -> Result<f32> {
            let bytes = data.get(at..at + 4).context("Morph file is cut short")?;
            Ok(f32::from_le_bytes(bytes.try_into()?))
        };
        ensure!(data.get(0..4) == Some(b"MRPH".as_slice()), "Expected a morph file");
        let (vertices, targets, table, headers) = (int(72)?, int(76)?, int(80)?, int(84)?);
        ensure!(vertices < 200_000 && targets < 1024, "Implausible morph counts");
        let mut result = Self::default();
        // A vertex no target moves is marked -1; it keeps `u32::MAX`, which finds no delta.
        for v in 0..vertices {
            let bytes = data.get(table + v * 4..table + v * 4 + 4).context("Morph file is cut short")?;
            let id = i32::from_le_bytes(bytes.try_into()?);
            let id = if id < 0 { u32::MAX } else { id as u32 };
            if id != u32::MAX {
                result.count = result.count.max(id as usize + 1);
            }
            result.vertex.push(id);
        }
        for t in 0..targets {
            let header = headers + t * 72;
            let name = data.get(header..header + 64).context("Morph target header")?;
            let end = name.iter().position(|b| *b == 0).unwrap_or(64);
            let name = String::from_utf8_lossy(&name[..end]).to_ascii_lowercase();
            let (rows, start) = (int(header + 64)?, int(header + 68)?);
            ensure!(rows < 200_000, "Implausible morph rows");
            let mut list = Vec::with_capacity(rows);
            for r in 0..rows {
                let p = start + r * 16;
                let id = int(p)? as u32;
                ensure!((id as usize) < result.count.max(1), "Morph row out of range");
                list.push((id, vec3(float(p + 4)?, float(p + 8)?, float(p + 12)?)));
            }
            result.targets.insert(name, list);
        }
        Ok(result)
    }
}

pub struct Rig {
    pub path: String,
    pub dir: String,
    pub skeleton: Skeleton,
    pub scale: f32,
    pub skins: BTreeMap<String, String>,
    pub clips: BTreeMap<String, Clip>,
    /// Indexes into the skeleton's surfaces that are drawn.
    pub drawn: Vec<usize>,
    /// For each skeleton surface: which morph file, and where its vertices start in that file.
    pub surface_morphs: Vec<Option<(usize, usize)>>,
    pub morphs: Vec<Morphs>,
    pub expressions: BTreeMap<String, Vec<(String, f32)>>,
    pub aliases: BTreeMap<String, Vec<String>>,
    /// `init { server { ... } }`, in order, for the spawn to run like commands.
    pub server: Vec<(String, Vec<String>)>,
    pub emitters: Vec<EmitterDef>,
    pub classname: String,
    /// It draws nothing itself, only what its clips and emitters give off (`load_effect`).
    pub effect: bool,
    pub offset: Vec3,
    /// Bones the torso may drive on its own: the spine and all it carries.
    pub upper: Vec<bool>,
    pub head: Option<usize>,
    loaded: RefCell<BTreeMap<String, Option<Rc<Animation>>>>,
}

/// What the line-based sections of a definition say. The tokeniser behind `models::parse` loses
/// line ends, and these sections need them: arguments run to the end of the line.
#[derive(Default)]
pub struct Sections {
    pub clips: BTreeMap<String, Clip>,
    pub expressions: BTreeMap<String, Vec<(String, f32)>>,
    pub aliases: BTreeMap<String, Vec<String>>,
    pub server: Vec<(String, Vec<String>)>,
    pub emitters: Vec<EmitterDef>,
    pub morphfile: Option<String>,
    pub replacement_morphs: BTreeMap<String, String>,
    pub path: String,
}

fn words(line: &str) -> Vec<String> {
    let line = line.split("//").next().unwrap_or("");
    crate::bsp::tokens(line).unwrap_or_default()
}

fn clean(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches('/').to_ascii_lowercase()
}

/// Lines are read with a stack of block names, as a block's name sits on the line before its
/// brace and a brace may share a line with neither.
pub fn sections(text: &str) -> Sections {
    let mut out = Sections::default();
    let mut stack: Vec<String> = Vec::new();
    let mut last = String::new();
    let mut clip: Option<String> = None;
    let mut expression: Option<String> = None;
    // A `( ... )` block belongs to the event or emitter on the line before it.
    enum Owner {
        Event(String, usize),
        Emitter(usize),
    }
    let mut owner: Option<Owner> = None;
    let mut block: Option<Vec<Vec<String>>> = None;
    for raw in text.lines() {
        let tokens = words(raw);
        if tokens.is_empty() {
            continue;
        }
        if tokens[0] == "(" || block.is_some() {
            let lines = block.get_or_insert_with(Vec::new);
            let line = tokens.iter().filter(|t| *t != "(" && *t != ")").cloned().collect::<Vec<_>>();
            if !line.is_empty() {
                lines.push(line);
            }
            if tokens.iter().any(|t| t == ")") {
                let lines = Rc::new(block.take().unwrap_or_default());
                match owner.take() {
                    Some(Owner::Event(name, at)) => {
                        if let Some(event) = out.clips.get_mut(&name).and_then(|c| c.events.get_mut(at)) {
                            event.block = Some(lines);
                        }
                    }
                    Some(Owner::Emitter(at)) => out.emitters[at].block = lines,
                    None => {}
                }
            }
            continue;
        }
        owner = None;
        let (mut body, mut opens, mut closes) = (Vec::new(), 0, 0);
        for t in tokens {
            match t.as_str() {
                "{" => opens += 1,
                "}" => closes += 1,
                _ => body.push(t),
            }
        }
        let top = stack.first().map(String::as_str).unwrap_or("");
        let depth = stack.len();
        if !body.is_empty() {
            let word = body[0].to_ascii_lowercase();
            match top {
                "setup" if depth == 1 => match word.as_str() {
                    "path" if body.len() > 1 => out.path = clean(&body[1]),
                    "morphfile" if body.len() > 1 => out.morphfile = Some(clean(&body[1])),
                    "replacesurface" if body.len() > 4 => {
                        out.replacement_morphs.insert(body[2].to_ascii_lowercase(), clean(&body[4]));
                    }
                    _ => {}
                },
                "init" if stack.get(1).is_some_and(|s| s == "server") => {
                    out.server.push((word.clone(), body[1..].to_vec()));
                }
                "init" if stack.get(1).is_some_and(|s| s == "client") => {
                    if word == "aliascache" || word == "alias" {
                        if body.len() > 2 {
                            out.aliases.entry(body[1].to_ascii_lowercase()).or_default().push(clean(&body[2]));
                        }
                    } else if word.ends_with("emitter") {
                        out.emitters.push(EmitterDef { kind: word.clone(), args: body[1..].to_vec(), block: Rc::default() });
                        owner = Some(Owner::Emitter(out.emitters.len() - 1));
                    }
                }
                "animations" if depth == 1 && body.len() >= 2 => {
                    let lower = body[1].to_ascii_lowercase();
                    if lower.ends_with(".ska") || lower.ends_with(".tan") {
                        let name = word.clone();
                        let crossblend = body
                            .iter()
                            .position(|w| w.eq_ignore_ascii_case("crossblend"))
                            .and_then(|i| body.get(i + 1))
                            .and_then(|v| v.parse().ok());
                        out.clips.insert(name.clone(), Clip { file: clean(&body[1]), events: Vec::new(), crossblend });
                        clip = Some(name);
                    }
                }
                "animations" if depth >= 3 && body.len() >= 2 => {
                    let when = match word.as_str() {
                        "first" | "start" => Some(When::First),
                        "entry" => Some(When::Entry),
                        "last" | "end" => Some(When::Last),
                        "exit" => Some(When::Exit),
                        "every" => Some(When::Every),
                        w => w.parse().ok().map(When::Frame),
                    };
                    if let (Some(when), Some(name)) = (when, clip.as_ref()) {
                        if let Some(slot) = out.clips.get_mut(name) {
                            slot.events.push(ClipEvent {
                                when,
                                command: body[1].to_ascii_lowercase(),
                                args: body[2..].to_vec(),
                                block: None,
                            });
                            owner = Some(Owner::Event(name.clone(), slot.events.len() - 1));
                        }
                    }
                }
                "expressions" if depth == 1 => expression = Some(word.clone()),
                "expressions" if depth == 2 && body.len() >= 2 => {
                    if let Some(name) = &expression {
                        out.expressions
                            .entry(name.clone())
                            .or_default()
                            .push((word.clone(), body[1].parse::<f32>().unwrap_or(100.) / 100.));
                    }
                }
                _ => {}
            }
            last = body[0].to_ascii_lowercase();
        }
        for _ in 0..opens {
            stack.push(std::mem::take(&mut last));
        }
        for _ in 0..closes {
            stack.pop();
        }
    }
    out
}

impl Rig {
    /// `None` when the definition has no skeleton, or draws nothing of its own.
    pub fn load(assets: &mut Assets, path: &str) -> Result<Option<Self>> {
        let text = models::expand(assets, path)?;
        let parsed = models::parse(&text).with_context(|| format!("Definition {path}"))?;
        let Some(file) = parsed.skeleton.clone() else { return Ok(None) };
        let facts = crate::decorations::model_facts(&text).ok();
        if facts.as_ref().is_some_and(|f| f.invisible) {
            return Ok(None);
        }
        let skeleton = models::skeleton_for(assets, &parsed, &file)?;
        let found = sections(&text);
        let hidden = facts.as_ref().map(|f| f.hidden.clone()).unwrap_or_default();
        let drawn = skeleton
            .surfaces
            .iter()
            .enumerate()
            .filter(|(_, s)| !hidden.contains("all") && !hidden.contains(&s.name))
            .filter(|(_, s)| parsed.skins.contains_key(&s.name) || parsed.skins.contains_key("all"))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        // A character with nothing of its own to draw still lives (the m7l1b creature, seen only by
        // the crates on its bones).
        let actor = found.server.iter().any(|(c, a)| c == "classname" && a.first().is_some_and(|v| v.eq_ignore_ascii_case("actor")));
        if drawn.is_empty() && !actor {
            return Ok(None);
        }
        let mut morphs = Vec::new();
        let mut surface_morphs = vec![None; skeleton.surfaces.len()];
        let read = |assets: &mut Assets, file: &str| -> Option<Morphs> {
            let path = if file.contains('/') { file.to_owned() } else { format!("{}/{file}", parsed.path) };
            assets.read(&path).ok().and_then(|d| Morphs::parse(&d).ok())
        };
        // The base morph file numbers the vertices of the base mesh file, surface after surface.
        if let Some(set) = found.morphfile.as_deref().and_then(|f| read(assets, f)) {
            let base = models::read_any(assets, &parsed.path, &file).ok().and_then(|d| Skeleton::parse(&d).ok());
            if let Some(base) = base {
                let mut start = 0;
                for s in &base.surfaces {
                    if let Some(at) = skeleton.surfaces.iter().position(|x| x.name == s.name) {
                        if skeleton.surfaces[at].vertices.len() == s.vertices.len() {
                            surface_morphs[at] = Some((morphs.len(), start));
                        }
                    }
                    start += s.vertices.len();
                }
                morphs.push(set);
            }
        }
        // A replaced mesh brings its own morph file, numbered by its own mesh file.
        for (old, new, source) in &parsed.replacements {
            let Some(morph) = found.replacement_morphs.get(new) else { continue };
            let Some(at) = skeleton.surfaces.iter().position(|s| s.name == *old) else { continue };
            let Some(set) = read(assets, morph) else {
                surface_morphs[at] = None;
                continue;
            };
            let Some(mesh) = assets.read(source).ok().and_then(|d| Skeleton::parse(&d).ok()) else { continue };
            let mut start = 0;
            for s in &mesh.surfaces {
                if s.name == *new {
                    surface_morphs[at] = Some((morphs.len(), start));
                    break;
                }
                start += s.vertices.len();
            }
            morphs.push(set);
        }
        // A clip file is relative to its block's folder, already resolved by the first parser.
        let mut clips = found.clips;
        for (name, file) in &parsed.animations {
            clips.entry(name.clone()).or_default().file = file.clone();
        }
        clips.retain(|_, c| !c.file.is_empty() && c.file.ends_with(".ska"));
        let mut upper = vec![false; skeleton.bones.len()];
        for (i, bone) in skeleton.bones.iter().enumerate() {
            upper[i] = bone.name.eq_ignore_ascii_case("Bip01 Spine1") || bone.parent.is_some_and(|p| upper[p]);
        }
        let head = skeleton.bones.iter().position(|b| b.name.eq_ignore_ascii_case("Bip01 Head"));
        let classname = found
            .server
            .iter()
            .rev()
            .find(|(c, a)| c == "classname" && !a.is_empty())
            .map(|(_, a)| a[0].to_ascii_lowercase())
            .unwrap_or_default();
        Ok(Some(Self {
            path: path.to_owned(),
            dir: parsed.path.clone(),
            scale: parsed.scale,
            skins: parsed.skins,
            clips,
            drawn,
            surface_morphs,
            morphs,
            expressions: found.expressions,
            aliases: found.aliases,
            server: found.server,
            emitters: found.emitters,
            classname,
            effect: false,
            offset: facts.map_or(Vec3::ZERO, |f| f.offset),
            upper,
            head,
            skeleton,
            loaded: RefCell::default(),
        }))
    }
    /// An effect: a definition whose clips are vertex clips (`.tan`) it doesn't draw, there for their
    /// length, their tags and the events on them (explosions, sparks, beams). Its tags stand as
    /// bones with no parent. `None` when it has a skeleton, draws something, or gives nothing off.
    pub fn load_effect(assets: &mut Assets, path: &str) -> Result<Option<Self>> {
        let text = models::expand(assets, path)?;
        let parsed = models::parse(&text).with_context(|| format!("Definition {path}"))?;
        let found = sections(&text);
        if parsed.skeleton.is_some() {
            return Ok(None);
        }
        // An actor that hides itself is there for its health alone: the gauges a script fills or
        // empties (m5l2c's progress, m6-exterior's ship).
        let says = |command: &str| found.server.iter().rev().find(|(c, _)| c == command);
        let gauge = says("hide").is_some() && says("classname").and_then(|(_, a)| a.first()).is_some_and(|c| c.eq_ignore_ascii_case("actor"));
        if !gauge {
            if found.emitters.is_empty() && found.clips.values().all(|c| c.events.is_empty()) {
                return Ok(None);
            }
            if !crate::decorations::model_facts(&text).is_ok_and(|f| f.invisible || f.hidden.contains("all")) {
                return Ok(None);
            }
        }
        let mut clips = found.clips;
        let mut read = Vec::new();
        for (name, file) in parsed.animations.iter().filter(|(_, file)| file.ends_with(".tan")) {
            let bytes = models::read_any(assets, &parsed.path, file)?;
            let (frames, frame_time) = crate::tan::Model::timing(&bytes).with_context(|| format!("TAN {file}"))?;
            let (at, turns) = crate::tan::Model::parse(&bytes).map(|m| (m.tags, m.tag_rotations)).unwrap_or_default();
            clips.entry(name.clone()).or_default().file = file.clone();
            read.push((name.clone(), frames, frame_time, at, turns));
        }
        clips.retain(|_, c| c.file.ends_with(".tan"));
        let tags = read.iter().flat_map(|(_, _, _, at, _)| at.keys().cloned()).collect::<std::collections::BTreeSet<_>>();
        let rest = Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO };
        let loaded = read
            .into_iter()
            .map(|(name, count, frame_time, places, turns)| {
                let pose = |f: usize| {
                    tags.iter()
                        .map(|tag| match (places.get(tag).and_then(|t| t.get(f)), turns.get(tag).and_then(|t| t.get(f))) {
                            (Some(at), Some(turn)) => Transform { rotation: *turn, translation: *at },
                            _ => rest,
                        })
                        .collect()
                };
                let frames = (0..count).map(|f| Frame { pose: pose(f), delta: Vec3::ZERO, min: Vec3::ZERO, max: Vec3::ZERO }).collect();
                (name, Some(Rc::new(Animation { frames, frame_time, distance: 0. })))
            })
            .collect::<BTreeMap<_, _>>();
        let classname = found.server.iter().rev().find(|(c, a)| c == "classname" && !a.is_empty()).map(|(_, a)| a[0].to_ascii_lowercase()).unwrap_or_default();
        Ok(Some(Self {
            path: path.to_owned(),
            dir: parsed.path.clone(),
            scale: parsed.scale,
            skins: parsed.skins,
            clips,
            drawn: Vec::new(),
            surface_morphs: Vec::new(),
            morphs: Vec::new(),
            expressions: BTreeMap::new(),
            aliases: found.aliases,
            server: found.server,
            emitters: found.emitters,
            classname,
            effect: !gauge,
            offset: Vec3::ZERO,
            upper: vec![false; tags.len()],
            head: None,
            skeleton: Skeleton { bones: tags.iter().map(|t| Bone { parent: None, name: t.clone() }).collect(), surfaces: Vec::new() },
            loaded: RefCell::new(loaded),
        }))
    }
    /// An actor with no body, there for its health and the bar that shows it.
    pub fn is_gauge(&self) -> bool {
        self.is_actor() && !self.effect && self.skeleton.bones.is_empty() && self.skeleton.surfaces.is_empty()
    }
    /// An effect that is over once its clip has played: an explosion, or one sent to the game's
    /// client a single time (`svflags +sendonce`).
    pub fn once(&self) -> bool {
        self.effect && (self.classname == "explosion" || self.server.iter().any(|(c, a)| c == "svflags" && a.iter().any(|w| w.eq_ignore_ascii_case("+sendonce"))))
    }
    /// A clip's frames, read the first time anything asks. A name that isn't there, or a file
    /// that can't be read, is remembered, so it costs one attempt.
    pub fn clip(&self, assets: &mut Assets, name: &str) -> Option<Rc<Animation>> {
        let key = name.to_ascii_lowercase();
        if let Some(found) = self.loaded.borrow().get(&key) {
            return found.clone();
        }
        let found = self.clips.get(&key).and_then(|clip| {
            let bytes = models::read_any(assets, &self.dir, &clip.file).ok()?;
            let parsed = if bytes.get(4..8) == Some(&4i32.to_le_bytes()) {
                Animation::parse_named(&bytes, &self.skeleton.bones)
            } else {
                Animation::parse(&bytes, self.skeleton.bones.len())
            };
            parsed.ok().filter(|a| !a.frames.is_empty()).map(Rc::new)
        });
        self.loaded.borrow_mut().insert(key, found.clone());
        found
    }
    pub fn is_actor(&self) -> bool {
        self.classname == "actor"
    }
}

#[cfg(test)]
impl Rig {
    /// One bone, one triangle on it at height 1, and clips of a given length by name.
    pub fn fixture(clips: &[(&str, usize)]) -> Self {
        use crate::skeletal::{SkinVertex, Surface, Weight};
        let bone = Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO };
        let vertex = |x: f32| SkinVertex {
            uv: Vec2::ZERO,
            weights: vec![Weight { bone: 0, amount: 1., offset: vec3(x, 0., 1.) }],
        };
        let mut rig = Self {
            path: "fixture".into(),
            dir: String::new(),
            skeleton: Skeleton {
                bones: vec![Bone { parent: None, name: "Bip01 Head".into() }],
                surfaces: vec![Surface { name: "s".into(), vertices: vec![vertex(0.), vertex(1.), vertex(2.)], indices: vec![0, 1, 2] }],
            },
            scale: 1.,
            skins: BTreeMap::new(),
            clips: BTreeMap::new(),
            drawn: vec![0],
            surface_morphs: vec![None],
            morphs: Vec::new(),
            expressions: BTreeMap::new(),
            aliases: BTreeMap::new(),
            server: Vec::new(),
            emitters: Vec::new(),
            classname: "actor".into(),
            effect: false,
            offset: Vec3::ZERO,
            upper: vec![false],
            head: None,
            loaded: RefCell::default(),
        };
        for (name, frames) in clips {
            let way = if name.contains("left") { Vec3::Y } else if name.contains("right") { -Vec3::Y } else { Vec3::X };
            let animation = Animation {
                frames: (0..*frames)
                    .map(|_| Frame { pose: vec![bone], delta: way * 5., min: Vec3::ZERO, max: Vec3::ZERO })
                    .collect(),
                frame_time: 0.05,
                distance: 0.,
            };
            rig.clips.insert((*name).to_owned(), Clip { file: format!("{name}.ska"), ..Clip::default() });
            rig.loaded.borrow_mut().insert((*name).to_owned(), Some(Rc::new(animation)));
        }
        rig
    }
}

/// Where a clip's own stored travel takes it each second, in the body's own directions (x ahead,
/// y to its left).
pub fn travel(animation: &Animation) -> Vec3 {
    animation.frames.iter().map(|f| f.delta).sum::<Vec3>() / animation.duration().max(0.001)
}

/// Units a second a clip's own stored travel moves it.
pub fn travel_speed(animation: &Animation) -> f32 {
    let travel: f32 = animation.frames.iter().map(|f| f.delta.length()).sum();
    travel / animation.duration().max(0.001)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_keep_clip_events_and_spawn_commands() {
        let text = "init\n{\n server\n {\n classname Actor\n health 50 // comment\n }\n client\n {\n aliascache sndx sound/a.wav\n }\n}\n\
animations models/x\n{\n walk walk.ska crossblend 0.5\n {\n client\n {\n 6 footstepsound 1 0.5 200\n first sound sndx\n }\n }\n run run.ska\n}\n\
expressions\n{\n exp_a\n {\n MORPH_B 50\n }\n}\n";
        let s = sections(text);
        assert_eq!(s.server[0], ("classname".to_owned(), vec!["Actor".to_owned()]));
        assert_eq!(s.server[1], ("health".to_owned(), vec!["50".to_owned()]));
        assert_eq!(s.aliases["sndx"], ["sound/a.wav"]);
        let walk = &s.clips["walk"];
        assert_eq!(walk.crossblend, Some(0.5));
        assert_eq!(walk.events[0].when, When::Frame(6));
        assert_eq!(walk.events[0].command, "footstepsound");
        assert_eq!(walk.events[1].when, When::First);
        assert!(s.clips["run"].events.is_empty());
        assert_eq!(s.expressions["exp_a"], [("morph_b".to_owned(), 0.5)]);
    }

    #[test]
    fn a_morph_file_gives_vertex_ids_and_target_offsets() {
        let mut d = vec![0u8; 72];
        d[..4].copy_from_slice(b"MRPH");
        let push = |d: &mut Vec<u8>, v: i32| d.extend_from_slice(&v.to_le_bytes());
        push(&mut d, 2); // vertices
        push(&mut d, 1); // targets
        push(&mut d, 88);
        push(&mut d, 96);
        push(&mut d, 1); // table: vertex 0 is morph vertex 1
        push(&mut d, 0);
        let mut name = [0u8; 64];
        name[..5].copy_from_slice(b"MORPH");
        d.extend_from_slice(&name);
        push(&mut d, 1);
        push(&mut d, 168);
        push(&mut d, 1);
        for f in [1f32, 2., 3.] {
            d.extend_from_slice(&f.to_le_bytes());
        }
        let m = Morphs::parse(&d).unwrap();
        assert_eq!(m.vertex, [1, 0]);
        assert_eq!(m.count, 2);
        assert_eq!(m.targets["morph"], [(1, vec3(1., 2., 3.))]);
    }

    #[test]
    fn vertices_no_target_moves_are_kept_not_refused() {
        let mut d = vec![0u8; 72];
        d[..4].copy_from_slice(b"MRPH");
        let push = |d: &mut Vec<u8>, v: i32| d.extend_from_slice(&v.to_le_bytes());
        for v in [2, 0, 88, 96, -1, 0] {
            push(&mut d, v);
        }
        let m = Morphs::parse(&d).unwrap();
        assert_eq!(m.vertex, [u32::MAX, 0]);
        assert_eq!(m.count, 1);
    }

    #[test]
    fn a_broken_morph_file_is_refused_not_trusted() {
        assert!(Morphs::parse(b"NOPE").is_err());
        let mut d = vec![0u8; 88];
        d[..4].copy_from_slice(b"MRPH");
        d[72..76].copy_from_slice(&5i32.to_le_bytes());
        d[80..84].copy_from_slice(&80000i32.to_le_bytes());
        assert!(Morphs::parse(&d).is_err());
    }
}
