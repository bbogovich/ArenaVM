//! What a surface is drawn with and how: its side and sorting, its texture layers and sky box, and
//! the batches of a placed model.
use super::*;

/// The side of a surface to draw. Sky models always keep to their material's; elsewhere it depends
/// on the game. Sprites turn to face the viewer, so they have no hidden side.
pub(super) fn shown_side(spec: Option<&texture::MaterialSpec>, sky_model: bool) -> crate::materials::FaceSide {
    use crate::materials::{Deform, FaceSide};
    let sprite = spec.is_some_and(|s| s.deforms.iter().any(|d| matches!(d, Deform::Sprite(_))));
    if !sky_model && (sprite || !crate::games::active().one_sided) {
        return FaceSide::Both;
    }
    spec.map_or(FaceSide::Front, |s| s.face_side)
}
/// Terrain tiles' triangles go round either way: give them the clockwise front other surfaces have,
/// on the side their stored normals point to, whether ground or ceiling.
pub(super) fn wind_by_normals(vertices: &[crate::bsp::MapVertex], indices: &mut [u16]) {
    for t in indices.chunks_exact_mut(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| &vertices[i as usize]);
        let up = (b.position - a.position).cross(c.position - a.position);
        if up.dot(a.normal + b.normal + c.normal) > 0. {
            t.swap(1, 2);
        }
    }
}
/// Whether a surface out of view may be left out; `moving` when its shader moves its vertices.
pub(super) fn may_cull(moving: bool, drawing: &Drawing) -> bool {
    !(moving && drawing.moving_never_culled)
}
/// The skins to try for a rope, in turn: its brush's, then the game's own.
pub(super) fn rope_skins<'a>(brush: Option<&'a str>, drawing: &Drawing) -> impl Iterator<Item = &'a str> {
    [brush.or(drawing.rope_skin), drawing.rope_skin].into_iter().flatten()
}
/// Where a placed model's surface is, for drawing see-through ones from far to near.
pub(super) fn placed_center(vertices: impl ExactSizeIterator<Item = Vec3>, origin: Vec3, drawing: &Drawing) -> Vec3 {
    if drawing.placed_sorted_by_origin {
        return origin;
    }
    let count = vertices.len().max(1) as f32;
    vertices.sum::<Vec3>() / count
}
/// The batches that draw one placed model, posed where it stands.
#[allow(clippy::too_many_arguments)]
pub(super) fn placement_batches(
    assets: &mut Assets,
    placement: &crate::decorations::Placement,
    motion: Option<crate::sky::Motion>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<Vec<Batch>> {
    let mut out = Vec::new();
    let def = &placement.model.def;
    for surface in &placement.model.surfaces {
        let skin = def
            .skins
            .get(&surface.name)
            .or_else(|| def.skins.get("all"))
            .context("Environmental model surface skin missing")?
            .to_ascii_lowercase();
        let full_path = skin.contains('/') && !crate::games::active().rules.drawing.folder_relative_skins;
        let name = if specs.contains_key(&skin) || full_path { skin } else { format!("{}/{skin}", def.path) };
        let spec = specs
            .get(&name.to_lowercase())
            .or_else(|| specs.get(name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s)));
        let layers = load_layers(assets, &name, spec, specs, cache, fallback, white, missing)?;
        let vertices = surface.frames[0]
            .iter()
            .zip(&surface.uv)
            .map(|(p, uv)| Vertex { position: placement.point(*p), uv: *uv, color: [255; 4], normal: Vec4::ZERO })
            .collect::<Vec<_>>();
        let mut normals = vec![Vec3::ZERO; vertices.len()];
        for tri in surface.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let n = (vertices[b].position - vertices[a].position).cross(vertices[c].position - vertices[a].position);
            for i in [a, b, c] {
                normals[i] += n;
            }
        }
        for n in &mut normals {
            *n = n.normalize_or_zero();
        }
        let positions = vertices.iter().map(|v| v.position);
        let center = placed_center(positions, placement.pose.translation, crate::games::active().rules.drawing);
        out.push(Batch {
            sky_box: None,
            live: None,
            name: surface.name.clone(),
            overlay: false,
            normals_ready: false,
            face_side: shown_side(spec, placement.sky),
            motion: motion.clone(),
            full_indices: surface.indices.clone(),
            parts: Vec::new(),
            bounds: surface
                .frames
                .iter()
                .flatten()
                .map(|p| placement.point(*p))
                .fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), p| (a.min(p), b.max(p))),
            detail: surface
                .detail
                .iter()
                .map(|l| crate::model_detail::Level { indices: l.indices.clone(), error: l.error * placement.scale })
                .collect(),
            animation: (surface.frames.len() > 1).then(|| crate::decorations::Frames {
                positions: surface.frames.clone(),
                frame_time: placement.model.frame_time,
                transform: placement.pose,
                scale: placement.scale,
                start: 0.,
                looping: true,
                held: None,
            }),
            center,
            base: vertices.clone(),
            normals,
            mesh: Mesh { vertices, indices: surface.indices.clone(), texture: None },
            layers,
            deforms: spec.map(|s| s.deforms.clone()).unwrap_or_default(),
            sky: false,
            portal: false,
            model: placement.parent,
        });
    }
    Ok(out)
}
pub(super) fn rgb(c: &[u8]) -> Vec3 {
    vec3(c[0] as f32, c[1] as f32, c[2] as f32)
}
/// Baked light is stored at half strength.
pub(super) fn doubled([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    [r.saturating_mul(2), g.saturating_mul(2), b.saturating_mul(2), a]
}
#[allow(clippy::too_many_arguments)]
/// The six pictures of a material's sky box, if it names one and all are there.
pub(super) fn sky_pictures(assets: &mut Assets, spec: Option<&texture::MaterialSpec>, cache: &mut BTreeMap<String, Texture2D>) -> Option<[Texture2D; 6]> {
    let name = spec?.sky_box.as_ref()?;
    let mut pictures = Vec::new();
    for (end, ..) in sky_box::FACES {
        let path = texture::resolve(assets, &format!("{name}_{end}"), &BTreeMap::new())?;
        if !cache.contains_key(&path) {
            cache.insert(path.clone(), upload(texture::decode(assets, &path).ok()?));
        }
        pictures.push(cache[&path].clone());
    }
    pictures.try_into().ok()
}
pub(super) fn load_layers(
    assets: &mut Assets,
    name: &str,
    spec: Option<&texture::MaterialSpec>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<Vec<Layer>> {
    let lightmapped = spec.is_some_and(|s| {
        s.stages
            .iter()
            .any(|p| p.images.iter().any(|i| i == "$lightmap"))
    });
    // A lightmap stage after other stages multiplies everything drawn so far. Lighting each
    // earlier layer gives the same result: (a + b) * l = a * l + b * l, and likewise for alpha.
    let late_lightmap = if crate::games::active().rules.drawing.lightmap_in_order {
        0
    } else {
        spec.and_then(|s| {
            s.stages
                .iter()
                .position(|p| p.images.iter().any(|i| i == "$lightmap"))
        })
        .unwrap_or(0)
    };
    let mut stages = world_stages(spec);
    if stages.is_empty() {
        stages.push(Stage {
            images: vec![name.to_owned()],
            ..Default::default()
        });
    }
    let mut layers = Vec::new();
    for (index, mut stage) in stages.into_iter().enumerate() {
        if index == 0
            && lightmapped
            && !spec.is_some_and(|s| s.transparent)
            && stage.blend == Blend::Filter
        {
            stage.blend = Blend::Opaque;
        }
        let mut textures = Vec::new();
        for image in &stage.images {
            if image == "$whiteimage" || image == "*white" {
                textures.push(white.clone());
                continue;
            }
            // Stage names resolve directly, never recursively through their material.
            let path = texture::resolve(assets, image, &BTreeMap::new()).or_else(|| {
                if image == name {
                    texture::resolve(assets, image, specs)
                } else {
                    None
                }
            });
            let tex = if let Some(path) = path {
                if let Some(tex) = cache.get(&path) {
                    tex.clone()
                } else {
                    match texture::decode(assets, &path) {
                        Ok(img) => {
                            let tex = upload(img);
                            cache.insert(path, tex.clone());
                            tex
                        }
                        Err(e) => {
                            eprintln!("Texture {path}: {e:#}");
                            missing.push(path);
                            fallback.clone()
                        }
                    }
                }
            } else {
                missing.push(image.clone());
                fallback.clone()
            };
            textures.push(tex);
        }
        let lit = (index == 0 && !spec.is_some_and(|s| s.unlit) && (lightmapped || !stage.identity))
            || index < late_lightmap;
        layers.push(Layer {
            material: blend_index(stage.blend)
                + if stage.depth_equal && index > 0 {
                    BLEND_COUNT
                } else {
                    0
                },
            spec: stage,
            textures,
            lit,
        });
    }
    Ok(layers)
}
pub(super) fn world_stages(spec: Option<&texture::MaterialSpec>) -> Vec<Stage> {
    let Some(spec) = spec else { return Vec::new() };
    let mut stages: Vec<_> = spec.stages.iter()
        .filter(|s| !s.images.iter().any(|i| i == "$lightmap") && !s.unsupported)
        .cloned().collect();
    if let Some(base) = spec.stages.first().filter(|s|
        s.images.iter().any(|i| i == "$lightmap") && s.blend == Blend::Opaque)
    {
        // Only an immediately following filter can absorb the lightmap into
        // its diffuse draw. Detail/additive stages need the original opaque
        // destination first, or whole floor triangles blend over one another.
        if spec.transparent || stages.first().is_none_or(|s| s.blend != Blend::Filter) {
            let mut base = base.clone();
            base.images = vec!["$whiteimage".into()];
            stages.insert(0, base);
        }
    }
    stages
}
