//! Original decorative placements, excluding game actors, pickups and script-owned props.
use crate::{assets::Assets, bsp::Bsp, skeletal::{Animation, Definition, Transform}, tan};
use crate::bsp::vector;
use anyhow::{Context, Result};
use macroquad::prelude::*;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    rc::Rc,
};

type Entity = BTreeMap<String, String>;

/// A vertex-animated clip as a batch plays it.
pub struct Frames {
    pub positions: std::rc::Rc<Vec<Vec<Vec3>>>,
    pub frame_time: f32,
    pub transform: crate::skeletal::Transform,
    pub scale: f32,
    /// When this clip began, and whether it goes round or stops on its last frame.
    pub start: f32,
    pub looping: bool,
    /// It rests on a frame, the second of these, having gone there from the first since that time.
    pub held: Option<(usize, usize, f32)>,
}
/// How long one takes from a frame it was held on to the next.
const HELD: f32 = 0.05;
impl Frames {
    pub fn position(&self, vertex: usize, time: f32) -> Vec3 {
        let count = self.positions.len();
        if let Some((from, to, since)) = self.held {
            let shape = |frame: usize| self.positions[frame.min(count - 1)][vertex];
            return self.transform.point(shape(from).lerp(shape(to), ((time - since) / HELD).clamp(0., 1.)) * self.scale);
        }
        let raw = (time - self.start).max(0.) / self.frame_time;
        let frame = if self.looping { raw.rem_euclid(count as f32) } else { raw.min((count - 1) as f32) };
        let a = (frame.floor() as usize).min(count - 1);
        let b = if self.looping { (a + 1) % count } else { (a + 1).min(count - 1) };
        let p = self.positions[a][vertex].lerp(self.positions[b][vertex], frame.fract());
        self.transform.point(p * self.scale)
    }
}

/// A placed model's definition and its frames for one clip (`idle` when none is named).
pub(crate) fn read_model_clip(
    assets: &mut Assets,
    name: &str,
    selected: Option<&str>,
) -> Result<(Definition, tan::Model)> {
    let def = Definition::load(assets, &format!("models/{name}.tik"))?;
    let selected = selected
        .map(|clip| {
            def.animations
                .get(clip)
                .or_else(|| {
                    def.animations
                        .iter()
                        .find(|(name, _)| {
                            name.strip_prefix(clip).is_some_and(|tail| {
                                !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
                            })
                        })
                        .map(|(_, file)| file)
                })
                .with_context(|| format!("Missing prop animation {name}/{clip}"))
        })
        .transpose()?;
    // Some original attachments (notably the Hatter's cane) use SKB/SKA.
    // Bake their authored frames into the shared animated-prop representation.
    if !def.model.is_empty() {
        let skeleton = crate::skeletal::Skeleton::parse(
            &assets.read(&format!("{}/{}", def.path, def.model))?,
        )?;
        let file = selected
            .or_else(|| {
                def.animations
                    .get("idle")
                    .or_else(|| def.animations.get(crate::games::active().rules.drawing.still_clip?))
                    .or_else(|| def.animations.values().find(|f| f.ends_with(".ska")))
            })
            .context("Skeletal prop animation missing")?;
        let clip = Animation::parse(
            &assets.read(&format!("{}/{file}", def.path))?,
            skeleton.bones.len(),
        )?;
        let poses: Vec<_> = clip
            .frames
            .iter()
            .map(|f| skeleton.global_pose(&f.pose))
            .collect();
        let model = tan::Model {
            surfaces: skeleton
                .surfaces
                .iter()
                .map(|s| tan::Surface {
                    detail: Vec::new(),
                    name: s.name.clone(),
                    uv: s.vertices.iter().map(|v| v.uv).collect(),
                    indices: s.indices.clone(),
                    frames: poses
                        .iter()
                        .map(|pose| s.vertices.iter().map(|v| v.position(pose)).collect())
                        .collect(),
                })
                .collect(),
            tags: skeleton
                .bones
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    (
                        b.name.clone(),
                        poses.iter().map(|p| p[i].translation).collect(),
                    )
                })
                .collect(),
            tag_rotations: skeleton
                .bones
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    (
                        b.name.clone(),
                        poses.iter().map(|p| p[i].rotation).collect(),
                    )
                })
                .collect(),
            frame_time: clip.frame_time,
        };
        return Ok((def, model));
    }
    let file = selected
        .or_else(|| {
            def.animations
                .get("idle")
                .filter(|file| file.ends_with(".tan"))
                .or_else(|| def.animations.values().find(|file| file.ends_with(".tan")))
        })
        .context("Prop TAN model missing")?;
    let path = format!("{}/{file}", def.path);
    let model = tan::Model::parse(&assets.read(&path)?).with_context(|| path)?;
    Ok((def, model))
}

