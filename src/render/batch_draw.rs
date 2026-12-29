//! Drawing one batch of a scene: culling, posing and shading its vertices, and its texture layers.
use super::*;

pub(super) fn transform_bounds(
    min: Vec3,
    max: Vec3,
    transform: Option<&(usize, Vec3, Quat)>,
    offset: Vec3,
) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for x in [min.x, max.x] {
        for y in [min.y, max.y] {
            for z in [min.z, max.z] {
                let p = vec3(x, y, z);
                let p = transform.map_or(p, |(_, o, r)| *o + *r * p) + offset;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
    }
    (lo, hi)
}
fn outside_bounds(min: Vec3, max: Vec3) -> bool {
    let Some(m) = crate::render_fx::projection() else {
        return false;
    };
    let points = [
        vec3(min.x, min.y, min.z),
        vec3(min.x, min.y, max.z),
        vec3(min.x, max.y, min.z),
        vec3(min.x, max.y, max.z),
        vec3(max.x, min.y, min.z),
        vec3(max.x, min.y, max.z),
        vec3(max.x, max.y, min.z),
        vec3(max.x, max.y, max.z),
    ]
    .map(|p| m * p.extend(1.));
    (0..3).any(|a| points.iter().all(|p| p[a] < -p.w) || points.iter().all(|p| p[a] > p.w))
}
fn selected_mesh(mesh: &Mesh, compact: bool) -> Mesh {
    if !compact {
        return crate::render_fx::copy_mesh(mesh);
    }
    let mut mapping = vec![u16::MAX; mesh.vertices.len()];
    let mut vertices = Vec::new();
    let indices = mesh
        .indices
        .iter()
        .map(|&i| {
            let next = &mut mapping[i as usize];
            if *next == u16::MAX {
                *next = vertices.len() as u16;
                vertices.push(mesh.vertices[i as usize]);
            }
            *next
        })
        .collect();
    Mesh {
        vertices,
        indices,
        texture: mesh.texture.clone(),
    }
}
fn draw_sky_box(batch: &Batch, pictures: &[Texture2D; 6], material: &Material, camera: Vec3) {
    material.set_uniform("FxModel", 0_f32);
    material.set_uniform("FxAppearance", Vec4::ZERO);
    crate::lighting::apply(material, false, false);
    for (name, value) in [("Lit", 0_f32), ("ClampUV", 1.), ("Cutout", 0.), ("CutoutReference", 0.), ("FogMode", -1.)] {
        material.set_uniform(name, value);
    }
    material.set_uniform("Gain", Vec4::ONE);
    gl_use_material(material);
    for (face, picture) in pictures.iter().enumerate() {
        let triangles = batch.mesh.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|i| batch.mesh.vertices[t[i] as usize].position));
        let (vertices, indices) = sky_box::seen(face, triangles, camera);
        if !indices.is_empty() {
            draw_mesh(&Mesh { vertices, indices, texture: Some(picture.clone()) });
        }
    }
}
impl Batch {
    pub(super) fn transparent(&self) -> bool {
        let s = &self.layers[0].spec;
        !self.sky && s.blend != Blend::Opaque && !(s.depth_write && s.alpha_test > 0)
    }
}
// Autosprite2 turns around the quad's long axis, preserving its two edge
// midpoints. UVs may be offset/tiled/animated and must never drive geometry.
pub(crate) fn axial_billboard(quad: &mut [Vertex], camera: Vec3) {
    let first = if quad[0].position.distance_squared(quad[1].position)
        <= quad[1].position.distance_squared(quad[2].position)
    {
        0
    } else {
        1
    };
    let ids = [first, (first + 1) % 4, (first + 2) % 4, (first + 3) % 4];
    let [a, b, c, d] = ids.map(|i| quad[i].position);
    let lower = (a + b) * 0.5;
    let upper = (c + d) * 0.5;
    let Some(axis) = (upper - lower).try_normalize() else {
        return;
    };
    let authored_right = (b - a).normalize_or_zero();
    let mut right = axis
        .cross(camera - (lower + upper) * 0.5)
        .try_normalize()
        .unwrap_or(authored_right);
    // Both sides are visible. Choose the facing plane's orientation nearest
    // the authored edge, instead of turning the texture over behind the plane.
    // This matters for wide/near-square flames whose locked axis is horizontal
    // (including skool1's 72 x 70 fireplace), and for tilted effects on movers.
    if right.dot(authored_right) < 0. {
        right = -right;
    }
    let low_radius = a.distance(b) * 0.5;
    let high_radius = c.distance(d) * 0.5;
    for (i, position) in ids.into_iter().zip([
        lower - right * low_radius,
        lower + right * low_radius,
        upper + right * high_radius,
        upper - right * high_radius,
    ]) {
        quad[i].position = position;
    }
}
/// Draw one batch: cull it, pose its vertices, keep the faces that show and draw its layers.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_batch(
    batch: &mut Batch,
    materials: &[Rc<Material>],
    camera: Vec3,
    time: f32,
    transform: Option<&(usize, Vec3, Quat)>,
    offset: Vec3,
    backdrop: bool,
    context: &mut DrawContext<'_>,
) {
    context.stats.batches += 1;
    let live = batch.live.clone();
    if let Some(handle) = &live {
        let surface = handle.borrow();
        if surface.positions.is_empty() {
            return;
        }
        batch.bounds = (surface.min, surface.max);
    }
    if !select_indices(batch, live.is_some(), transform, offset, backdrop, context) {
        return;
    }
    context.stats.triangles += batch.mesh.indices.len() / 3 * batch.layers.len();
    let posed = live.as_ref().map(|handle| handle.borrow());
    pose(batch, posed.as_deref(), time, transform, offset);
    face_sprites(batch, camera);
    drop_hidden_faces(batch, camera);
    let fading = context.fade < 1. && crate::render_fx::active() && !backdrop && !batch.sky;
    if batch.transparent() && !crate::render_fx::active() {
        sort_triangles(batch, camera);
    }
    if let Some(pictures) = &batch.sky_box {
        draw_sky_box(batch, pictures, &materials[0], camera);
        context.stats.draws += 1;
    }
    let mut queued = Vec::new();
    for li in 0..batch.layers.len() {
        shade_layer(batch, li, camera, time, transform);
        if fading {
            queued.extend(fading_pass(batch, li, context.fade));
            continue;
        }
        let material = &materials[batch.layers[li].material];
        if crate::render_fx::active() && batch.transparent() && !backdrop && !batch.sky {
            queued.extend(effects_pass(batch, li, material));
            continue;
        }
        draw_layer(batch, li, material, time, backdrop);
        context.stats.draws += 1;
    }
    context.stats.draws += queued.len();
    if !queued.is_empty() {
        crate::render_fx::submit(queued, true);
    }
}

