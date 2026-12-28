//! The asset extractor: the player's own game files as glTF scenes, PNG textures and audio,
//! for Godot, Blender and fan machinima. Design: ArenaVM/docs/EXTRACTOR.md.
//!
//! Every exported scene records what it came from (`asset.extras.arenavm_source`), and the mod
//! packager refuses anything with that stamp, so a converted file cannot leak into a published
//! mod. Output is still the rights holders' content, and each folder says so.
use super::gltf::{Glb, Space};
use super::models;
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::materials::{Blend, FaceSide};
use crate::skeletal::{Animation, Skeleton, Transform};
use crate::texture::{self, MaterialSpec};
use anyhow::{Context, Result};
use image::ImageEncoder;
use macroquad::prelude::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const NOTICE: &str = "These files were converted from your own copy of a game by ArenaVM.\n\
They are still that game's content and belong to its rights holders.\n\
They are for your personal use. Do not redistribute them or include them in a published mod.\n\
Publishing a video made with them is your decision: read the rights holders' policies first.\n";

const NOTHING_TO_DRAW: &str = "the definition draws no surfaces";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lighting {
    /// The map's own baked lightmaps, in `TEXCOORD_1`.
    Original,
    /// No lightmaps; the map's lights as glTF lights, for re-lighting.
    Relight,
}

pub struct Options {
    pub out: PathBuf,
    pub lighting: Lighting,
    /// Animation names to keep; empty keeps all.
    pub anims: Vec<String>,
    /// Metres per engine unit.
    pub scale: f32,
}

/// Why a batch of work stopped short, kept per item so one bad asset does not end the run.
pub fn run(assets: &mut Assets, kind: &str, name: &str, options: &Options) -> Result<()> {
    std::fs::create_dir_all(&options.out)
        .with_context(|| format!("Creating {}", options.out.display()))?;
    std::fs::write(options.out.join("NOTICE.txt"), NOTICE)?;
    let mut manifest = Vec::new();
    let (mut failed, mut skipped) = (0, 0);
    let mut one = |label: &str, result: Result<Vec<Value>>| match result {
        Ok(entries) => {
            println!("OK {label}");
            manifest.extend(entries);
        }
        // Many definitions are pure data: shared animation lists, AI tables, weapon stats.
        Err(error) if format!("{error:#}").contains(NOTHING_TO_DRAW) => skipped += 1,
        Err(error) => {
            failed += 1;
            println!("FAIL {label}: {error:#}");
        }
    };
    match kind {
        "map" => {
            let names = if name == "all" { super::maps(assets) } else { vec![name.to_owned()] };
            let specs = texture::read_materials(assets)?;
            let classes = models::class_index(assets)?;
            for map in names {
                let result = export_map(assets, &map, &specs, &classes, options);
                one(&map, result);
            }
        }
        "model" => {
            let names = if name == "all" {
                assets
                    .names()
                    .filter(|n| n.starts_with("models/") && n.ends_with(".tik"))
                    .map(str::to_owned)
                    .collect()
            } else {
                vec![model_path(name)]
            };
            let specs = texture::read_materials(assets)?;
            for model in names {
                let result = export_model(assets, &model, &specs, options);
                one(&model, result);
            }
        }
        "files" => {
            let result = export_files(assets, options);
            one("files", result);
        }
        other => anyhow::bail!("--extract needs map, model or files, not {other}"),
    }
    std::fs::write(
        options.out.join("manifest.json"),
        serde_json::to_vec_pretty(&json!({
            "generator": format!("ArenaVM {}", env!("CARGO_PKG_VERSION")),
            "game": crate::games::active().slug,
            "files": manifest,
        }))?,
    )?;
    println!("{} written, {skipped} draw nothing, {failed} failed", manifest.len());
    // In a whole-game export some definitions name files the data itself lacks. Those are listed
    // above; only asking for one specific thing and not getting it is an error.
    anyhow::ensure!(failed == 0 || name == "all", "{name} could not be exported");
    Ok(())
}

fn model_path(name: &str) -> String {
    let name = name.replace('\\', "/").to_ascii_lowercase();
    let name = if name.starts_with("models/") { name } else { format!("models/{name}") };
    if name.ends_with(".tik") { name } else { format!("{name}.tik") }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The stamp every exported scene carries, and the packager checks for.
fn stamp(path: &str, bytes: &[u8]) -> Value {
    json!({"arenavm_source": {"game": crate::games::active().slug, "path": path, "sha256": digest(bytes)}})
}

fn write(options: &Options, relative: &str, bytes: &[u8], source: &str, hash: String) -> Result<Value> {
    let path = options.out.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, bytes).with_context(|| format!("Writing {}", path.display()))?;
    Ok(json!({"file": relative, "source": source, "source_sha256": hash, "bytes": bytes.len()}))
}

fn encode_png(image: &texture::RgbaImage) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new(&mut out).write_image(
        &image.pixels,
        image.width as u32,
        image.height as u32,
        image::ColorType::Rgba8,
    )?;
    Ok(out)
}

