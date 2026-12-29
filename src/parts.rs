//! Models made of rigid parts, as Quake III Arena and its relatives use them: MD3 (`md3`) keeps
//! every frame's vertices, MDR (`mdr`) moves its vertices by bones. A model has named tags, each a
//! place and a turn at every frame, and another model is fixed to one: a head to a body, a weapon
//! to a hand. Both formats were worked out from the data and published descriptions.
//!
//! Use:
//! - `Model::load` reads a model by name, whichever of the two it is;
//! - `Skin::load` reads which material each surface wears; without one a surface wears its own;
//! - a `Pose` is a frame, or a blend of two; `Clip` finds the pose of a named clip at a time;
//! - `Model::tag` is where a tag is in a pose;
//! - `Assembly` joins parts by their tags, and `Assembly::places` says where each of them is;
//! - `render::Scene::add_parts` draws an assembly wherever the world says its entity stands.
pub mod md3;
pub mod mdr;
use crate::{assets::Assets, skeletal::Transform};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use std::{collections::BTreeMap, rc::Rc};

/// Between two frames: `blend` 0 is `from`, 1 is `to`. A frame past the last counts as the last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub from: usize,
    pub to: usize,
    pub blend: f32,
}
impl Pose {
    pub fn still(frame: usize) -> Self {
        Self { from: frame, to: frame, blend: 0. }
    }
}

pub struct Surface {
    /// In lower case, as skins name it.
    pub name: String,
    /// The materials the file names, usually one; a few effects have one for each step.
    pub shaders: Vec<String>,
    pub uv: Vec<Vec2>,
    pub indices: Vec<u16>,
}
/// A surface's vertices in a pose, in the model's own space.
#[derive(Debug, Default, PartialEq)]
pub struct Shape {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
}
enum Body {
    Vertices(md3::Frames),
    Bones(mdr::Bones),
}
pub struct Model {
    pub name: String,
    pub surfaces: Vec<Surface>,
    /// The box the file gives for each frame.
    pub bounds: Vec<(Vec3, Vec3)>,
    /// In lower case.
    pub tags: Vec<String>,
    body: Body,
}
impl Model {
    pub fn load(assets: &mut Assets, name: &str) -> Result<Rc<Self>> {
        let name = name.replace('\\', "/").to_ascii_lowercase();
        Self::parse(&assets.read(&name)?, &name).map(Rc::new).with_context(|| format!("Loading {name}"))
    }
    pub fn parse(data: &[u8], name: &str) -> Result<Self> {
        match data.get(..4) {
            Some(b"IDP3") => md3::parse(data, name),
            Some(b"RDM5") => mdr::parse(data, name),
            _ => anyhow::bail!("Neither MD3 nor MDR"),
        }
    }
    pub fn frames(&self) -> usize {
        self.bounds.len()
    }
    fn within(&self, pose: Pose) -> Pose {
        let last = self.frames() - 1;
        Pose { from: pose.from.min(last), to: pose.to.min(last), blend: pose.blend.clamp(0., 1.) }
    }
    /// Every surface's vertices in a pose, in the order of `surfaces`.
    pub fn shapes(&self, pose: Pose) -> Vec<Shape> {
        let pose = self.within(pose);
        match &self.body {
            Body::Vertices(frames) => frames.shapes(pose),
            Body::Bones(bones) => bones.shapes(pose),
        }
    }
    /// Where a tag is in a pose, and how it is turned.
    pub fn tag(&self, name: &str, pose: Pose) -> Option<Transform> {
        let index = self.tags.iter().position(|t| t.eq_ignore_ascii_case(name))?;
        let pose = self.within(pose);
        Some(match &self.body {
            Body::Vertices(frames) => frames.tag(index, pose),
            Body::Bones(bones) => bones.tag(index, pose),
        })
    }
}

/// A turn from the three axes a file gives, made square; none if they don't span space.
fn turn(axes: Mat3) -> Option<Quat> {
    let x = axes.x_axis.try_normalize()?;
    let z = x.cross(axes.y_axis).try_normalize()?;
    (axes.determinant().abs() > 1e-6).then(|| Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)).normalize())
}

/// Which material each surface wears, by the surface's name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skin(pub BTreeMap<String, String>);
impl Skin {
    pub fn load(assets: &mut Assets, name: &str) -> Result<Self> {
        Ok(Self::parse(&String::from_utf8_lossy(&assets.read(name)?)))
    }
    /// A line for each surface, `name,material`. Tags are listed too, with nothing after the comma.
    pub fn parse(text: &str) -> Self {
        Self(
            text.lines()
                .filter_map(|line| line.split_once(','))
                .map(|(surface, material)| (surface.trim().to_ascii_lowercase(), material.trim().replace('\\', "/").to_ascii_lowercase()))
                .filter(|(surface, material)| !surface.starts_with("tag_") && !material.is_empty())
                .collect(),
        )
    }
    /// What a surface wears: the skin's material, or else its own. None draws nothing.
    pub fn material<'a>(&'a self, surface: &'a Surface) -> Option<&'a str> {
        self.0.get(&surface.name).or_else(|| surface.shaders.first()).map(String::as_str).filter(|s| !s.is_empty())
    }
}