/// Fill the mesh with the triangles to draw this frame: those of the parts in view, at the detail
/// their distance asks for. False when the batch is culled.
fn select_indices(
    batch: &mut Batch,
    live: bool,
    transform: Option<&(usize, Vec3, Quat)>,
    offset: Vec3,
    backdrop: bool,
    context: &mut DrawContext<'_>,
) -> bool {
    // Surfaces whose shader moves their vertices (waving plants, sprites) are culled by their
    // bounds widened by how far the deform can move them. Their faces stay in the BSP leaves the
    // map put them in, so visibility still applies.
    let widen = |lo: Vec3, hi: Vec3| {
        let reach = batch.deforms.iter().map(|d| d.reach((hi - lo).length())).sum::<f32>();
        (lo - Vec3::splat(reach), hi + Vec3::splat(reach))
    };
    let moving = batch.deforms.iter().any(crate::materials::Deform::moves_vertices);
    let (min, max) = transform_bounds(batch.bounds.0, batch.bounds.1, transform, offset);
    let (min, max) = widen(min, max);
    // Visibility is about where a thing really is; in a sky pass `min` and `max` have been moved
    // to where the sky room appears to the viewer.
    let (min_world, max_world) = if backdrop { widen(batch.bounds.0, batch.bounds.1) } else { (min, max) };
    let can_cull = (context.enabled || context.required_pvs) && batch.motion.is_none() && may_cull(moving, crate::games::active().rules.drawing);
    if can_cull && context.enabled && outside_bounds(min, max) {
        context.stats.culled += 1;
        return false;
    }
    batch.mesh.indices.clear();
    if can_cull && !batch.parts.is_empty() {
        for p in &batch.parts {
            if context.faces.as_ref().is_some_and(|v| !v[p.face]) {
                continue;
            }
            let (lo, hi) = transform_bounds(p.min, p.max, transform, offset);
            let (lo, hi) = widen(lo, hi);
            if !context.enabled || !outside_bounds(lo, hi) {
                batch
                    .mesh
                    .indices
                    .extend_from_slice(&batch.full_indices[p.indices.clone()]);
            }
        }
    } else {
        // Inline movers and animated props are never culled from stale leaf membership.
        if can_cull
            && (batch.model.is_none() || live)
            // Bounds of a placed model cover all its frames, and it stays where the map put it.
            && (batch.animation.is_none() || !crate::games::active().rules.drawing.animated_never_culled)
            && batch.parts.is_empty()
            && (!backdrop || !crate::games::active().rules.drawing.bare_backdrop)
            && !context.visibility.bounds(context.cluster, min_world, max_world)
        {
            context.stats.culled += 1;
            return false;
        }
        batch.mesh.indices.extend_from_slice(&batch.full_indices);
    }
    if batch.mesh.indices.is_empty() {
        context.stats.culled += 1;
        return false;
    }
    if can_cull && context.enabled && !backdrop && !moving && batch.parts.is_empty() {
        let center = (min + max) * 0.5;
        let radius = (max - min).length() * 0.5;
        if let Some(level) = batch
            .detail
            .iter()
            .rev()
            .find(|l| crate::render_fx::projected_error(center, radius, l.error) <= 0.35)
        {
            context.stats.detail_saved += (batch.mesh.indices.len() - level.indices.len()) / 3;
            batch.mesh.indices.clone_from(&level.indices);
        }
    }
    true
}