/// One scene's materials: each shader once, each image once.
struct Materials<'a> {
    specs: &'a BTreeMap<String, MaterialSpec>,
    by_name: BTreeMap<String, usize>,
    textures: BTreeMap<String, usize>,
}
impl<'a> Materials<'a> {
    fn new(specs: &'a BTreeMap<String, MaterialSpec>) -> Self {
        Self { specs, by_name: BTreeMap::new(), textures: BTreeMap::new() }
    }
    fn texture(&mut self, glb: &mut Glb, assets: &mut Assets, image: &str) -> Option<usize> {
        let path = texture::resolve(assets, image, &BTreeMap::new())?;
        if let Some(&index) = self.textures.get(&path) {
            return Some(index);
        }
        let decoded = texture::decode(assets, &path).ok()?;
        let png = encode_png(&decoded).ok()?;
        let index = glb.texture(&path, &png);
        self.textures.insert(path, index);
        Some(index)
    }
    /// An approximate PBR material, with the shader's full description in `extras`. Lightmaps
    /// reach importers as an occlusion texture on UV set 1, which glTF can state natively.
    fn material(&mut self, glb: &mut Glb, assets: &mut Assets, name: &str, lightmap: Option<usize>) -> usize {
        let key = name.to_ascii_lowercase();
        let lookup = format!("{key}|{}", lightmap.is_some());
        if let Some(&index) = self.by_name.get(&lookup) {
            return index;
        }
        let spec = self.specs.get(&key).or_else(|| {
            key.rsplit_once('.').and_then(|(stem, _)| self.specs.get(stem))
        });
        let base = spec.and_then(|s| base_stage(&s.stages));
        let image = base.and_then(|s| s.images.first().cloned()).unwrap_or_else(|| key.clone());
        let tex = self
            .texture(glb, assets, &image)
            .or_else(|| texture::resolve(assets, &key, self.specs).and_then(|_| self.texture(glb, assets, &key)));
        let blend = base.map_or(Blend::Opaque, |s| s.blend);
        let additive = matches!(blend, Blend::Add | Blend::AlphaAdd | Blend::ColorAdd);
        let mut pbr = json!({"metallicFactor": 0.0, "roughnessFactor": 1.0});
        if let (Some(tex), false) = (tex, additive) {
            pbr["baseColorTexture"] = json!({"index": tex});
        }
        if additive {
            // glTF cannot add light to what is behind a surface. Nearly transparent black with an
            // emissive texture is the closest plain stand-in; the Blender add-on makes it exact.
            pbr["baseColorFactor"] = json!([0.0, 0.0, 0.0, 0.2]);
        }
        let mut material = json!({
            "name": key,
            "pbrMetallicRoughness": pbr,
            "doubleSided": spec.map_or(true, |s| s.face_side == FaceSide::Both),
            "extras": {
                "arenavm_shader": key,
                "arenavm_additive": additive,
                "arenavm_stages": spec.map_or(Vec::new(), |s| s.stages.iter().map(|p| json!({
                    "images": p.images,
                    "blend": format!("{:?}", p.blend),
                    "fps": p.fps,
                    "mods": format!("{:?}", p.mods),
                    "rgb_wave": p.rgb.as_ref().map(|w| format!("{w:?}")),
                    "environment": p.environment,
                })).collect::<Vec<_>>()),
            },
        });
        if additive {
            material["alphaMode"] = json!("BLEND");
            material["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
            if let Some(tex) = tex {
                material["emissiveTexture"] = json!({"index": tex});
            }
        } else if base.is_some_and(|s| s.alpha_test > 0) {
            material["alphaMode"] = json!("MASK");
            material["alphaCutoff"] = json!(0.5);
        } else if spec.is_some_and(|s| s.transparent) && matches!(blend, Blend::Alpha) {
            material["alphaMode"] = json!("BLEND");
        }
        if spec.is_some_and(|s| s.unlit) && !additive {
            material["extensions"] = json!({"KHR_materials_unlit": {}});
            glb.use_extension("KHR_materials_unlit");
        }
        if let Some(index) = lightmap {
            material["occlusionTexture"] = json!({"index": index, "texCoord": 1});
        }
        glb.materials.push(material);
        let index = glb.materials.len() - 1;
        self.by_name.insert(lookup, index);
        index
    }
}

/// The stage that best stands for a surface in a single PBR material: its diffuse texture, not
/// a reflection, glow or lightmap layered with it.
fn base_stage(stages: &[crate::materials::Stage]) -> Option<&crate::materials::Stage> {
    let usable = |p: &&crate::materials::Stage| {
        !p.images.iter().any(|i| i == "$lightmap" || i == "$whiteimage" || i == "*white")
    };
    let diffuse = |p: &&crate::materials::Stage| {
        !p.environment && !p.detail && p.vector_uv.is_none()
    };
    let adds = |p: &&crate::materials::Stage| {
        matches!(p.blend, Blend::Add | Blend::AlphaAdd | Blend::ColorAdd)
    };
    stages.iter().filter(usable).find(|p| diffuse(p) && !adds(p))
        .or_else(|| stages.iter().filter(usable).find(|p| !p.environment && !adds(p)))
        .or_else(|| stages.iter().filter(usable).find(diffuse))
        .or_else(|| stages.iter().find(usable))
}

/// Lightmaps as one atlas, with the overbright doubling applied, as the renderer does.
fn lightmap_atlas(map: &Bsp) -> Option<(texture::RgbaImage, usize, usize)> {
    let count = map.lightmaps.len() / 49152;
    if count == 0 {
        return None;
    }
    let cols = 8usize;
    let rows = count.div_ceil(cols);
    let (width, height) = (cols * 128, rows * 128);
    let mut pixels = vec![255u8; width * height * 4];
    for i in 0..count {
        for y in 0..128 {
            for x in 0..128 {
                let src = i * 49152 + (y * 128 + x) * 3;
                let dst = ((i / cols * 128 + y) * width + i % cols * 128 + x) * 4;
                for c in 0..3 {
                    pixels[dst + c] = map.lightmaps[src + c].saturating_mul(2);
                }
            }
        }
    }
    Some((texture::RgbaImage { width: width as u16, height: height as u16, pixels }, cols, rows))
}

#[derive(Default)]
struct Primitive {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uv: Vec<Vec2>,
    light_uv: Vec<Vec2>,
    indices: Vec<u32>,
}

fn export_map(
    assets: &mut Assets,
    name: &str,
    specs: &BTreeMap<String, MaterialSpec>,
    classes: &BTreeMap<String, String>,
    options: &Options,
) -> Result<Vec<Value>> {
    let source = format!("maps/{name}.bsp");
    let bytes = assets.read(&source)?;
    let map = Bsp::parse(&bytes)?;
    let space = Space { scale: options.scale };
    let mut glb = Glb::default();
    let mut materials = Materials::new(specs);
    let atlas = (options.lighting == Lighting::Original).then(|| lightmap_atlas(&map)).flatten();
    let atlas_texture = match &atlas {
        Some((image, ..)) => Some(glb.texture("lightmap-atlas", &encode_png(image)?)),
        None => None,
    };
    let grid = atlas.as_ref().map(|(_, c, r)| (*c as f32, *r as f32));

    // Which entity owns which inline model, so a door arrives as a named, separate object.
    let mut owners = BTreeMap::new();
    for e in &map.entities {
        if let Some(i) = e.get("model").and_then(|m| m.strip_prefix('*')).and_then(|m| m.parse::<usize>().ok()) {
            owners.insert(i, e);
        }
    }
    let mut roots = Vec::new();
    for (index, model) in map.models.iter().enumerate() {
        let mut groups = BTreeMap::<usize, Primitive>::new();
        for si in model.surfaces.clone() {
            let surface = &map.surfaces[si];
            let shader = &map.shaders[surface.shader];
            let spec = specs.get(&shader.name.to_ascii_lowercase());
            if ![1, 2, 3, crate::bsp::TERRAIN].contains(&surface.kind)
                || shader.flags & 0x80 != 0
                || shader.flags & 4 != 0
                || spec.is_some_and(|s| s.hidden || s.sky)
            {
                continue;
            }
            let (vertices, indices) = map.triangulate(surface);
            if indices.is_empty() {
                continue;
            }
            let group = groups.entry(surface.shader).or_default();
            let start = group.positions.len() as u32;
            for v in &vertices {
                group.positions.push(space.point(v.position));
                group.normals.push(space.direction(v.normal).normalize_or_zero());
                group.uv.push(v.uv);
                group.light_uv.push(match grid {
                    Some((cols, rows)) if surface.lightmap >= 0 => {
                        let tile = surface.lightmap as f32;
                        vec2(
                            ((tile % cols) + v.light_uv.x.clamp(0.002, 0.998)) / cols,
                            ((tile / cols).floor() + v.light_uv.y.clamp(0.002, 0.998)) / rows,
                        )
                    }
                    _ => Vec2::ZERO,
                });
            }
            group.indices.extend(indices.iter().map(|&i| i as u32 + start));
        }
        if groups.is_empty() {
            continue;
        }
        let mut primitives = Vec::new();
        for (shader, group) in groups {
            let shader_name = map.shaders[shader].name.clone();
            let lit = specs.get(&shader_name.to_ascii_lowercase()).is_none_or(|s| !s.unlit);
            let material = materials.material(&mut glb, assets, &shader_name, atlas_texture.filter(|_| lit));
            let mut attributes = json!({
                "POSITION": glb.positions(&group.positions),
                "NORMAL": glb.vec3s(&group.normals),
                "TEXCOORD_0": glb.vec2s(&group.uv),
            });
            if atlas_texture.is_some() {
                attributes["TEXCOORD_1"] = json!(glb.vec2s(&group.light_uv));
            }
            primitives.push(json!({
                "attributes": attributes,
                "indices": glb.indices(&group.indices),
                "material": material,
            }));
        }
        let owner = owners.get(&index);
        let label = if index == 0 {
            "world".to_owned()
        } else {
            owner
                .and_then(|e| e.get("targetname").or_else(|| e.get("classname")))
                .map_or_else(|| format!("model-{index}"), |n| format!("{n}"))
        };
        glb.meshes.push(json!({"name": label, "primitives": primitives}));
        let mut node = json!({"name": label, "mesh": glb.meshes.len() - 1});
        if let Some(owner) = owner {
            node["extras"] = json!(owner);
        }
        roots.push(glb.node(node));
    }

    // Placed props share one mesh per model, posed in their resting first frame.
    let mut placed = BTreeMap::<String, Option<(usize, f32)>>::new();
    let mut children = Vec::new();
    let mut lights = Vec::new();
    for e in &map.entities {
        let class = e.get("classname").map(String::as_str).unwrap_or("");
        let origin = e.get("origin").and_then(|s| crate::bsp::vector(s));
        if class == "worldspawn" || e.get("model").is_some_and(|m| m.starts_with('*')) {
            continue;
        }
        let Some(origin) = origin else { continue };
        if class == "light" {
            if options.lighting == Lighting::Relight {
                let value = e.get("light").and_then(|v| v.parse::<f32>().ok()).unwrap_or(300.);
                let colour = e.get("_color").or_else(|| e.get("color"))
                    .and_then(|s| crate::bsp::vector(s)).unwrap_or(Vec3::ONE);
                glb.lights.push(json!({
                    "type": "point",
                    "color": colour.to_array(),
                    "intensity": value * 0.05,
                }));
                glb.use_extension("KHR_lights_punctual");
                let light = glb.lights.len() - 1;
                lights.push(glb.node(json!({
                    "name": e.get("targetname").map_or("light", String::as_str),
                    "translation": space.point(origin).to_array(),
                    "extensions": {"KHR_lights_punctual": {"light": light}},
                })));
            }
            continue;
        }
        let rotation = space.rotation(crate::decorations::rotation(e));
        let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok())
            .filter(|s| s.is_finite() && *s > 0.).unwrap_or(1.);
        let mut node = json!({
            "name": e.get("targetname").map_or(class, String::as_str),
            "translation": space.point(origin).to_array(),
            "rotation": rotation.to_array(),
            "extras": e,
        });
        if let Some(path) = models::entity_model(e, classes).filter(|_| !models::baked_into_map(e)) {
            let mesh = *placed.entry(path.clone()).or_insert_with(|| {
                static_mesh(&mut glb, assets, &path, &mut materials, &space).ok().flatten()
            });
            if let Some((mesh, model_scale)) = mesh {
                let size = scale * model_scale;
                node["mesh"] = json!(mesh);
                node["scale"] = json!([size, size, size]);
            }
        }
        children.push(glb.node(node));
    }
    if !children.is_empty() {
        roots.push(glb.node(json!({"name": "entities", "children": children})));
    }
    if !lights.is_empty() {
        roots.push(glb.node(json!({"name": "lights", "children": lights})));
    }
    let out = glb.finish(&roots, stamp(&source, &bytes));
    Ok(vec![write(options, &format!("maps/{name}.glb"), &out, &source, digest(&bytes))?])
}

