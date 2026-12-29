//! Loading a level's scene: the map's surfaces, ropes and placed models as batches, with their
//! textures and materials.
use super::*;

impl Scene {
    pub fn load(assets: &mut Assets, name: &str) -> Result<Self> {
        Self::load_for(assets, name, Default::default())
    }
    /// The map as it is played at this difficulty.
    pub fn load_for(assets: &mut Assets, name: &str, difficulty: crate::bsp::Difficulty) -> Result<Self> {
        let mut map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)
            .with_context(|| format!("Loading {name}"))?;
        map.difficulty = difficulty;
        let world = World::from_bsp(&map)?;
        Self::from_parts(assets, name, map, world)
    }
    /// The window half of loading a scene, for a map and collision that `campaign::load_visit`
    /// already built (with the difficulty applied) so that the viewer and a headless route share
    /// one copy of them.
    pub fn from_parts(assets: &mut Assets, name: &str, map: Bsp, world: World) -> Result<Self> {
        crate::lighting::load_art(assets)?;
        let specs = texture::read_materials(assets)?;
        let atmosphere = Atmosphere::load(assets, name, &map, &specs)?;
        let light_groups = map.light_groups.names.len();
        let (atlas, atlas_grid) = light_atlas(&map)?;
        let (fallback, white) = stock_textures();
        let drawing = crate::games::active().rules.drawing;
        let models = drawn_models(name, &map, drawing);
        let mut cache = BTreeMap::<String, Texture2D>::new();
        let mut missing = Vec::new();
        let camera_portals = camera_portal::load(assets, name, &map, &world, &specs)?;
        let skies = crate::sky::rules();
        let sky_origin = crate::sky::origin(assets, name, &map)?;
        let mut sky_motions = match drawing.sky_motions {
            Some(motions) => motions(assets, &map, name)?,
            None => BTreeMap::new(),
        };
        let (mut batches, group_vertices) = world_batches(assets, name, &map, &world, models, &camera_portals, sky_origin, &specs, &mut cache, &fallback, &white, &mut missing)?;
        // The brush supplies the climbing bounds, never the rope's visible width.
        let rope_shapes: Vec<_> = world
            .traversal
            .ropes
            .iter()
            .map(crate::rope::Strand::new)
            .collect();
        batches.extend(rope_batches(assets, &map, &world, &rope_shapes, &specs, &white));
        let decoration_start = batches.len();
        let (sky_props, clip_models) = placed_models(assets, name, &map, sky_origin, &sky_motions, &specs, &mut cache, &fallback, &white, &mut missing, &mut batches)?;
        finish_batches(&mut batches);
        missing.sort();
        missing.dedup();
        let triangles = batches.iter().map(|b| b.mesh.indices.len() / 3).sum();
        let animated = batches
            .iter()
            .filter(|b| {
                b.layers
                    .iter()
                    .any(|l| l.spec.images.len() > 1 || !l.spec.mods.is_empty())
            })
            .count();
        let (materials, bound_materials) = scene_materials(&batches, &sky_props)?;
        println!("Loaded {name}: {triangles} triangles, {} batches, {animated} animated batches, {} fog volumes, distance fog {}, {} fallback images",batches.len(),atmosphere.volumes.len(),atmosphere.distance.w,missing.len());
        Ok(Self {
            camera_portals,
            rope_shapes,
            optimize: true,
            stats: DrawStats::default(),
            map,
            world,
            atmosphere,
            batches,
            decoration_start,
            materials,
            bound_materials,
            atlas,
            atlas_grid,
            group_levels: vec![0.; light_groups],
            group_vertices,
            missing,
            triangles,
            sky_origin,
            sky_marker: None,
            sky_rotation: crate::sky::rotation(name),
            sky_motion: skies.and_then(|s| sky_motions.remove(s.camera)),
            sky_props,
            sky_backdrop: skies.is_some_and(|s| (s.over_black)(name))
                .then(|| Texture2D::from_rgba8(1, 1, &[0, 0, 0, 255])),
            bank: Some(Bank { specs, cache, fallback, white }),
            clip_models,
            fades: Vec::new(),
            beams: Vec::new(),
            beam_layers: BTreeMap::new(),
            effect_layers: BTreeMap::new(),
        })
    }
}
/// The map's lightmaps in one texture, and how many it holds across and down.
fn light_atlas(map: &Bsp) -> Result<(Texture2D, Vec2)> {
    let count = map.lightmaps.len() / 49152;
    let cols = 8usize;
    let rows = count.div_ceil(cols).max(1);
    anyhow::ensure!(rows * 128 <= 8192, "Lightmap atlas too large");
    let mut atlas = vec![255u8; cols * 128 * rows * 128 * 4];
    for i in 0..count {
        for y in 0..128 {
            for x in 0..128 {
                let src = i * 49152 + (y * 128 + x) * 3;
                let dst = ((i / cols * 128 + y) * cols * 128 + i % cols * 128 + x) * 4;
                atlas[dst..dst + 3].copy_from_slice(&map.lightmaps[src..src + 3]);
            }
        }
    }
    let atlas = Texture2D::from_rgba8((cols * 128) as u16, (rows * 128) as u16, &atlas);
    atlas.set_filter(FilterMode::Linear);
    Ok((atlas, vec2(cols as f32, rows as f32)))
}

