//! Models for games whose definitions use the full TIKI dialect: `$include`, `$define`,
//! `texturepath`, and SKL/SKAN version 4 or TAN meshes. What an entity draws comes from the
//! game's own data: its `model` key, or the `/*QUAKED class ...*/` comment the data's TIKI
//! files carry for their map editor.
use crate::assets::Assets;
use crate::skeletal::{Animation, Definition, Skeleton};
use crate::tan;
use anyhow::{Context, Result};
use macroquad::prelude::*;
use std::collections::BTreeMap;

pub struct Loaded {
    pub def: Definition,
    pub surfaces: Vec<tan::Surface>,
    pub frame_time: f32,
    pub offset: Vec3,
}

/// Longest animation kept per model. Baked frames are memory, and a resting pose needs few.
const MAX_FRAMES: usize = 48;

/// Map from entity class to the TIKI file that defines it, read from the data itself.
pub fn class_index(assets: &mut Assets) -> Result<BTreeMap<String, String>> {
    let names = assets
        .names()
        .filter(|n| n.starts_with("models/") && n.ends_with(".tik"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut index = BTreeMap::new();
    for name in names {
        let text = String::from_utf8_lossy(&assets.read(&name)?).into_owned();
        for (at, _) in text.match_indices("/*QUAKED") {
            if let Some(class) = text[at + 8..].split_whitespace().next() {
                index.insert(class.to_ascii_lowercase(), name.clone());
            }
        }
    }
    Ok(index)
}

/// The TIKI file an entity draws, when it draws one.
pub fn entity_model(
    e: &BTreeMap<String, String>,
    classes: &BTreeMap<String, String>,
) -> Option<String> {
    // A path's node may name a model for the map's editor to show; the game never draws it
    // (gamex86.dll 0x1018c546).
    if e.get("classname").is_some_and(|c| c.eq_ignore_ascii_case("info_splinepath")) {
        return None;
    }
    // A spawner's model is what it will make (assumed); drawn as an effect, mission 11's ammunition
    // spawners were taken for that and never went off.
    if e.get("classname").is_some_and(|c| c.to_ascii_lowercase().starts_with("func_spawn")) {
        return None;
    }
    if let Some(model) = e.get("model") {
        if model.starts_with('*') {
            return None;
        }
        let model = model.replace('\\', "/").to_ascii_lowercase();
        if !model.ends_with(".tik") {
            return None;
        }
        return Some(if model.starts_with("models/") { model } else { format!("models/{model}") });
    }
    classes.get(&e.get("classname")?.to_ascii_lowercase()).cloned()
}

/// Whether the map compiler already merged this entity's model into the world surfaces.
pub fn baked_into_map(e: &BTreeMap<String, String>) -> bool {
    e.get("make_static").is_some_and(|v| v == "1")
}

/// The definition with its includes and defines resolved, and block comments removed.
pub fn expand(assets: &mut Assets, path: &str) -> Result<String> {
    fn walk(
        assets: &mut Assets,
        path: &str,
        depth: usize,
        defines: &mut BTreeMap<String, String>,
        out: &mut String,
    ) -> Result<()> {
        anyhow::ensure!(depth < 12, "TIKI includes nested too deeply at {path}");
        let bytes = assets.read(path)?;
        let text = strip_block_comments(&String::from_utf8_lossy(&bytes));
        for line in text.lines() {
            let mut words = line.split_whitespace();
            match words.next() {
                Some("$include") => {
                    if let Some(file) = words.next() {
                        let file = file.trim_matches('"').replace('\\', "/").to_ascii_lowercase();
                        // A missing shared file only loses what it would have added.
                        if assets.contains(&file) {
                            walk(assets, &file, depth + 1, defines, out)?;
                        }
                    }
                }
                Some("$define") => {
                    if let (Some(name), Some(value)) = (words.next(), words.next()) {
                        defines.insert(format!("${name}$"), value.to_owned());
                    }
                }
                _ => {
                    let mut line = line.to_owned();
                    if line.contains('$') {
                        for (name, value) in defines.iter() {
                            if line.contains(name.as_str()) {
                                line = line.replace(name.as_str(), value);
                            }
                        }
                    }
                    out.push_str(&line);
                    out.push('\n');
                }
            }
        }
        Ok(())
    }
    let mut out = String::new();
    walk(assets, path, 0, &mut BTreeMap::new(), &mut out)?;
    Ok(out)
}

fn strip_block_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        match rest[at + 2..].find("*/") {
            Some(end) => rest = &rest[at + 2 + end + 2..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

/// Packs name files from their root, so a leading slash, which a few models write, says nothing.
fn clean(path: &str) -> String {
    path.replace('\\', "/").trim_matches('/').to_ascii_lowercase()
}

/// What the `setup` and `animations` blocks say, last statement winning, as an included base
/// comes before the file that specialises it.
#[derive(Default)]
pub struct Parsed {
    pub path: String,
    pub skeleton: Option<String>,
    pub scale: f32,
    pub skins: BTreeMap<String, String>,
    pub animations: Vec<(String, String)>,
    /// `replacesurface old new file`: this character's own mesh for part of a shared body.
    pub replacements: Vec<(String, String, String)>,
}

pub fn parse(text: &str) -> Result<Parsed> {
    let t = crate::bsp::tokens(text)?;
    let mut parsed = Parsed { scale: 1., ..Default::default() };
    let mut texture_path = String::new();
    let mut i = 0;
    while i < t.len() {
        let word = t[i].to_ascii_lowercase();
        if !matches!(word.as_str(), "setup" | "animations" | "init") {
            i += 1;
            continue;
        }
        // Shared animation files name their own folder: `animations models/x {`.
        let mut open = i + 1;
        let mut block_path = None;
        if word == "animations" && t.get(open).is_some_and(|n| n != "{") {
            block_path = Some(clean(&t[open]));
            open += 1;
        }
        if t.get(open).is_none_or(|n| n != "{") {
            i += 1;
            continue;
        }
        let body = open + 1;
        let mut end = body;
        let mut depth = 1;
        while end < t.len() {
            match t[end].as_str() {
                "{" => depth += 1,
                "}" => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            end += 1;
        }
        match word.as_str() {
            "setup" => {
                let mut j = body;
                let mut named_here = std::collections::BTreeSet::new();
                while j < end {
                    let get = |n: usize| t.get(j + n).filter(|_| j + n < end);
                    match t[j].to_ascii_lowercase().as_str() {
                        "path" => {
                            if let Some(v) = get(1) {
                                parsed.path = clean(v);
                                texture_path = parsed.path.clone();
                                j += 1;
                            }
                        }
                        "texturepath" => {
                            if let Some(v) = get(1) {
                                texture_path = clean(v);
                                j += 1;
                            }
                        }
                        "skelmodel" => {
                            if let Some(v) = get(1) {
                                parsed.skeleton = Some(relative(&parsed.path, v));
                                j += 1;
                            }
                        }
                        "scale" => {
                            if let Some(v) = get(1).and_then(|v| v.parse::<f32>().ok()) {
                                if v.is_finite() && v > 0. && v <= 100. {
                                    parsed.scale = v;
                                }
                                j += 1;
                            }
                        }
                        "replacesurface" => {
                            if let (Some(old), Some(new), Some(file)) = (get(1), get(2), get(3)) {
                                parsed.replacements.push((
                                    old.to_ascii_lowercase(),
                                    new.to_ascii_lowercase(),
                                    clean(file),
                                ));
                                j += 3;
                            }
                        }
                        "surface" => {
                            if let (Some(name), Some(kind), Some(value)) = (get(1), get(2), get(3)) {
                                if kind.eq_ignore_ascii_case("shader") {
                                    let value = value.replace('\\', "/").to_ascii_lowercase();
                                    let has_file = value.ends_with(".tga") || value.ends_with(".jpg");
                                    let skin = if has_file && !value.contains('/') && !texture_path.is_empty() {
                                        format!("{texture_path}/{value}")
                                    } else {
                                        value
                                    };
                                    // Named again in the same block, a surface takes further skins
                                    // (`+skin1`), not a new default; a later block (the file that
                                    // includes this one) overrides it.
                                    if named_here.insert(name.to_ascii_lowercase()) {
                                        parsed.skins.insert(name.to_ascii_lowercase(), skin);
                                    }
                                    j += 3;
                                }
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
            }
            "animations" => {
                let mut depth = 0;
                for j in body..end {
                    match t[j].as_str() {
                        "{" => depth += 1,
                        "}" => depth -= 1,
                        _ if depth == 0 => {
                            let is_anim = |s: &String| {
                                let s = s.to_ascii_lowercase();
                                s.ends_with(".ska") || s.ends_with(".tan")
                            };
                            if let Some(file) = t.get(j + 1).filter(|f| j + 1 < end && is_anim(f)) {
                                parsed.animations.push((
                                    t[j].to_ascii_lowercase(),
                                    relative(block_path.as_deref().unwrap_or(&parsed.path), file),
                                ));
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        i = end + 1;
    }
    Ok(parsed)
}

fn relative(path: &str, file: &str) -> String {
    let file = clean(file);
    if file.contains('/') || path.is_empty() {
        file
    } else {
        format!("{path}/{file}")
    }
}

pub fn read_any(assets: &mut Assets, path: &str, file: &str) -> Result<Vec<u8>> {
    if assets.contains(file) {
        return assets.read(file);
    }
    let joined = format!("{path}/{file}");
    if assets.contains(&joined) {
        return assets.read(&joined);
    }
    anyhow::bail!("missing {file}")
}

/// The definition's skeleton with its surface replacements applied. A replacement file has its
/// own short bone list, so its weights are moved onto the shared skeleton's bones by name.
pub fn skeleton_for(assets: &mut Assets, parsed: &Parsed, file: &str) -> Result<Skeleton> {
    let data = read_any(assets, &parsed.path, file)?;
    let mut skeleton = Skeleton::parse(&data).with_context(|| format!("SKL {file}"))?;
    let mut sources = BTreeMap::<String, Option<Skeleton>>::new();
    for (old, new, source) in &parsed.replacements {
        let replacement = sources.entry(source.clone()).or_insert_with(|| {
            assets.read(source).ok().and_then(|data| Skeleton::parse(&data).ok())
        });
        let Some(replacement) = replacement else { continue };
        if let Some(surface) = replace_surface(&skeleton.bones, replacement, new) {
            match skeleton.surfaces.iter_mut().find(|s| s.name == *old) {
                Some(slot) => *slot = surface,
                None => skeleton.surfaces.push(surface),
            }
        }
    }
    Ok(skeleton)
}

/// Surface `name` of `source`, bound to `bones`. `None` if the surface is absent or uses a bone
/// the target has no counterpart for, since such a mesh would tear apart when animated.
fn replace_surface(
    bones: &[crate::skeletal::Bone],
    source: &Skeleton,
    name: &str,
) -> Option<crate::skeletal::Surface> {
    let found = source.surfaces.iter().find(|s| s.name == name)?;
    let map = source
        .bones
        .iter()
        .map(|b| bones.iter().position(|t| t.name.eq_ignore_ascii_case(&b.name)))
        .collect::<Vec<_>>();
    let mut vertices = Vec::with_capacity(found.vertices.len());
    for vertex in &found.vertices {
        let mut weights = Vec::with_capacity(vertex.weights.len());
        for weight in &vertex.weights {
            weights.push(crate::skeletal::Weight {
                bone: (*map.get(weight.bone)?)?,
                amount: weight.amount,
                offset: weight.offset,
            });
        }
        vertices.push(crate::skeletal::SkinVertex { uv: vertex.uv, weights });
    }
    Some(crate::skeletal::Surface {
        name: found.name.clone(),
        vertices,
        indices: found.indices.clone(),
    })
}

/// An item lying on the map, for picking up. Multiplayer's spawn points hold nothing here.
pub fn is_item_class(e: &BTreeMap<String, String>) -> bool {
    let class = e.get("classname").map(String::as_str).unwrap_or("");
    (class.starts_with("item_") || class.starts_with("weapon_")) && !class.starts_with("item_mp")
}

/// Whether a definition has no skeleton.
pub fn boneless(assets: &mut Assets, path: &str) -> bool {
    expand(assets, path).and_then(|text| parse(&text)).is_ok_and(|parsed| parsed.skeleton.is_none())
}

/// Whether this placement runs on its skeleton in play: characters always, and any skeletal
/// model a script can reach, since it may be told to play a clip.
pub fn is_live(assets: &mut Assets, path: &str, e: &BTreeMap<String, String>) -> bool {
    let Ok(text) = expand(assets, path) else { return false };
    let Ok(parsed) = parse(&text) else { return false };
    if parsed.skeleton.is_none() {
        return false;
    }
    if is_item_class(e) {
        return false;
    }
    e.contains_key("targetname") || crate::arena::actors::rig::sections(&text).server.iter().any(|(c, a)| {
        c == "classname" && a.first().is_some_and(|v| v.eq_ignore_ascii_case("actor"))
    })
}

/// The frames of one vertex clip of a definition, for a prop to play in place of its resting one.
pub fn vertex_clip(assets: &mut Assets, path: &str, clip: &str) -> Option<tan::Model> {
    let text = expand(assets, path).ok()?;
    let parsed = parse(&text).ok()?;
    let wanted = clip.to_ascii_lowercase();
    let (_, file) = parsed.animations.iter().find(|(name, file)| *name == wanted && file.ends_with(".tan"))?;
    let bytes = read_any(assets, &parsed.path, file).ok()?;
    tan::Model::parse(&bytes).ok()
}

/// The space `vertex_mesh` takes up.
pub fn vertex_bounds(assets: &mut Assets, path: &str) -> Option<(Vec3, Vec3)> {
    bounds_of(&vertex_mesh(assets, path)?)
}

/// The box around some triangles, if there are any.
pub fn bounds_of(mesh: &[[Vec3; 3]]) -> Option<(Vec3, Vec3)> {
    let first = mesh.first()?[0];
    Some(mesh.iter().flatten().fold((first, first), |(lo, hi), p| (lo.min(*p), hi.max(*p))))
}

/// The triangles of a vertex-animated prop's resting frame where it is drawn (its definition's
/// `origin` offset included), before scale and turn. Skeletal props and characters don't answer:
/// they change shape as they move.
pub fn vertex_mesh(assets: &mut Assets, path: &str) -> Option<Vec<[Vec3; 3]>> {
    let text = expand(assets, path).ok()?;
    let parsed = parse(&text).ok()?;
    if parsed.skeleton.is_some() {
        return None;
    }
    let (_, file) = parsed.animations.iter().find(|(name, file)| name == "idle" && file.ends_with(".tan")).or_else(|| parsed.animations.first())?;
    if !file.ends_with(".tan") {
        return None;
    }
    let model = tan::Model::parse(&read_any(assets, &parsed.path, file).ok()?).ok()?;
    let scale = parsed.scale;
    let facts = crate::decorations::model_facts(&text).ok();
    let offset = facts.as_ref().map_or(Vec3::ZERO, |f| f.offset);
    let mut mesh = Vec::new();
    for surface in model.surfaces.iter().filter(|s| facts.as_ref().is_none_or(|f| f.draws(&s.name))) {
        let Some(points) = surface.frames.first() else { continue };
        let at = |i: u16| points.get(i as usize).map(|p| *p * scale + offset);
        mesh.extend(surface.indices.chunks_exact(3).filter_map(|t| Some([at(t[0])?, at(t[1])?, at(t[2])?])));
    }
    (!mesh.is_empty()).then_some(mesh)
}

/// A model ready to place, or `None` when the definition draws nothing (an effect emitter, an
/// item of pure data, or a model authored to start hidden).
pub fn load(assets: &mut Assets, path: &str) -> Result<Option<Loaded>> {
    let text = expand(assets, path)?;
    let parsed = parse(&text).with_context(|| format!("Definition {path}"))?;
    let facts = crate::decorations::model_facts(&text).unwrap_or(crate::decorations::ModelFacts {
        offset: Vec3::ZERO,
        hidden: Default::default(),
        invisible: false,
        clip: None,
    });
    if facts.invisible {
        return Ok(None);
    }
    let wanted = facts.clip.as_ref().map(|c| c.to_ascii_lowercase());
    let choice = parsed
        .animations
        .iter()
        .find(|(name, _)| Some(name) == wanted.as_ref())
        .or_else(|| parsed.animations.iter().find(|(name, _)| name == "idle"))
        .or_else(|| parsed.animations.iter().find(|(name, _)| name.starts_with("idle")))
        .or_else(|| parsed.animations.first());
    let Some((_, file)) = choice.cloned() else { return Ok(None) };
    let bytes = read_any(assets, &parsed.path, &file)?;
    let (surfaces, frame_time) = if file.ends_with(".tan") {
        let model = tan::Model::parse(&bytes).with_context(|| format!("TAN {file}"))?;
        (model.surfaces, model.frame_time)
    } else {
        let Some(skeleton) = parsed.skeleton.clone() else { return Ok(None) };
        let skeleton = skeleton_for(assets, &parsed, &skeleton)?;
        let animation = if bytes.get(4..8) == Some(&4i32.to_le_bytes()) {
            Animation::parse_named(&bytes, &skeleton.bones)
        } else {
            Animation::parse(&bytes, skeleton.bones.len())
        }
        .with_context(|| format!("SKAN {file}"))?;
        bake(&skeleton, &animation)
    };
    let surfaces = surfaces
        .into_iter()
        .filter(|s| facts.draws(&s.name))
        // A surface no definition gives a material is not meant to be drawn on its own.
        .filter(|s| parsed.skins.contains_key(&s.name) || parsed.skins.contains_key("all"))
        .collect::<Vec<_>>();
    if surfaces.is_empty() {
        return Ok(None);
    }
    Ok(Some(Loaded {
        def: Definition {
            path: parsed.path,
            model: String::new(),
            scale: parsed.scale,
            skins: parsed.skins,
            animations: BTreeMap::new(),
        },
        surfaces,
        frame_time,
        offset: facts.offset,
    }))
}

/// Skin every kept frame into plain vertex positions, the form placed models already use.
fn bake(skeleton: &Skeleton, animation: &Animation) -> (Vec<tan::Surface>, f32) {
    let step = animation.frames.len().div_ceil(MAX_FRAMES).max(1);
    let poses = animation
        .frames
        .iter()
        .step_by(step)
        .map(|f| skeleton.global_pose(&f.pose))
        .collect::<Vec<_>>();
    let surfaces = skeleton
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
        .collect();
    (surfaces, animation.frame_time * step as f32)
}

/// What one definition resolves to, for `--arena-model`.
pub fn explain(assets: &mut Assets, path: &str) -> Result<()> {
    let text = expand(assets, path)?;
    let parsed = parse(&text)?;
    let facts = crate::decorations::model_facts(&text)?;
    println!("path {:?} skeleton {:?} scale {}", parsed.path, parsed.skeleton, parsed.scale);
    println!("invisible {} clip {:?} hidden {:?}", facts.invisible, facts.clip, facts.hidden);
    println!("{} animations, first {:?}", parsed.animations.len(), parsed.animations.iter().take(4).collect::<Vec<_>>());
    println!("{} surface skins: {:?}", parsed.skins.len(), parsed.skins.iter().take(4).collect::<Vec<_>>());
    match load(assets, path)? {
        Some(model) => println!(
            "draws {} surfaces, {} frames, names {:?}",
            model.surfaces.len(),
            model.surfaces[0].frames.len(),
            model.surfaces.iter().take(5).map(|s| &s.name).collect::<Vec<_>>()
        ),
        None => println!("draws nothing"),
    }
    Ok(())
}

/// Report how much of the game's model data loads, for `--arena-check`.
pub fn census(assets: &mut Assets) -> Result<()> {
    let names = assets
        .names()
        .filter(|n| n.starts_with("models/") && n.ends_with(".tik"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let (mut ok, mut empty) = (0, 0);
    let mut problems = BTreeMap::<String, Vec<String>>::new();
    for name in &names {
        match load(assets, name) {
            Ok(Some(_)) => ok += 1,
            Ok(None) => empty += 1,
            Err(error) => {
                let text = format!("{error:#}");
                let kind = text.rsplit(": ").next().unwrap_or(&text).to_owned();
                problems.entry(kind).or_default().push(name.clone());
            }
        }
    }
    println!(
        "{} model definitions: {ok} draw, {empty} draw nothing, {} failed",
        names.len(),
        problems.values().map(Vec::len).sum::<usize>()
    );
    let mut problems = problems.into_iter().collect::<Vec<_>>();
    problems.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    for (kind, list) in problems.iter().take(12) {
        println!("  {:>4} {kind}  e.g. {}", list.len(), list[0]);
    }
    let failed = crate::parts::census(assets)?;
    anyhow::ensure!(failed == 0, "{failed} models of rigid parts failed to load");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn later_statements_win_and_texture_paths_apply_only_to_files() {
        let parsed = parse(
            "setup { path models/a/ skelmodel base.skb surface m1 shader red.tga }
             setup { texturepath models/b surface m1 shader blue.tga surface m2 shader glow }
             animations { idle rest.ska { client { 0 sound x.wav } } walk other/walk.ska }",
        )
        .unwrap();
        assert_eq!(parsed.skeleton.as_deref(), Some("models/a/base.skb"));
        assert_eq!(parsed.skins["m1"], "models/b/blue.tga");
        assert_eq!(parsed.skins["m2"], "glow");
        assert_eq!(
            parsed.animations,
            [
                ("idle".to_string(), "models/a/rest.ska".to_string()),
                ("walk".to_string(), "other/walk.ska".to_string()),
            ]
        );
    }
    #[test]
    fn an_animation_block_may_name_its_own_folder() {
        let parsed = parse("setup { path p } animations models/q { idle a.ska { x } walk b.tan }").unwrap();
        assert_eq!(parsed.animations[0], ("idle".to_string(), "models/q/a.ska".to_string()));
        assert_eq!(parsed.animations[1], ("walk".to_string(), "models/q/b.tan".to_string()));
    }
    #[test]
    fn a_replacement_surface_moves_onto_the_shared_bones_by_name() {
        use crate::skeletal::{Bone, SkinVertex, Surface, Weight};
        let bone = |name: &str| Bone { parent: None, name: name.into() };
        let source = Skeleton {
            bones: vec![bone("head"), bone("neck")],
            surfaces: vec![Surface {
                name: "face".into(),
                indices: vec![],
                vertices: vec![SkinVertex {
                    uv: Vec2::ZERO,
                    weights: vec![Weight { bone: 0, amount: 1., offset: Vec3::X }],
                }],
            }],
        };
        let shared = [bone("root"), bone("NECK"), bone("Head")];
        let moved = replace_surface(&shared, &source, "face").unwrap();
        assert_eq!(moved.vertices[0].weights[0].bone, 2);
        assert!(replace_surface(&shared, &source, "other").is_none());
        // A bone the target lacks would tear the mesh apart, so the replacement is refused.
        assert!(replace_surface(&[bone("root")], &source, "face").is_none());
    }
    #[test]
    fn replacements_are_read_with_their_paths() {
        let parsed = parse("setup { replacesurface Material1 material1 models\\a\\b.skb models/a/b.skm surface m shader x.tga }").unwrap();
        assert_eq!(parsed.replacements, [("material1".to_string(), "material1".to_string(), "models/a/b.skb".to_string())]);
        assert!(parsed.skins.contains_key("m"));
    }
    #[test]
    fn a_leading_slash_names_the_same_file() {
        let parsed = parse("setup { path models/a } animations /models/char/b { sit sit.ska }").unwrap();
        assert_eq!(parsed.animations, [("sit".to_string(), "models/char/b/sit.ska".to_string())]);
    }
    #[test]
    fn block_comments_vanish_even_when_unterminated() {
        assert_eq!(strip_block_comments("a/*b*/c/*d"), "ac");
    }
    #[test]
    fn a_class_comes_from_the_entity_model_or_the_data_index() {
        let classes = BTreeMap::from([("door_a".to_string(), "models/door.tik".to_string())]);
        let entity = |pairs: &[(&str, &str)]| {
            pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>()
        };
        assert_eq!(entity_model(&entity(&[("classname", "door_a")]), &classes).unwrap(), "models/door.tik");
        assert_eq!(entity_model(&entity(&[("model", "fx/a.TIK")]), &classes).unwrap(), "models/fx/a.tik");
        assert!(entity_model(&entity(&[("model", "*3")]), &classes).is_none());
        assert!(entity_model(&entity(&[("classname", "info_splinepath"), ("model", "vehicle/galaxy.tik")]), &classes).is_none());
        assert!(entity_model(&entity(&[("classname", "func_spawn"), ("model", "fx/sparkle.tik")]), &classes).is_none(), "what it makes, not what it is");
        assert!(entity_model(&entity(&[("classname", "light")]), &classes).is_none());
    }
}