/// First-frame mesh of a model: its mesh index and the scale its definition asks for.
fn static_mesh(
    glb: &mut Glb,
    assets: &mut Assets,
    path: &str,
    materials: &mut Materials,
    space: &Space,
) -> Result<Option<(usize, f32)>> {
    let Some(model) = models::load(assets, path)? else { return Ok(None) };
    let mut primitives = Vec::new();
    for surface in &model.surfaces {
        let Some(positions) = surface.frames.first() else { continue };
        let positions = positions.iter().map(|p| space.point(*p)).collect::<Vec<_>>();
        let material = material_for(glb, assets, materials, &model.def.skins, &model.def.path, &surface.name);
        let normals = smooth_normals(&positions, &surface.indices);
        primitives.push(json!({
            "attributes": {
                "POSITION": glb.positions(&positions),
                "NORMAL": glb.vec3s(&normals),
                "TEXCOORD_0": glb.vec2s(&surface.uv),
            },
            "indices": glb.indices(&surface.indices.iter().map(|&i| i as u32).collect::<Vec<_>>()),
            "material": material,
        }));
    }
    if primitives.is_empty() {
        return Ok(None);
    }
    glb.meshes.push(json!({"name": path, "primitives": primitives}));
    Ok(Some((glb.meshes.len() - 1, model.def.scale)))
}