/// Put the vertices where they are now: a character's pose or an animation's frame, moved by the
/// shader's deforms, the map's motion and the entity's transform.
fn pose(batch: &mut Batch, posed: Option<&crate::arena::actors::LiveSurface>, time: f32, transform: Option<&(usize, Vec3, Quat)>, offset: Vec3) {
    // A character's normals are worked out once, from its first pose; reflections don't need more.
    if let Some(surface) = posed.filter(|_| !batch.normals_ready) {
        batch.normals_ready = true;
        batch.normals.iter_mut().for_each(|n| *n = Vec3::ZERO);
        for tri in batch.full_indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if let (Some(pa), Some(pb), Some(pc)) = (surface.positions.get(a), surface.positions.get(b), surface.positions.get(c)) {
                let n = (*pb - *pa).cross(*pc - *pa);
                for i in [a, b, c] {
                    if let Some(slot) = batch.normals.get_mut(i) {
                        *slot += n;
                    }
                }
            }
        }
        batch.normals.iter_mut().for_each(|n| *n = n.normalize_or_zero());
    }
    if let Some(surface) = posed.filter(|s| !s.colors.is_empty()) {
        for (base, color) in batch.base.iter_mut().zip(&surface.colors) {
            base.color = *color;
        }
    }
    for (j, (v, base)) in batch.mesh.vertices.iter_mut().zip(&batch.base).enumerate() {
        // Billboards use source UV corners to build geometry. Animated layer
        // UVs from the previous frame must not move or rotate those corners.
        v.uv = base.uv;
        let mut p = match posed {
            Some(surface) => surface.positions.get(j).copied().unwrap_or(Vec3::ZERO),
            None => batch
                .animation
                .as_ref()
                .map_or(base.position, |animation| animation.position(j, time)),
        };
        for deform in &batch.deforms {
            p = deform.position(p, batch.normals[j], base.uv, time);
        }
        if let Some(motion) = &batch.motion {
            p = motion.point(p, time);
        }
        v.position = transform.map_or(p, |(_, o, r)| *o + *r * p) + offset;
    }
}