/// A run of frames played as one movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub first: usize,
    pub count: usize,
    /// Whether it goes round rather than stopping on its last frame.
    pub looping: bool,
    /// Frames a second.
    pub speed: f32,
}
impl Clip {
    /// The pose this many seconds after the clip began.
    pub fn pose(&self, time: f32) -> Pose {
        let count = self.count.max(1);
        let at = time.max(0.) * self.speed;
        let at = if self.looping { at.rem_euclid(count as f32) } else { at.min((count - 1) as f32) };
        let step = (at as usize).min(count - 1);
        let next = if self.looping { (step + 1) % count } else { (step + 1).min(count - 1) };
        Pose { from: self.first + step, to: self.first + next, blend: at - step as f32 }
    }
}
/// The clips a character's text file lists, by name in capitals. Lines about anything else are passed
/// over. There are two forms:
/// - `NAME first count loop speed`, where a loop of -1 plays once;
/// - the four figures with the name in the comment after them, where a loop of 0 plays once. The legs'
///   clips are numbered as if the torso's came before them, which the legs' own file doesn't have, so
///   that many frames are taken off: in all 65 such characters the last clip then ends on the last frame.
pub fn clips(text: &str) -> BTreeMap<String, Clip> {
    let mut out = BTreeMap::new();
    let (mut torso, mut ahead) = (None, None);
    for line in text.lines() {
        let (values, comment) = line.split_once("//").unwrap_or((line, ""));
        let mut words = values.split_whitespace().peekable();
        let named = words.next_if(|w| w.parse::<f32>().is_err());
        let Some(name) = named.or_else(|| comment.split_whitespace().next()) else { continue };
        let figures = words.map_while(|w| w.parse::<f32>().ok()).collect::<Vec<_>>();
        let [first, count, looping, speed] = figures[..] else { continue };
        if first >= 0. && count >= 1. {
            let (name, mut start) = (name.to_ascii_uppercase(), first as usize);
            if named.is_none() {
                if name.starts_with("TORSO_") {
                    torso.get_or_insert(start);
                } else if name.starts_with("LEGS_") {
                    start = start.saturating_sub(*ahead.get_or_insert(start.saturating_sub(torso.unwrap_or(start))));
                }
            }
            let looping = if named.is_some() { looping >= 0. } else { looping > 0. };
            out.entry(name).or_insert(Clip { first: start, count: count as usize, looping, speed: speed.abs() });
        }
    }
    out
}

/// What fixes a part to another.
#[derive(Clone, Debug)]
pub struct Joint {
    /// The other part's place in `Assembly::parts`: always an earlier one.
    pub parent: usize,
    pub tag: String,
    /// A turn of the part about the tag, as a head looks round.
    pub turn: Quat,
    /// How far it is moved from the tag, along the tag's own axes.
    pub offset: Vec3,
}
#[derive(Clone)]
pub struct Part {
    pub model: Rc<Model>,
    pub skin: Skin,
    pub pose: Pose,
    pub joint: Option<Joint>,
    pub scale: f32,
    /// Not drawn when false, though what is fixed to it still is.
    pub shown: bool,
}
impl Part {
    pub fn new(model: Rc<Model>, skin: Skin) -> Self {
        Self { model, skin, pose: Pose::default(), joint: None, scale: 1., shown: true }
    }
}
/// Parts joined by their tags. The first stands where the whole does.
#[derive(Clone, Default)]
pub struct Assembly {
    pub parts: Vec<Part>,
}
impl Assembly {
    pub fn single(part: Part) -> Self {
        Self { parts: vec![part] }
    }
    /// Fix a part to the tag of an earlier one, and return its place in `parts`.
    pub fn attach(&mut self, parent: usize, tag: &str, mut part: Part) -> Result<usize> {
        let on = &self.parts.get(parent).context("No such part")?.model;
        ensure!(on.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)), "{} has no tag {tag}", on.name);
        part.joint = Some(Joint { parent, tag: tag.to_owned(), turn: Quat::IDENTITY, offset: Vec3::ZERO });
        self.parts.push(part);
        Ok(self.parts.len() - 1)
    }
    /// Where each part is within the whole. None for a part whose tag or parent is missing.
    pub fn places(&self) -> Vec<Option<Transform>> {
        let mut out: Vec<Option<Transform>> = Vec::with_capacity(self.parts.len());
        for part in &self.parts {
            let place = match &part.joint {
                None => Some(Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO }),
                Some(joint) => out.get(joint.parent).copied().flatten().and_then(|at| {
                    let parent = &self.parts[joint.parent];
                    let tag = parent.model.tag(&joint.tag, parent.pose)?;
                    Some(Transform { rotation: (at.rotation * tag.rotation * joint.turn).normalize(), translation: at.point(tag.translation * parent.scale + tag.rotation * joint.offset) })
                }),
            };
            out.push(place);
        }
        out
    }
    /// The box around it, from what the files give for its frames.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut out = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for (part, place) in self.parts.iter().zip(self.places()).filter(|(p, _)| p.shown) {
            let Some(place) = place else { continue };
            let (lo, hi) = part.model.bounds[part.pose.from.min(part.model.frames() - 1)];
            for i in 0..8 {
                let corner = vec3([lo.x, hi.x][i & 1], [lo.y, hi.y][i >> 1 & 1], [lo.z, hi.z][i >> 2]);
                let p = place.point(corner * part.scale);
                out = (out.0.min(p), out.1.max(p));
            }
        }
        if out.0.x <= out.1.x { out } else { (Vec3::ZERO, Vec3::ZERO) }
    }
}