fn material_for(
    glb: &mut Glb,
    assets: &mut Assets,
    materials: &mut Materials,
    skins: &BTreeMap<String, String>,
    path: &str,
    surface: &str,
) -> usize {
    let skin = skins
        .get(surface)
        .or_else(|| skins.get("all"))
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let name = if materials.specs.contains_key(&skin) || skin.contains('/') {
        skin
    } else {
        format!("{path}/{skin}")
    };
    materials.material(glb, assets, &name, None)
}

fn smooth_normals(positions: &[Vec3], indices: &[u16]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    for tri in indices.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        // TAN and skeletal front faces wind clockwise; glTF expects counter-clockwise normals.
        let n = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        for i in [a, b, c] {
            normals[i] += n;
        }
    }
    normals.iter().map(|n| n.normalize_or_zero()).collect()
}

/// The rigid transform carrying points `from` onto `to`, by Horn's closed-form quaternion
/// method (largest eigenvector found by shifted power iteration).
fn align(from: &[Vec3], to: &[Vec3]) -> Transform {
    let count = from.len() as f32;
    let (cf, ct) = (from.iter().sum::<Vec3>() / count, to.iter().sum::<Vec3>() / count);
    let mut s = [[0f32; 3]; 3];
    for (a, b) in from.iter().zip(to) {
        let (a, b) = ((*a - cf).to_array(), (*b - ct).to_array());
        for (i, row) in s.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell += a[i] * b[j];
            }
        }
    }
    let n = [
        [s[0][0] + s[1][1] + s[2][2], s[1][2] - s[2][1], s[2][0] - s[0][2], s[0][1] - s[1][0]],
        [s[1][2] - s[2][1], s[0][0] - s[1][1] - s[2][2], s[0][1] + s[1][0], s[2][0] + s[0][2]],
        [s[2][0] - s[0][2], s[0][1] + s[1][0], s[1][1] - s[0][0] - s[2][2], s[1][2] + s[2][1]],
        [s[0][1] - s[1][0], s[2][0] + s[0][2], s[1][2] + s[2][1], s[2][2] - s[0][0] - s[1][1]],
    ];
    let shift = n.iter().flatten().map(|v| v.abs()).sum::<f32>().max(1e-6);
    let mut q = [1f32, 0.1, 0.1, 0.1];
    for _ in 0..80 {
        let mut next = [0f32; 4];
        for i in 0..4 {
            for j in 0..4 {
                next[i] += (n[i][j] + if i == j { shift } else { 0. }) * q[j];
            }
        }
        let length = next.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-12);
        q = next.map(|v| v / length);
    }
    let rotation = Quat::from_xyzw(q[1], q[2], q[3], q[0]).normalize();
    Transform { rotation, translation: ct - rotation * cf }
}