/// Turn a sprite's quads to face the viewer.
fn face_sprites(batch: &mut Batch, camera: Vec3) {
    if let Some(locked) = batch.deforms.iter().find_map(|d| {
        if let crate::materials::Deform::Sprite(lock) = d {
            Some(*lock)
        } else {
            None
        }
    }) {
        for quad in batch.mesh.vertices.chunks_exact_mut(4) {
            if locked {
                axial_billboard(quad, camera);
                continue;
            }
            let center = quad.iter().map(|v| v.position).sum::<Vec3>() / 4.;
            let direction = (camera - center).normalize_or_zero();
            let right = Vec3::Z.cross(direction).try_normalize().unwrap_or(Vec3::X);
            let up = direction.cross(right).normalize_or_zero();
            let radius = quad[0].position.distance(center) * 0.70710677;
            for v in quad {
                v.position = center
                    + right * ((v.uv.x - 0.5) * 2. * radius)
                    + up * ((0.5 - v.uv.y) * 2. * radius);
            }
        }
    }
}

/// Leave out the triangles showing the side that isn't drawn.
fn drop_hidden_faces(batch: &mut Batch, camera: Vec3) {
    // TAN front faces use clockwise winding. Sky models are viewed from
    // inside their miniature set; showing their reverse faces exposes stretched
    // closure polygons beneath the school floor. Test the final animated pose.
    if batch.face_side != crate::materials::FaceSide::Both {
        let mut kept = 0;
        for i in (0..batch.mesh.indices.len()).step_by(3) {
            let ids = [
                batch.mesh.indices[i],
                batch.mesh.indices[i + 1],
                batch.mesh.indices[i + 2],
            ];
            let points = ids.map(|id| batch.mesh.vertices[id as usize].position);
            if batch.face_side.visible(points, camera) {
                batch.mesh.indices[kept..kept + 3].copy_from_slice(&ids);
                kept += 3;
            }
        }
        batch.mesh.indices.truncate(kept);
    }
}

/// Sort a transparent batch's triangles, farthest first.
fn sort_triangles(batch: &mut Batch, camera: Vec3) {
    let mut triangles = batch
        .mesh
        .indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect::<Vec<_>>();
    let distance = |t: &[u16; 3]| {
        (t.iter()
            .map(|i| batch.mesh.vertices[*i as usize].position)
            .sum::<Vec3>()
            / 3.)
            .distance_squared(camera)
    };
    triangles.sort_by(|a, b| distance(b).total_cmp(&distance(a)));
    batch.mesh.indices = triangles.into_iter().flatten().collect();
}

/// Set the vertices' texture coordinates and colours, and the texture, for one layer.
fn shade_layer(batch: &mut Batch, li: usize, camera: Vec3, time: f32, transform: Option<&(usize, Vec3, Quat)>) {
    let layer = &batch.layers[li];
    for (j, (v, base)) in batch.mesh.vertices.iter_mut().zip(&batch.base).enumerate() {
        let mut n = batch.normals[j];
        for deform in &batch.deforms {
            n = deform.normal(base.position, n, time);
        }
        let n = batch
            .motion
            .as_ref()
            .map_or(n, |m| m.normal(n, time));
        let normal = transform.map_or(n, |(_, _, r)| *r * n);
        let uv = if batch.sky && !batch.portal {
            let ray = (v.position - camera).normalize_or_zero();
            // Infinite, curved cloud projection; no translation with player motion.
            ray.truncate() / (ray.z.abs() + 0.25) * 0.25 + Vec2::splat(0.5)
        } else {
            base.uv
        };
        v.uv = layer.spec.view_uv(uv, v.position, normal, camera, time);
        v.color = base.color;
        v.color[3] = (255.
            * layer.spec.opacity(
                normal,
                (camera - v.position).normalize_or_zero(),
                base.color[3],
            )) as u8;
    }
    batch.mesh.texture = Some(layer.textures[layer.spec.frame(time)].clone());
}