/// The stand-in for a missing picture, and plain white.
fn stock_textures() -> (Texture2D, Texture2D) {
    let fallback = Texture2D::from_rgba8(
        2,
        2,
        &[
            120, 80, 135, 255, 65, 48, 80, 255, 65, 48, 80, 255, 120, 80, 135, 255,
        ],
    );
    let white = Texture2D::from_rgba8(1, 1, &[255; 4]);
    (fallback, white)
}

/// The map models to draw: the world, and the brush models that stand or move in it.
fn drawn_models(name: &str, map: &Bsp, drawing: &Drawing) -> Vec<usize> {
    let mut models = vec![0usize];
    // A game with controllers draws a map model only once one owns it.
    if drawing.draws_submodel.is_none() {
        models = (0..map.models.len()).collect();
    }
    for e in &map.entities {
        if e.get("classname")
            .is_some_and(|c| c == "func_rotatingdoor" || c == "func_door")
            || drawing.draws_submodel.is_some_and(|f| f(name, e))
        {
            if let Some(i) = e
                .get("model")
                .and_then(|s| s.strip_prefix('*'))
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|&i| i < map.models.len())
            {
                models.push(i);
            }
        }
    }
    models.sort();
    models.dedup();
    models
}

/// The map's surfaces as batches, those of one model and shader together where they can be, and
/// where in them the light groups' surfaces went.
#[allow(clippy::too_many_arguments)]
fn world_batches(
    assets: &mut Assets,
    name: &str,
    map: &Bsp,
    world: &World,
    models: Vec<usize>,
    camera_portals: &[camera_portal::Portal],
    sky_origin: Option<Vec3>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<(Vec<Batch>, Vec<(usize, usize, usize)>)> {
    let skies = crate::sky::rules();
    let mut batches = Vec::<Batch>::new();
    let mut group_vertices = Vec::new();
    let mut groups = BTreeMap::<(usize, usize), usize>::new();
    for model in models {
        if world.traversal.ropes.iter().any(|r| r.model == model) {
            continue;
        }
        for si in map.models[model].surfaces.clone() {
            if camera_portals.iter().any(|p| p.surface == si) {
                continue;
            }
            let surface = &map.surfaces[si];
            let shader = &map.shaders[surface.shader];
            let spec = specs.get(&shader.name.to_ascii_lowercase());
            if ![1, 2, 3, crate::bsp::TERRAIN].contains(&surface.kind)
                || shader.flags & 0x80 != 0
                || spec.is_some_and(|s| s.hidden)
            {
                continue;
            }
            let (vertices, mut indices) = map.triangulate(surface);
            if indices.is_empty() {
                continue;
            }
            if surface.kind == crate::bsp::TERRAIN {
                wind_by_normals(&vertices, &mut indices);
            }
            let min = vertices
                .iter()
                .fold(Vec3::splat(f32::INFINITY), |p, v| p.min(v.position));
            let max = vertices
                .iter()
                .fold(Vec3::splat(f32::NEG_INFINITY), |p, v| p.max(v.position));
            let exterior = skies.is_some_and(|s| (s.opens)(name, model, &shader.name, min, max));
            let portal = exterior || spec.is_some_and(|s| s.portal_sky);
            let sky = exterior || shader.flags & 4 != 0 || spec.is_some_and(|s| s.sky);
            let separate = sky
                || spec.is_some_and(|s| {
                    s.transparent
                        || s.deforms.iter().any(crate::materials::Deform::moves_vertices)
                        || s.stages.first().is_some_and(|s| s.blend != Blend::Opaque)
                });
            let existing = groups
                .get(&(model, surface.shader))
                .copied()
                .filter(|_| !separate)
                .filter(|&i| {
                    batches[i].mesh.vertices.len() + vertices.len() < 60000
                        && batches[i].mesh.indices.len() + indices.len() < 180000
                });
            let bi = if let Some(i) = existing {
                i
            } else {
                let batch = world_batch(assets, &shader.name, spec, specs, cache, fallback, white, missing, model, sky, portal, sky_origin)?;
                let i = batches.len();
                batches.push(batch);
                // Per-face sky overrides must never absorb later opaque
                // faces that happen to use the same black material.
                if !separate {
                    groups.insert((model, surface.shader), i);
                }
                i
            };
            if let Some(i) = map.light_groups.vertices.iter().position(|v| v.surface == si) {
                group_vertices.push((i, bi, batches[bi].mesh.vertices.len()));
            }
            append_surface(&mut batches[bi], surface, si, model, vertices, indices, (min, max));
        }
    }
    Ok((batches, group_vertices))
}

/// An empty batch for surfaces drawn with `shader`.
#[allow(clippy::too_many_arguments)]
fn world_batch(
    assets: &mut Assets,
    shader: &str,
    spec: Option<&texture::MaterialSpec>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
    model: usize,
    sky: bool,
    portal: bool,
    sky_origin: Option<Vec3>,
) -> Result<Batch> {
    let mut layers = load_layers(
        assets,
        shader,
        spec,
        specs,
        cache,
        fallback,
        white,
        missing,
    )?;
    let sky_box = sky_pictures(assets, spec, cache);
    let box_alone = sky_box.is_some() && spec.is_some_and(|s| s.stages.is_empty());
    if box_alone || (sky && portal && sky_origin.is_some()) {
        layers = vec![Layer {
            spec: Stage {
                blend: Blend::Invisible,
                ..Default::default()
            },
            textures: vec![white.clone()],
            material: 7,
            lit: false,
        }];
    }
    Ok(Batch {
        sky_box,
        live: None,
        name: String::new(),
        overlay: false,
        normals_ready: false,
        face_side: shown_side(spec, false),
        motion: None,
        full_indices: Vec::new(),
        parts: Vec::new(),
        bounds: (Vec3::ZERO, Vec3::ZERO),
        detail: Vec::new(),
        animation: None,
        mesh: Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: None,
        },
        base: Vec::new(),
        normals: Vec::new(),
        deforms: spec.map(|s| s.deforms.clone()).unwrap_or_default(),
        sky,
        portal,
        layers,
        center: Vec3::ZERO,
        model: if model == 0 { None } else { Some(model) },
    })
}