/// These formats keep no bind pose: each vertex stores an offset per bone. Bones that share
/// vertices were rigidly related when the model was authored, so their offsets determine it.
/// Bones with too little shared data use their place in `fallback`.
pub fn bind_pose(skeleton: &Skeleton, fallback: &[Transform]) -> Vec<Transform> {
    skeleton
        .bones
        .iter()
        .enumerate()
        .map(|(bone, info)| {
            let Some(parent) = info.parent else { return fallback[bone] };
            let (mut own, mut theirs) = (Vec::new(), Vec::new());
            for surface in &skeleton.surfaces {
                for vertex in &surface.vertices {
                    let a = vertex.weights.iter().find(|w| w.bone == bone);
                    let b = vertex.weights.iter().find(|w| w.bone == parent);
                    if let (Some(a), Some(b)) = (a, b) {
                        own.push(a.offset);
                        theirs.push(b.offset);
                    }
                }
            }
            // A spread-out set is needed to pin down a rotation.
            if own.len() >= 6 {
                let center = own.iter().sum::<Vec3>() / own.len() as f32;
                let spread = own.iter().map(|p| (*p - center).length()).sum::<f32>() / own.len() as f32;
                if spread > 0.05 {
                    return align(&own, &theirs);
                }
            }
            fallback[bone]
        })
        .collect()
}

fn global(skeleton: &Skeleton, local: &[Transform]) -> Vec<Transform> {
    skeleton.global_pose(local)
}

fn matrix(t: Transform) -> Mat4 {
    Mat4::from_rotation_translation(t.rotation, t.translation)
}

/// How far linear skinning from the recovered bind pose lands from the engine's own skinning,
/// as a worst vertex distance, for one pose. Reported so a poor rig is visible, never hidden.
pub fn skinning_error(skeleton: &Skeleton, bind_world: &[Transform], pose_world: &[Transform]) -> f32 {
    let mut worst = 0f32;
    for surface in &skeleton.surfaces {
        for vertex in &surface.vertices {
            let rest = vertex.position(bind_world);
            let exact = vertex.position(pose_world);
            let mut skinned = Vec3::ZERO;
            for w in &vertex.weights {
                let g = matrix(pose_world[w.bone]) * matrix(bind_world[w.bone]).inverse();
                skinned += g.transform_point3(rest) * w.amount;
            }
            worst = worst.max(skinned.distance(exact));
        }
    }
    worst
}