/// An assembly a map has standing somewhere.
pub struct Placed {
    pub entity: usize,
    pub assembly: Assembly,
    pub at: Transform,
    /// The renderer's id it moves with, for one that scripts can move or hide.
    pub parent: Option<usize>,
    /// Frames a second, for one that goes round its frames all the time.
    pub cycles: Option<f32>,
    /// Those frames go by once when asked for, and it rests on the first.
    pub once: bool,
}

/// Load every such model, skin and clip list in the data, and report each that fails and each
/// material that is nowhere to be found, for `--arena-check`. Returns how many failed.
pub fn census(assets: &mut Assets) -> Result<usize> {
    let of = |assets: &Assets, end: &str| assets.names().filter(|n| n.ends_with(end)).map(str::to_owned).collect::<Vec<_>>();
    let (md3, mdr) = (of(assets, ".md3"), of(assets, ".mdr"));
    if md3.is_empty() && mdr.is_empty() {
        return Ok(0);
    }
    let specs = crate::texture::read_materials(assets)?;
    let mut failed = 0;
    let (mut named, mut lost) = (0, std::collections::BTreeSet::new());
    let mut look = |assets: &Assets, from: &str, material: &str| {
        named += 1;
        if crate::texture::resolve(assets, material, &specs).is_none() && !specs.contains_key(material) {
            lost.insert(format!("{material}  in {from}"));
        }
    };
    for (kind, names) in [("MD3", md3), ("MDR", mdr)] {
        let (mut surfaces, mut frames, mut tags, mut bad) = (0, 0, 0, 0);
        for name in &names {
            let checked = Model::load(assets, name).and_then(|m| m.verify().map(|()| m));
            match checked {
                Ok(model) => {
                    surfaces += model.surfaces.len();
                    frames += model.frames();
                    tags += model.tags.len();
                    // Characters name no material of their own; their skins do.
                    for material in model.surfaces.iter().flat_map(|s| &s.shaders).filter(|s| s.contains('/')) {
                        look(assets, name, material);
                    }
                }
                Err(error) => {
                    bad += 1;
                    println!("FAIL {name}: {error:#}");
                }
            }
        }
        println!("{} {kind} models, {bad} failed; {surfaces} surfaces, {frames} frames, {tags} tags", names.len());
        failed += bad;
    }
    let skins = of(assets, ".skin");
    for name in &skins {
        for material in Skin::load(assets, name)?.0.values() {
            look(assets, name, material);
        }
    }
    let lists = assets.names().filter(|n| n.starts_with("models/") && n.ends_with("animation.cfg")).map(str::to_owned).collect::<Vec<_>>();
    let mut count = 0;
    for name in &lists {
        let found = clips(&String::from_utf8_lossy(&assets.read(name)?)).len();
        count += found;
        if found == 0 {
            failed += 1;
            println!("FAIL {name}: no clips");
        }
    }
    println!("{} skins, {} lists of {count} clips; {} of {named} model materials found nowhere", skins.len(), lists.len(), lost.len());
    for line in lost.iter().take(20) {
        println!("  {line}");
    }
    Ok(failed)
}
impl Model {
    /// Whether what it draws fits the box the file gives, for a few of its frames.
    fn verify(&self) -> Result<()> {
        for frame in [0, self.frames() / 2, self.frames() - 1] {
            let (lo, hi) = self.bounds[frame];
            let slack = ((hi - lo).max_element() * 0.05).max(2.);
            for (surface, shape) in self.surfaces.iter().zip(self.shapes(Pose::still(frame))) {
                ensure!(shape.positions.iter().all(|p| p.is_finite()), "{} has a vertex nowhere", surface.name);
                let out = shape.positions.iter().map(|p| (lo - *p).max(*p - hi).max_element()).fold(0., f32::max);
                ensure!(out <= slack, "{} reaches {out:.1} out of its box at frame {frame}", surface.name);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