/// Add a surface's triangles to a batch.
#[allow(clippy::too_many_arguments)]
fn append_surface(batch: &mut Batch, surface: &crate::bsp::Surface, si: usize, model: usize, vertices: Vec<crate::bsp::MapVertex>, indices: Vec<u16>, (min, max): (Vec3, Vec3)) {
    if model == 0 {
        batch.parts.push(Part {
            face: si,
            indices: batch.mesh.indices.len()..batch.mesh.indices.len() + indices.len(),
            min,
            max,
        });
    }
    let offset = batch.mesh.vertices.len() as u16;
    batch.normals.extend(vertices.iter().map(|v| v.normal));
    // Lightmaps are drawn at twice their stored value (the games' overbright). Baked
    // vertex lighting is stored the same way and needs the same doubling to match.
    let drawing = crate::games::active().rules.drawing;
    let overbright = surface.lightmap < 0 && !drawing.vertex_light_as_stored;
    batch.mesh.vertices.extend(vertices.iter().map(|v| Vertex {
        position: v.position,
        uv: v.uv,
        color: if overbright { doubled(v.color) } else { v.color },
        normal: vec4(
            v.light_uv.x,
            v.light_uv.y,
            (surface.lightmap + 1).max(0) as f32,
            0.,
        ),
    }));
    batch
        .mesh
        .indices
        .extend(indices.iter().map(|i| i + offset));
}