fn export_model(
    assets: &mut Assets,
    path: &str,
    specs: &BTreeMap<String, MaterialSpec>,
    options: &Options,
) -> Result<Vec<Value>> {
    let source_bytes = assets.read(path)?;
    let text = models::expand(assets, path)?;
    let parsed = models::parse(&text)?;
    let facts = crate::decorations::model_facts(&text).ok();
    let hidden = facts.map(|f| f.hidden).unwrap_or_default();
    let relative = format!("{}.glb", path.trim_end_matches(".tik"));
    let skeletal = parsed.skeleton.clone().filter(|s| assets.contains(s));
    let Some(skeleton_path) = skeletal else {
        return export_vertex_model(assets, path, specs, options, &relative, &source_bytes);
    };
    let skeleton = models::skeleton_for(assets, &parsed, &skeleton_path)?;
    let space = Space { scale: options.scale * parsed.scale };

    let mut clips = Vec::new();
    for (name, file) in &parsed.animations {
        if !file.ends_with(".ska") || !assets.contains(file) {
            continue;
        }
        if !options.anims.is_empty() && !options.anims.iter().any(|a| a.eq_ignore_ascii_case(name)) {
            continue;
        }
        if clips.iter().any(|(n, _): &(String, Animation)| n == name) {
            continue;
        }
        let bytes = assets.read(file)?;
        match read_animation(&bytes, &skeleton) {
            Ok(animation) => clips.push((name.clone(), animation)),
            Err(error) => println!("  clip {name}: {error:#}"),
        }
    }
    // Any pose will do as a fallback for bones without shared vertices; an idle is the likeliest
    // to be close to how the model was authored.
    let fallback = clips
        .iter()
        .find(|(n, _)| n.starts_with("idle"))
        .or_else(|| clips.first())
        .map(|(_, a)| a.frames[0].pose.clone())
        .unwrap_or_else(|| vec![Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO }; skeleton.bones.len()]);
    let bind_local = bind_pose(&skeleton, &fallback);
    let bind_world = global(&skeleton, &bind_local);

    let mut worst = 0f32;
    for (_, clip) in clips.iter().take(6) {
        let pose = global(&skeleton, &clip.frames[clip.frames.len() / 2].pose);
        worst = worst.max(skinning_error(&skeleton, &bind_world, &pose));
    }

    let mut glb = Glb::default();
    let mut materials = Materials::new(specs);
    let mut primitives = Vec::new();
    for surface in &skeleton.surfaces {
        if hidden.contains("all") || hidden.contains(&surface.name) {
            continue;
        }
        if !parsed.skins.contains_key(&surface.name) && !parsed.skins.contains_key("all") {
            continue;
        }
        let positions = surface.vertices.iter().map(|v| space.point(v.position(&bind_world))).collect::<Vec<_>>();
        let uv = surface.vertices.iter().map(|v| v.uv).collect::<Vec<_>>();
        let mut joints = Vec::with_capacity(positions.len());
        let mut weights = Vec::with_capacity(positions.len());
        for vertex in &surface.vertices {
            let mut sorted = vertex.weights.iter().collect::<Vec<_>>();
            sorted.sort_by(|a, b| b.amount.total_cmp(&a.amount));
            let (mut j, mut w) = ([0u16; 4], [0f32; 4]);
            for (slot, weight) in sorted.iter().take(4).enumerate() {
                j[slot] = weight.bone as u16;
                w[slot] = weight.amount;
            }
            let total: f32 = w.iter().sum();
            if total > 0. {
                for value in &mut w {
                    *value /= total;
                }
            } else {
                w[0] = 1.;
            }
            joints.push(j);
            weights.push(w);
        }
        let material = material_for(&mut glb, assets, &mut materials, &parsed.skins, &parsed.path, &surface.name);
        let normals = smooth_normals(&positions, &surface.indices);
        primitives.push(json!({
            "attributes": {
                "POSITION": glb.positions(&positions),
                "NORMAL": glb.vec3s(&normals),
                "TEXCOORD_0": glb.vec2s(&uv),
                "JOINTS_0": glb.joints(&joints),
                "WEIGHTS_0": glb.weights(&weights),
            },
            "indices": glb.indices(&surface.indices.iter().map(|&i| i as u32).collect::<Vec<_>>()),
            "material": material,
        }));
    }
    anyhow::ensure!(!primitives.is_empty(), NOTHING_TO_DRAW);

    // One joint node per bone, in bone order so bone indices are joint indices.
    let first_joint = glb.nodes.len();
    let children = |bone: usize| {
        skeleton.bones.iter().enumerate()
            .filter(|(_, b)| b.parent == Some(bone))
            .map(|(i, _)| i + first_joint)
            .collect::<Vec<_>>()
    };
    for (i, bone) in skeleton.bones.iter().enumerate() {
        let mut node = json!({
            "name": bone.name,
            "translation": space.point(bind_local[i].translation).to_array(),
            "rotation": space.rotation(bind_local[i].rotation).to_array(),
        });
        let kids = children(i);
        if !kids.is_empty() {
            node["children"] = json!(kids);
        }
        glb.node(node);
    }
    let roots_of_skeleton = skeleton.bones.iter().enumerate()
        .filter(|(_, b)| b.parent.is_none())
        .map(|(i, _)| i + first_joint)
        .collect::<Vec<_>>();
    let inverse = bind_world.iter().map(|t| {
        Mat4::from_rotation_translation(space.rotation(t.rotation), space.point(t.translation)).inverse()
    }).collect::<Vec<_>>();
    let matrices = glb.matrices(&inverse);
    glb.skins.push(json!({
        "name": "skeleton",
        "joints": (first_joint..first_joint + skeleton.bones.len()).collect::<Vec<_>>(),
        "inverseBindMatrices": matrices,
    }));
    glb.meshes.push(json!({"name": path, "primitives": primitives}));
    let body = glb.node(json!({"name": "body", "mesh": 0, "skin": 0}));
    let mut top = roots_of_skeleton;
    top.push(body);
    let root = glb.node(json!({"name": path, "children": top}));

    for (name, clip) in &clips {
        let times = (0..clip.frames.len()).map(|f| f as f32 * clip.frame_time).collect::<Vec<_>>();
        let time = glb.times(&times);
        let mut samplers = Vec::new();
        let mut channels = Vec::new();
        for bone in 0..skeleton.bones.len() {
            let translation = clip.frames.iter().map(|f| space.point(f.pose[bone].translation)).collect::<Vec<_>>();
            let rotation = clip.frames.iter().map(|f| space.rotation(f.pose[bone].rotation)).collect::<Vec<_>>();
            let t = glb.animation_vec3(&translation);
            let r = glb.animation_quats(&rotation);
            samplers.push(json!({"input": time, "output": t, "interpolation": "LINEAR"}));
            channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": first_joint + bone, "path": "translation"}}));
            samplers.push(json!({"input": time, "output": r, "interpolation": "LINEAR"}));
            channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": first_joint + bone, "path": "rotation"}}));
        }
        glb.animations.push(json!({"name": name, "samplers": samplers, "channels": channels}));
    }
    println!("  {} bones, {} clips, skinning error up to {:.2} units", skeleton.bones.len(), clips.len(), worst);
    let out = glb.finish(&[root], stamp(path, &source_bytes));
    Ok(vec![write(options, &relative, &out, path, digest(&source_bytes))?])
}