/// One layer of an entity fading in or out, for the effects renderer.
fn fading_pass(batch: &Batch, li: usize, fade: f32) -> Option<crate::render_fx::Pass> {
    let layer = &batch.layers[li];
    // As a translucent character is drawn: opaque layers blend by alpha, nothing writes
    // depth, and multiplying layers fade to their neutral colour.
    let alpha = fade.clamp(0., 1.);
    let mut mesh = selected_mesh(&batch.mesh, batch.mesh.indices.len() < batch.full_indices.len());
    for v in &mut mesh.vertices {
        v.color[3] = (v.color[3] as f32 * alpha) as u8;
    }
    let mut stage = layer.spec.clone();
    if stage.blend == Blend::Opaque {
        stage.blend = Blend::Alpha;
    }
    stage.alpha_test = 0;
    stage.depth_write = false;
    stage.depth_equal = false;
    if let Ok(mut pass) = crate::render_fx::pass(mesh, &stage, false, layer.lit, Default::default()) {
        pass.filter_fade = crate::render_fx::filter_fade(stage.blend, alpha);
        return Some(pass);
    }
    None
}

/// One layer of a transparent batch, for the effects renderer.
fn effects_pass(batch: &Batch, li: usize, material: &Rc<Material>) -> Option<crate::render_fx::Pass> {
    let layer = &batch.layers[li];
    if let Ok(mut pass) = crate::render_fx::pass(
        selected_mesh(
            &batch.mesh,
            batch.mesh.indices.len() < batch.full_indices.len(),
        ),
        &layer.spec,
        false,
        layer.lit,
        Default::default(),
    ) {
        pass.material = material.clone();
        return Some(pass);
    }
    None
}

/// Draw one layer now.
fn draw_layer(batch: &Batch, li: usize, material: &Material, time: f32, backdrop: bool) {
    let layer = &batch.layers[li];
    material.set_uniform("FxModel", 0_f32);
    material.set_uniform("FxAppearance", Vec4::ZERO);
    crate::lighting::apply(
        material,
        false,
        crate::render_fx::active() && layer.lit && !backdrop && !batch.sky,
    );
    material.set_uniform(
        "Lit",
        if layer.lit
            && !batch.sky
            && (!backdrop || !crate::games::active().rules.drawing.bare_backdrop)
        {
            1_f32
        } else {
            0.
        },
    );
    material.set_uniform("ClampUV", if layer.spec.clamp { 1_f32 } else { 0. });
    material.set_uniform("Cutout", layer.spec.alpha_test as f32);
    material.set_uniform("CutoutReference", layer.spec.alpha_reference);
    let gain = layer
        .spec
        .rgb
        .as_ref()
        .map(|w| w.sample(time))
        .unwrap_or(1.)
        .clamp(0., 2.);
    let rgb = layer.spec.constant_rgb.unwrap_or(Vec3::ONE) * gain;
    material.set_uniform(
        "Gain",
        rgb.extend(
            layer
                .spec
                .alpha
                .as_ref()
                .map(|w| w.sample(time))
                .or(layer.spec.constant_alpha)
                .unwrap_or(1.)
                .clamp(0., 1.),
        ),
    );
    material.set_uniform(
        "FogMode",
        if backdrop || batch.sky {
            -1_f32
        } else {
            match layer.spec.blend {
                Blend::Add | Blend::AlphaAdd | Blend::ColorAdd => 1.,
                Blend::Filter => 2.,
                Blend::DoubleFilter => 3.,
                Blend::AlphaColor => 4.,
                _ => 0.,
            }
        },
    );
    gl_use_material(material);
    if batch.mesh.indices.len() < batch.full_indices.len() {
        draw_mesh(&selected_mesh(&batch.mesh, true));
    } else {
        draw_mesh(&batch.mesh);
    }
}