/// One batch for each rope, with the skin its brush or its game names.
fn rope_batches(
    assets: &mut Assets,
    map: &Bsp,
    world: &World,
    rope_shapes: &[crate::rope::Strand],
    specs: &BTreeMap<String, texture::MaterialSpec>,
    white: &Texture2D,
) -> Vec<Batch> {
    let drawing = crate::games::active().rules.drawing;
    let mut batches = Vec::new();
    for (rope, shape) in world.traversal.ropes.iter().zip(rope_shapes) {
        let m = &map.models[rope.model];
        let brush = m.surfaces.clone().next().map(|i| map.shaders[map.surfaces[i].shader].name.as_str());
        let image = rope_skins(brush, drawing)
            .find_map(|skin| texture::resolve(assets, skin, specs))
            .and_then(|path| texture::decode(assets, &path).ok())
            .map(upload)
            .unwrap_or_else(|| white.clone());
        let vertices = shape.vertices(rope.origin, Quat::IDENTITY);
        let count = vertices.len();
        batches.push(Batch {
            sky_box: None,
            live: None,
            name: String::new(),
            overlay: false,
            normals_ready: false,
            face_side: crate::materials::FaceSide::Both,
            motion: None,
            full_indices: Vec::new(),
            parts: Vec::new(),
            bounds: (Vec3::ZERO, Vec3::ZERO),
            detail: Vec::new(),
            animation: None,
            mesh: Mesh {
                vertices,
                indices: shape.indices(),
                texture: None,
            },
            base: Vec::new(),
            normals: vec![Vec3::Z; count],
            deforms: Vec::new(),
            sky: false,
            portal: false,
            layers: vec![Layer {
                spec: Stage::default(),
                textures: vec![image],
                material: 0,
                lit: true,
            }],
            center: Vec3::ZERO,
            model: Some(rope.model),
        });
    }
    batches
}

/// The models the map places: added to `batches`, or returned as the sky room's, with the
/// definitions of those scripts can reach.
#[allow(clippy::too_many_arguments)]
fn placed_models(
    assets: &mut Assets,
    name: &str,
    map: &Bsp,
    sky_origin: Option<Vec3>,
    sky_motions: &BTreeMap<String, crate::sky::Motion>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
    batches: &mut Vec<Batch>,
) -> Result<(Vec<Batch>, BTreeMap<usize, String>)> {
    let mut sky_props = Vec::new();
    let mut clip_models = BTreeMap::new();
    let decorations = crate::decorations::Catalog::load(assets, map, name)?;
    println!("Decorations {name}: {} placements, {} baked duplicates avoided, {} scripted props deferred", decorations.placements.len(), decorations.baked, decorations.deferred.len());
    for placement in decorations.placements.iter().filter(|p| !p.live) {
        if let Some(id) = placement.parent {
            clip_models.insert(id, placement.name.clone());
        }
        let motion = map.entities[placement.entity].get("targetname").and_then(|n| sky_motions.get(n)).cloned();
        for batch in placement_batches(assets, placement, motion, specs, cache, fallback, white, missing)? {
            if placement.sky && sky_origin.is_some() {
                sky_props.push(batch);
            } else {
                batches.push(batch);
            }
        }
    }
    for placed in &decorations.parts {
        batches.extend(parts::placed_batches(assets, placed, map.light_grid.as_ref(), specs, cache, fallback, white, missing)?);
    }
    Ok((sky_props, clip_models))
}

/// Keep each batch's triangles and vertices as loaded, and work out its bounds and centre.
fn finish_batches(batches: &mut [Batch]) {
    for batch in batches {
        batch.full_indices = batch.mesh.indices.clone();
        if batch.animation.is_none() {
            batch.bounds = batch.mesh.vertices.iter().map(|v| v.position).fold(
                (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                |(a, b), p| (a.min(p), b.max(p)),
            );
        }
        batch.base = batch.mesh.vertices.clone();
        batch.center =
            batch.base.iter().map(|v| v.position).sum::<Vec3>() / batch.base.len() as f32;
    }
}

/// A material for each blend the batches use, and the distinct ones among them.
#[allow(clippy::type_complexity)]
fn scene_materials(batches: &[Batch], sky_props: &[Batch]) -> Result<(Vec<Rc<Material>>, Vec<Rc<Material>>)> {
    let mut materials = (0..BLEND_COUNT)
        .map(|i| {
            world_material(
                if i < 9
                    || batches
                        .iter()
                        .chain(sky_props)
                        .any(|b| b.layers.iter().any(|l| l.material % BLEND_COUNT == i))
                {
                    i
                } else {
                    0
                },
            )
        })
        .collect::<Result<Vec<_>>>()?;
    for i in BLEND_COUNT..BLEND_COUNT * 2 {
        // Equal-depth variants only consume slots if an actual layer uses one.
        materials.push(
            if batches
                .iter()
                .chain(sky_props)
                .any(|b| b.layers.iter().any(|l| l.material == i))
            {
                world_material(i)?
            } else {
                materials[i % BLEND_COUNT].clone()
            },
        );
    }
    let mut bound_materials = Vec::new();
    for material in &materials {
        if !bound_materials.iter().any(|m| Rc::ptr_eq(m, material)) {
            bound_materials.push(material.clone());
        }
    }
    Ok((materials, bound_materials))
}