fn read_animation(bytes: &[u8], skeleton: &Skeleton) -> Result<Animation> {
    if bytes.get(4..8) == Some(&4i32.to_le_bytes()) {
        Animation::parse_named(bytes, &skeleton.bones)
    } else {
        Animation::parse(bytes, skeleton.bones.len())
    }
}

/// A TAN model: a mesh, with morph targets when the chosen animation moves.
fn export_vertex_model(
    assets: &mut Assets,
    path: &str,
    specs: &BTreeMap<String, MaterialSpec>,
    options: &Options,
    relative: &str,
    source_bytes: &[u8],
) -> Result<Vec<Value>> {
    let model = models::load(assets, path)?.context(NOTHING_TO_DRAW)?;
    let space = Space { scale: options.scale * model.def.scale };
    let mut glb = Glb::default();
    let mut materials = Materials::new(specs);
    let mut primitives = Vec::new();
    let frames = model.surfaces.first().map_or(1, |s| s.frames.len());
    // Each frame is a whole morph target, so very long loops stay as their first frames.
    let kept = frames.min(240);
    for surface in &model.surfaces {
        let base = surface.frames[0].iter().map(|p| space.point(*p)).collect::<Vec<_>>();
        let material = material_for(&mut glb, assets, &mut materials, &model.def.skins, &model.def.path, &surface.name);
        let normals = smooth_normals(&base, &surface.indices);
        let mut primitive = json!({
            "attributes": {
                "POSITION": glb.positions(&base),
                "NORMAL": glb.vec3s(&normals),
                "TEXCOORD_0": glb.vec2s(&surface.uv),
            },
            "indices": glb.indices(&surface.indices.iter().map(|&i| i as u32).collect::<Vec<_>>()),
            "material": material,
        });
        if kept > 1 {
            let targets = surface.frames[1..kept].iter().map(|frame| {
                let deltas = frame.iter().zip(&base).map(|(p, b)| space.point(*p) - *b).collect::<Vec<_>>();
                json!({"POSITION": glb.positions(&deltas)})
            }).collect::<Vec<_>>();
            primitive["targets"] = json!(targets);
        }
        primitives.push(primitive);
    }
    glb.meshes.push(json!({"name": path, "primitives": primitives, "weights": vec![0.0; kept.saturating_sub(1)]}));
    let root = glb.node(json!({"name": path, "mesh": 0}));
    if kept > 1 {
        let times = (0..kept).map(|f| f as f32 * model.frame_time).collect::<Vec<_>>();
        let mut weights = Vec::with_capacity(kept * (kept - 1));
        for frame in 0..kept {
            for target in 1..kept {
                weights.push(if frame == target { 1. } else { 0. });
            }
        }
        let input = glb.times(&times);
        let output = glb.scalars(&weights);
        glb.animations.push(json!({
            "name": "idle",
            "samplers": [{"input": input, "output": output, "interpolation": "LINEAR"}],
            "channels": [{"sampler": 0, "target": {"node": root, "path": "weights"}}],
        }));
    }
    let out = glb.finish(&[root], stamp(path, source_bytes));
    Ok(vec![write(options, relative, &out, path, digest(source_bytes))?])
}