pub struct Surface {
    pub detail: Vec<crate::model_detail::Level>,
    pub name: String,
    pub uv: Vec<Vec2>,
    pub indices: Vec<u16>,
    pub frames: Rc<Vec<Vec<Vec3>>>,
}
pub struct Model {
    pub def: Definition,
    pub surfaces: Vec<Surface>,
    pub frame_time: f32,
    pub(crate) offset: Vec3,
}
pub struct Placement {
    pub entity: usize,
    pub name: String,
    pub model: Rc<Model>,
    /// Relative to the parent pivot when bound, otherwise world coordinates.
    pub pose: Transform,
    pub scale: f32,
    pub parent: Option<usize>,
    pub sky: bool,
    /// Posed in play by the game, not baked: the renderer leaves it to the actor layer.
    pub live: bool,
}
impl Placement {
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.pose.point(p * self.scale)
    }
    /// A model with no skeleton that a script or spawner creates in play, drawn by entity `id`
    /// as the world moves it. `None` when the definition draws nothing.
    pub fn spawned(assets: &mut Assets, path: &str, id: usize, origin: Vec3, rotation: Quat, scale: f32) -> Option<Self> {
        // Scripts name models from inside `models/`, as `item/ammo_small.tik`.
        let path = path.replace('\\', "/").to_ascii_lowercase();
        let path = if path.starts_with("models/") { path } else { format!("models/{path}") };
        let model = Model::load(assets, &path)?;
        let mut pose = Transform { translation: origin, rotation };
        pose.translation += rotation * (model.offset * scale);
        Some(Self {
            entity: id,
            name: path,
            scale: scale * model.def.scale,
            pose,
            parent: Some(crate::arena::script::world::PLACED_BASE + id),
            sky: false,
            live: false,
            model,
        })
    }
}
impl Model {
    /// A definition's resting model, or `None` (and a message on failure) when it draws nothing.
    fn load(assets: &mut Assets, path: &str) -> Option<Rc<Self>> {
        match crate::arena::models::load(assets, path) {
            Ok(Some(found)) => Some(Rc::new(Model {
                def: found.def,
                surfaces: found.surfaces.into_iter().map(|s| Surface {
                    detail: s.detail,
                    name: s.name,
                    uv: s.uv,
                    indices: s.indices,
                    frames: Rc::new(s.frames),
                }).collect(),
                frame_time: found.frame_time,
                offset: found.offset,
            })),
            Ok(None) => None,
            Err(error) => {
                println!("Model {path}: {error:#}");
                None
            }
        }
    }
}
pub struct Catalog {
    pub placements: Vec<Placement>,
    /// Those made of rigid parts.
    pub parts: Vec<crate::parts::Placed>,
    pub baked: usize,
    pub deferred: Vec<(usize, String)>,
}

#[derive(Default)]
struct Metadata {
    offset: Vec3,
    hidden: BTreeSet<String>,
    invisible: bool,
    clip: Option<String>,
}
pub(crate) struct ModelFacts {
    pub offset: Vec3,
    pub hidden: BTreeSet<String>,
    pub invisible: bool,
    pub clip: Option<String>,
}
impl ModelFacts {
    /// Whether the definition leaves this surface drawn (`surface <name> +nodraw` hides it).
    pub fn draws(&self, surface: &str) -> bool {
        !self.hidden.contains("all") && !self.hidden.contains(surface)
    }
}
pub(crate) fn model_facts(text: &str) -> Result<ModelFacts> {
    let m = metadata(text)?;
    Ok(ModelFacts { offset: m.offset, hidden: m.hidden, invisible: m.invisible, clip: m.clip })
}
fn metadata(text: &str) -> Result<Metadata> {
    let t = crate::bsp::tokens(text)?;
    let mut m = Metadata::default();
    let (mut depth, mut setup, mut init, mut server) = (0, false, false, false);
    for (i, word) in t.iter().enumerate() {
        match word.as_str() {
            "{" => depth += 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    setup = false;
                    init = false;
                }
                if depth < 2 {
                    server = false;
                }
            }
            "setup" if depth == 0 => setup = true,
            "init" if depth == 0 => init = true,
            "server" if init && depth == 1 => server = true,
            "origin" if setup && depth == 1 => {
                let args = t
                    .get(i + 1..i + 4)
                    .context("Truncated decorative model origin")?;
                m.offset = vector(&args.join(" ")).context("Invalid decorative model origin")?;
            }
            "surface"
                if init && server && depth == 2 && t.get(i + 2).is_some_and(|s| s == "+nodraw") =>
            {
                m.hidden.insert(t[i + 1].to_lowercase());
            }
            "hide" if init && server && depth == 2 => m.invisible = true,
            "anim" if init && server && depth == 2 => m.clip = t.get(i + 1).cloned(),
            _ => (),
        }
    }
    Ok(m)
}