/// Textures as PNG, plus sound and music as they are. Never the game's programs or the source
/// code some archives contain, which is not game content a player needs. Of localised files, only
/// those of the language played.
fn export_files(assets: &mut Assets, options: &Options) -> Result<Vec<Value>> {
    let names = assets.names().map(str::to_owned).collect::<Vec<_>>();
    let mut manifest = Vec::new();
    let mut failures = 0;
    let language = crate::games::active().rules.files.language;
    for name in names {
        let foreign = language.is_some_and(|(folder, ours)| name.strip_prefix(folder).is_some_and(|r| !r.starts_with(ours)));
        if name.starts_with("code/") || foreign {
            continue;
        }
        let extension = name.rsplit('.').next().unwrap_or("");
        let result = match extension {
            "dds" | "tga" | "jpg" | "ftx" => (|| {
                let bytes = assets.read(&name)?;
                let image = texture::decode(assets, &name)?;
                let png = encode_png(&image)?;
                let stem = name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s);
                write(options, &format!("{stem}.png"), &png, &name, digest(&bytes))
            })(),
            "wav" | "mp3" | "ogg" => (|| {
                let bytes = assets.read(&name)?;
                write(options, &name, &bytes, &name, digest(&bytes))
            })(),
            _ => continue,
        };
        match result {
            Ok(entry) => manifest.push(entry),
            Err(error) => {
                failures += 1;
                println!("  {name}: {error:#}");
            }
        }
    }
    println!("  {} files written, {failures} could not be converted", manifest.len());
    Ok(manifest)
}

/// Bind pose and skinning checks need only small hand-made rigs.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::skeletal::{Bone, SkinVertex, Surface, Weight};
    fn bone(parent: Option<usize>, name: &str) -> Bone {
        Bone { parent, name: name.into() }
    }
    #[test]
    fn the_base_texture_is_the_diffuse_layer_not_its_reflection_or_glow() {
        let specs = crate::materials::parse(
            "wall\n{\n{\nmap env\ntcGen environment\n}\n{\nmap glow\nblendfunc add\n}\n{\nmap metal\nblendfunc blend\n}\n{\nmap $lightmap\nblendfunc filter\n}\n}\nfx\n{\n{\nmap spark\nblendfunc add\n}\n}",
        ).unwrap();
        assert_eq!(base_stage(&specs["wall"].stages).unwrap().images[0], "metal");
        assert_eq!(base_stage(&specs["fx"].stages).unwrap().images[0], "spark");
    }
    #[test]
    fn alignment_recovers_a_known_rigid_transform() {
        let truth = Transform { rotation: Quat::from_euler(EulerRot::XYZ, 0.3, -0.7, 1.1), translation: vec3(4., -2., 9.) };
        let from = vec![vec3(1., 0., 0.), vec3(0., 2., 0.), vec3(0., 0., 3.), vec3(1., 1., 1.), vec3(-2., 1., 0.5)];
        let to = from.iter().map(|p| truth.point(*p)).collect::<Vec<_>>();
        let found = align(&from, &to);
        for (a, b) in from.iter().zip(&to) {
            assert!(found.point(*a).distance(*b) < 1e-3, "{} vs {}", found.point(*a), b);
        }
    }
    #[test]
    fn a_shared_vertex_set_gives_the_authored_bind_and_exact_skinning() {
        // Two bones, authored with a known relation; every vertex is bound to both.
        let relation = Transform { rotation: Quat::from_rotation_z(0.8), translation: vec3(0., 0., 10.) };
        let points = [vec3(1., 0., 0.), vec3(0., 3., 0.), vec3(0., 0., 2.), vec3(2., 2., 1.), vec3(-1., 1., 4.), vec3(3., -2., 2.)];
        let vertices = points.iter().map(|p| SkinVertex {
            uv: Vec2::ZERO,
            weights: vec![
                Weight { bone: 0, amount: 0.5, offset: relation.point(*p) },
                Weight { bone: 1, amount: 0.5, offset: *p },
            ],
        }).collect();
        let skeleton = Skeleton {
            bones: vec![bone(None, "a"), bone(Some(0), "b")],
            surfaces: vec![Surface { name: "s".into(), vertices, indices: vec![] }],
        };
        let rest = Transform { rotation: Quat::IDENTITY, translation: Vec3::ZERO };
        let wrong = Transform { rotation: Quat::from_rotation_x(1.), translation: Vec3::ONE };
        let local = bind_pose(&skeleton, &[rest, wrong]);
        assert!(local[1].translation.distance(relation.translation) < 1e-3);
        let bind = skeleton.global_pose(&local);
        let pose = skeleton.global_pose(&[rest, Transform { rotation: Quat::from_rotation_y(0.5), translation: vec3(0., 0., 10.) }]);
        // Equal weights blend linearly by definition, so the engine and glTF skin the same way.
        assert!(skinning_error(&skeleton, &bind, &pose) < 1e-2);
    }
    #[test]
    fn too_few_shared_vertices_fall_back() {
        let skeleton = Skeleton { bones: vec![bone(None, "a"), bone(Some(0), "b")], surfaces: vec![] };
        let fallback = Transform { rotation: Quat::IDENTITY, translation: vec3(1., 2., 3.) };
        assert_eq!(bind_pose(&skeleton, &[fallback, fallback])[1].translation, vec3(1., 2., 3.));
    }
}