pub fn rotation(e: &Entity) -> Quat {
    let angles = e.get("angles").and_then(|s| vector(s)).unwrap_or_else(|| {
        let yaw = e
            .get("angle")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(0.);
        match yaw {
            -1. => vec3(-90., 0., 0.),
            -2. => vec3(90., 0., 0.),
            _ => vec3(0., yaw, 0.),
        }
    });
    Quat::from_rotation_z(angles.y.to_radians())
        * Quat::from_rotation_y(angles.x.to_radians())
        * Quat::from_rotation_x(angles.z.to_radians())
}

fn material_key(name: &str) -> String {
    let n = name.to_ascii_lowercase();
    n.strip_suffix(".tga")
        .or_else(|| n.strip_suffix(".ftx"))
        .or_else(|| n.strip_suffix(".jpg"))
        .unwrap_or(&n)
        .to_owned()
}
/// Match geometry as well as its material: another lamp elsewhere is not a duplicate.
#[derive(Default)]
pub(crate) struct Baked(HashMap<String, HashMap<IVec3, Vec<Vec3>>>);
impl Baked {
    pub(crate) fn new(map: &Bsp, model: usize) -> Self {
        let mut out = Self::default();
        for s in map.models[model].surfaces.clone().map(|i| &map.surfaces[i]) {
            let points = out
                .0
                .entry(material_key(&map.shaders[s.shader].name))
                .or_default();
            for v in &map.vertices[s.first_vertex..s.first_vertex + s.vertex_count] {
                points
                    .entry(v.position.floor().as_ivec3())
                    .or_default()
                    .push(v.position);
            }
        }
        out
    }
    fn has(&self, material: &str, p: Vec3) -> bool {
        let Some(points) = self.0.get(&material_key(material)) else {
            return false;
        };
        let cell = p.floor().as_ivec3();
        (-1..=1).any(|x| {
            (-1..=1).any(|y| {
                (-1..=1).any(|z| {
                    points
                        .get(&(cell + ivec3(x, y, z)))
                        .is_some_and(|v| v.iter().any(|q| q.distance_squared(p) < 0.75 * 0.75))
                })
            })
        })
    }
    pub(crate) fn contains(&self, p: &Placement) -> bool {
        let mut tested = 0;
        let mut found = 0;
        for s in &p.model.surfaces {
            let Some(skin) = p
                .model
                .def
                .skins
                .get(&s.name)
                .or_else(|| p.model.def.skins.get("all"))
            else {
                return false;
            };
            let relative = format!("{}/{skin}", p.model.def.path);
            let points = &s.frames[0];
            for point in points.iter().step_by((points.len() / 32).max(1)) {
                tested += 1;
                let point = p.point(*point);
                if self.has(&relative, point) || self.has(skin, point) {
                    found += 1;
                }
            }
        }
        tested >= 3 && found * 10 >= tested * 9
    }
}

impl Catalog {
    /// Every entity that names a model, for games without per-map controllers. What a map's
    /// scripts later hide or move is the script engine's business, not this list's.
    fn load_placed(assets: &mut Assets, map: &Bsp) -> Result<Self> {
        use crate::arena::models;
        let classes = models::class_index(assets)?;
        let mut cache = BTreeMap::<String, Option<Rc<Model>>>::new();
        let mut result = Self { placements: vec![], parts: vec![], baked: 0, deferred: vec![] };
        let world = Baked::new(map, 0);
        for (id, e) in map.entities.iter().enumerate() {
            let Some(path) = models::entity_model(e, &classes) else { continue };
            // The map compiler already turned this one into world surfaces. Drawing it again
            // puts two copies in the same place, and they flicker through each other.
            if models::baked_into_map(e) {
                result.baked += 1;
                continue;
            }
            let Some(origin) = e.get("origin").and_then(|s| vector(s)) else { continue };
            let model = cache.entry(path.clone()).or_insert_with(|| Model::load(assets, &path));
            let Some(model) = model.clone() else {
                result.deferred.push((id, path));
                continue;
            };
            let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok())
                .filter(|s| s.is_finite() && *s > 0. && *s <= 100.).unwrap_or(1.);
            let mut pose = Transform { translation: origin, rotation: rotation(e) };
            pose.translation += pose.rotation * (model.offset * scale);
            let placement_path = path.clone();
            let placement = Placement {
                entity: id,
                name: path,
                scale: scale * model.def.scale,
                pose,
                // Named ones can be hidden and moved by scripts, so they take a transform.
                parent: (e.contains_key("targetname") || models::is_item_class(e)).then_some(crate::arena::script::world::PLACED_BASE + id),
                sky: false,
                live: models::is_live(assets, &placement_path, e),
                model,
            };
            // The key is not always there, so also compare with the map's own vertices.
            if world.contains(&placement) {
                result.baked += 1;
                continue;
            }
            result.placements.push(placement);
        }
        Ok(result)
    }
    pub fn load(assets: &mut Assets, map: &Bsp, name: &str) -> Result<Self> {
        match crate::games::active().rules.drawing.placements {
            Some(load) => load(assets, map, name),
            None => Self::load_placed(assets, map),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_clip_played_once_holds_its_last_frame_from_when_it_began() {
        let frames = Frames {
            positions: std::rc::Rc::new(vec![vec![Vec3::ZERO], vec![Vec3::X * 2.]]),
            frame_time: 0.5,
            transform: crate::skeletal::Transform {
                translation: Vec3::ZERO,
                rotation: Quat::IDENTITY,
            },
            scale: 1.,
            start: 10.,
            looping: false,
            held: None,
        };
        assert_eq!(frames.position(0, 5.), Vec3::ZERO, "not begun");
        assert_eq!(frames.position(0, 10.25), Vec3::X);
        assert_eq!(frames.position(0, 99.), Vec3::X * 2., "holds");
    }

    #[test]
    fn a_held_frame_is_gone_to_and_stays() {
        let frames = Frames {
            positions: std::rc::Rc::new(vec![vec![Vec3::ZERO], vec![Vec3::X * 2.], vec![Vec3::X * 6.]]),
            frame_time: 0.5,
            transform: crate::skeletal::Transform {
                translation: Vec3::ZERO,
                rotation: Quat::IDENTITY,
            },
            scale: 1.,
            start: 0.,
            looping: true,
            held: Some((1, 2, 10.)),
        };
        assert_eq!(frames.position(0, 10.), Vec3::X * 2.);
        assert!((frames.position(0, 10. + HELD * 0.5).x - 4.).abs() < 0.01);
        assert_eq!(frames.position(0, 99.), Vec3::X * 6.);
    }

    #[test]
    fn vertex_animation_interpolates_wraps_and_is_repeatable() {
        let frames = Frames {
            positions: std::rc::Rc::new(vec![vec![Vec3::ZERO], vec![Vec3::X * 2.]]),
            frame_time: 0.5,
            transform: crate::skeletal::Transform {
                translation: Vec3::ZERO,
                rotation: Quat::IDENTITY,
            },
            scale: 1.,
            start: 0.,
            looping: true,
            held: None,
        };
        assert_eq!(frames.position(0, 0.25), Vec3::X);
        assert_eq!(frames.position(0, 0.75), Vec3::X);
        assert_eq!(frames.position(0, 1.), Vec3::ZERO);
        assert_eq!(frames.position(0, 1.25), frames.position(0, 0.25));
    }
    #[test]
    fn matching_material_elsewhere_does_not_suppress_a_prop() {
        let mut b = Baked::default();
        b.0.entry("models/lamp/skin".into())
            .or_default()
            .entry(IVec3::ZERO)
            .or_default()
            .push(Vec3::ZERO);
        assert!(b.has("models/lamp/skin.tga", Vec3::splat(0.1)));
        assert!(!b.has("models/lamp/skin.tga", Vec3::X * 100.));
        assert!(!b.has("models/other/skin", Vec3::ZERO));
    }
    #[test]
    fn authored_angles_include_pitch_roll_and_vertical_direction() {
        let e = Entity::from([("angles".into(), "90 90 90".into())]);
        let r = rotation(&e);
        assert!((r * Vec3::X).distance(-Vec3::Z) < 0.0001);
        assert!((r * Vec3::Y).distance(Vec3::Y) < 0.0001);
        assert!(
            (rotation(&Entity::from([("angle".into(), "-1".into())])) * Vec3::X).distance(Vec3::Z)
                < 0.0001
        );
    }
    #[test]
    fn a_hidden_surface_is_not_drawn_and_all_hides_every_one() {
        let rib = model_facts("init { server { setsize \"-62 -119 105\" \"62 -98 132\" surface material100 +nodraw } }").unwrap();
        assert!(rib.draws("material1") && !rib.draws("material100"));
        assert!(!model_facts("init { server { surface all +nodraw } }").unwrap().draws("material1"));
    }
    #[test]
    fn setup_origin_and_initial_visibility_are_scoped_to_the_model() {
        let m = metadata("setup { origin 0 0 -64 } init { server { surface material2 +nodraw anim idle } } animations { idle idle.tan { server { hide } } }").unwrap();
        assert_eq!(m.offset, vec3(0., 0., -64.));
        assert!(m.hidden.contains("material2"));
        assert!(!m.invisible);
        assert_eq!(m.clip.as_deref(), Some("idle"));
    }
}
