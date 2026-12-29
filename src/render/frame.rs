//! Drawing a frame of a scene: the sky view, the light groups and the batches in their order.
use super::*;

impl Scene {
    pub fn set_sky_origin(&mut self, origin: Vec3) {
        self.sky_origin = Some(origin);
    }
    /// The sky camera a level's script has chosen (`rendereffects +skyorigin`), or none.
    pub fn set_sky_view(&mut self, origin: Option<Vec3>, marker: Option<usize>) {
        self.sky_origin = origin;
        self.sky_marker = marker;
    }
    /// The entities standing in the sky room seen from `cluster`'s sky camera: inline models,
    /// placed models and characters, with their transform carried into the sky view. A game with
    /// bare sky rooms draws them from the map alone.
    fn sky_entities(
        &self,
        transforms: &[(usize, Vec3, Quat)],
        cluster: Option<usize>,
        sky: &(usize, Vec3, Quat),
    ) -> Vec<(usize, (usize, Vec3, Quat))> {
        if crate::games::active().rules.drawing.bare_sky_rooms {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, b) in self.batches.iter().enumerate() {
            let Some(model) = b.model.filter(|&m| !b.sky && !b.overlay && Some(m) != self.sky_marker) else { continue };
            let Some(&(id, p, r)) = find_transform(transforms, model) else { continue };
            let (min, max) = match &b.live {
                Some(handle) => {
                    let surface = handle.borrow();
                    if surface.positions.is_empty() {
                        continue;
                    }
                    (surface.min, surface.max)
                }
                None => b.bounds,
            };
            let (min, max) = transform_bounds(min, max, Some(&(id, p, r)), Vec3::ZERO);
            if self.map.visibility.bounds(cluster, min, max) {
                out.push((i, (id, sky.1 + sky.2 * p, sky.2 * r)));
            }
        }
        out
    }
    /// Light the map's named groups at these levels: every lightmap page a changed one falls on is
    /// put together again, and every surface lit by vertex coloured again. The lights add up, as the
    /// maps' own vertex colours show; that a page's do too is assumed.
    pub fn light_groups(&mut self, levels: &[f32]) {
        if levels.len() != self.group_levels.len() || levels == self.group_levels {
            return;
        }
        let changed = levels.iter().zip(&self.group_levels).map(|(a, b)| a != b).collect::<Vec<_>>();
        self.group_levels.copy_from_slice(levels);
        const PAGE: usize = 128;
        let groups = &self.map.light_groups;
        let dirty = groups.patches.iter().filter(|p| p.lights.iter().any(|l| changed[l.0])).map(|p| p.at.0).collect::<std::collections::BTreeSet<_>>();
        for page in dirty {
            let base = &self.map.lightmaps[page * PAGE * PAGE * 3..][..PAGE * PAGE * 3];
            let mut image = Image { bytes: base.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(), width: PAGE as u16, height: PAGE as u16 };
            for patch in groups.patches.iter().filter(|p| p.at.0 == page) {
                for y in 0..patch.size.1 {
                    for x in 0..patch.size.0 {
                        let to = ((patch.at.2 + y) * PAGE + patch.at.1 + x) * 4;
                        let light = patch.lights.iter().map(|&(g, p, px, py)| levels[g] * rgb(&groups.pages[(p * PAGE * PAGE + (py + y) * PAGE + px + x) * 3..])).sum::<Vec3>();
                        let base = [image.bytes[to], image.bytes[to + 1], image.bytes[to + 2]];
                        image.bytes[to..to + 3].copy_from_slice(&crate::bsp::add_light(base, light));
                    }
                }
            }
            let columns = self.atlas_grid.x as usize;
            self.atlas.update_part(&image, (page % columns * PAGE) as i32, (page / columns * PAGE) as i32, PAGE as i32, PAGE as i32);
        }
        for &(i, batch, first) in &self.group_vertices {
            let lit = &self.map.light_groups.vertices[i];
            if !lit.lights.iter().any(|l| changed[l.0]) {
                continue;
            }
            let surface = &self.map.surfaces[lit.surface];
            for (k, base) in lit.base.iter().enumerate() {
                let light = lit.lights.iter().map(|(g, colors)| levels[*g] * rgb(&colors[k])).sum::<Vec3>();
                self.map.vertices[surface.first_vertex + k].color[..3].copy_from_slice(&crate::bsp::add_light(*base, light));
            }
            let batch = &mut self.batches[batch];
            for (k, v) in self.map.triangulate(surface).0.iter().enumerate() {
                let color = doubled(v.color);
                batch.base[first + k].color = color;
                batch.mesh.vertices[first + k].color = color;
            }
        }
    }
    pub(super) fn bind_atlas(&self) {
        // Extra sampler bindings are read when Macroquad flushes, unlike copied
        // per-draw uniforms. Finish an older scene before changing shared samplers.
        unsafe {
            get_internal_gl().flush();
        }
        for material in &self.bound_materials {
            material.set_texture("LightAtlas", self.atlas.clone());
            material.set_uniform("AtlasGrid", self.atlas_grid);
            material.set_texture(
                "SkyBackdrop",
                self.sky_backdrop.as_ref().unwrap_or(&self.atlas).clone(),
            );
            material.set_uniform(
                "SkySize",
                self.sky_backdrop
                    .as_ref()
                    .map_or(Vec2::ONE, |t| vec2(t.width(), t.height())),
            );
            material.set_uniform(
                "SkyFade",
                if self.sky_backdrop.is_some() {
                    1_f32
                } else {
                    0_f32
                },
            );
        }
    }
    pub fn draw_with_particles(
        &mut self,
        camera: Vec3,
        direction: Vec3,
        time: f32,
        fullbright: bool,
        transforms: &[(usize, Vec3, Quat)],
        particles: &crate::particles::Steam,
    ) {
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        let mut context = DrawContext {
            fade: 1.,
            enabled: self.optimize,
            required_pvs: self.sky_backdrop.is_some(),
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        particles.prepare_draw(camera, &self.atmosphere);
        let mut order = Vec::new();
        for (i, b) in self
            .batches
            .iter()
            .enumerate()
            .filter(|(_, b)| b.transparent())
        {
            let transform = b.model.and_then(|i| find_transform(transforms, i));
            if b.model.is_some() && transform.is_none() {
                continue;
            }
            let center = transform.map_or(b.center, |(_, p, r)| *p + *r * b.center);
            order.push(((center - camera).dot(direction), false, i));
        }
        order.extend(
            particles
                .depths(camera, direction)
                .map(|(i, d)| (d, true, i)),
        );
        if !crate::render_fx::active() {
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        for (_, particle, i) in order {
            if particle {
                particles.draw_one(i, camera, direction);
            } else {
                let b = &mut self.batches[i];
                let transform = b.model.and_then(|i| find_transform(transforms, i));
                draw_batch(
                    b,
                    &self.materials,
                    camera,
                    time,
                    transform,
                    Vec3::ZERO,
                    false,
                    &mut context,
                );
            }
        }
        gl_use_default_material();
        self.stats.batches += context.stats.batches;
        self.stats.culled += context.stats.culled;
        self.stats.triangles += context.stats.triangles;
        self.stats.detail_saved += context.stats.detail_saved;
        self.stats.draws += context.stats.draws;
    }
    pub fn draw(
        &mut self,
        camera: Vec3,
        time: f32,
        fullbright: bool,
        transparent: bool,
        transforms: &[(usize, Vec3, Quat)],
    ) {
        let _profile = crate::frame_profile::span("world_draw");
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        if !transparent {
            self.stats = DrawStats { cluster, ..Default::default() };
        }
        let mut context = DrawContext {
            fade: 1.,
            enabled: self.optimize,
            // Fortress's expanded sky shell no longer occludes disconnected
            // rooms. Their authored PVS is required even in the uncapped
            // diagnostic baseline; only optional frustum/LOD work is toggled.
            required_pvs: self.sky_backdrop.is_some(),
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        if !transparent {
            if let Some(origin) = self.sky_origin {
                // A portal must stay in its own visibility set, even in the
                // profiling baseline: otherwise unrelated offstage rooms leak
                // through the sky. The world pass remains independently toggled.
                context.enabled = true;
                let cluster = self.map.visibility.cluster(origin, &self.map.planes);
                context.cluster = cluster;
                context.faces = self.map.visibility.faces(cluster);
                // Portal scene uses the view rotation but its authored fixed origin.
                // Translating geometry is equivalent and preserves the caller's projection.
                let offset = camera - origin;
                let r = (self.sky_rotation
                    * self
                        .sky_motion
                        .as_ref()
                        .map_or(Quat::IDENTITY, |m| m.transform(time).1))
                .inverse();
                let sky_transform = (0, origin - r * origin, r);
                let plain = Atmosphere::default();
                for m in &self.bound_materials {
                    plain.apply(m, camera);
                    // Painted skies are drawn as painted; other sky rooms are lit normally.
                    let unlit = fullbright || crate::games::active().rules.drawing.painted_skies;
                    m.set_uniform("Fullbright", unlit as i32 as f32);
                    m.set_uniform("SkyFade", 0_f32);
                }
                for b in self
                    .batches
                    .iter_mut()
                    .filter(|b| !b.sky && b.model.is_none() && !b.transparent())
                {
                    draw_batch(
                        b,
                        &self.materials,
                        camera,
                        time,
                        Some(&sky_transform),
                        offset,
                        true,
                        &mut context,
                    );
                }
                for b in self.sky_props.iter_mut().filter(|b| !b.transparent()) {
                    draw_batch(
                        b,
                        &self.materials,
                        camera,
                        time,
                        Some(&sky_transform),
                        offset,
                        true,
                        &mut context,
                    );
                }
                let entities = self.sky_entities(transforms, cluster, &sky_transform);
                let pvs = (context.enabled, context.required_pvs);
                // Already tested against the sky room's visibility where they really stand.
                (context.enabled, context.required_pvs) = (false, false);
                for (i, t) in &entities {
                    if self.batches[*i].transparent() {
                        continue;
                    }
                    draw_batch(&mut self.batches[*i], &self.materials, camera, time, Some(t), offset, true, &mut context);
                }
                (context.enabled, context.required_pvs) = pvs;
                depth_read_only(|| {
                    for b in self
                        .batches
                        .iter_mut()
                        .filter(|b| !b.sky && b.model.is_none() && b.transparent())
                    {
                        draw_batch(
                            b,
                            &self.materials,
                            camera,
                            time,
                            Some(&sky_transform),
                            offset,
                            true,
                            &mut context,
                        );
                    }
                    for b in self.sky_props.iter_mut().filter(|b| b.transparent()) {
                        draw_batch(
                            b,
                            &self.materials,
                            camera,
                            time,
                            Some(&sky_transform),
                            offset,
                            true,
                            &mut context,
                        );
                    }
                    (context.enabled, context.required_pvs) = (false, false);
                    for (i, t) in &entities {
                        if !self.batches[*i].transparent() {
                            continue;
                        }
                        draw_batch(&mut self.batches[*i], &self.materials, camera, time, Some(t), offset, true, &mut context);
                    }
                    (context.enabled, context.required_pvs) = pvs;
                });
                clear_view_depth();
                if let Some(texture) = &mut self.sky_backdrop {
                    let (width, height) = macroquad::miniquad::window::screen_size();
                    if texture.width() != width || texture.height() != height {
                        *texture = Texture2D::from_image(&Image::gen_image_color(
                            width as u16,
                            height as u16,
                            BLACK,
                        ));
                    }
                    // GPU-to-GPU copy of the flushed sky colour. No frame readback.
                    texture.grab_screen();
                    self.bind_atlas();
                }
            }
        }
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        context.cluster = cluster;
        context.enabled = self.optimize;
        context.faces = self.map.visibility.faces(cluster);
        let transform = |b: &Batch| b.model.and_then(|i| find_transform(transforms, i));
        let center = |b: &Batch| transform(b).map_or(b.center, |(_, p, r)| *p + *r * b.center);
        let fades = &self.fades;
        // A fading model is drawn with the transparent things, blended by its opacity.
        let fade = |b: &Batch| {
            b.model
                .and_then(|id| fades.binary_search_by_key(&id, |f| f.0).ok())
                .map_or(1., |at| fades[at].1)
        };
        let mut order = (0..self.batches.len())
            .filter(|&i| {
                let b = &self.batches[i];
                (b.transparent() || fade(b) < 1.) == transparent && !b.overlay
            })
            .collect::<Vec<_>>();
        if transparent {
            order.sort_by(|&a, &b| {
                center(&self.batches[b])
                    .distance_squared(camera)
                    .total_cmp(&center(&self.batches[a]).distance_squared(camera))
            });
        }
        for i in order {
            context.fade = fade(&self.batches[i]);
            let batch = &mut self.batches[i];
            let t = transform(batch);
            if batch.model.is_some() && t.is_none() {
                continue;
            }
            draw_batch(
                batch,
                &self.materials,
                camera,
                time,
                t,
                Vec3::ZERO,
                false,
                &mut context,
            );
        }
        if transparent {
            // A transporter beam: the character's body drawn again in the beam's shader.
            for (id, origin, rotation, shader, strength) in &self.beams {
                let Some(Some(layers)) = self.beam_layers.get(shader) else { continue };
                context.fade = strength.clamp(0., 1.);
                let t = (*id, *origin, *rotation);
                for batch in self.batches.iter_mut().filter(|b| b.model == Some(*id) && b.live.is_some()) {
                    let own = std::mem::replace(&mut batch.layers, layers.iter().map(Layer::share).collect());
                    draw_batch(batch, &self.materials, camera, time, Some(&t), Vec3::ZERO, false, &mut context);
                    batch.layers = own;
                }
            }
        } else {
            for portal in &mut self.camera_portals {
                portal.draw(camera, transforms);
            }
        }
        gl_use_default_material();
        self.stats.batches += context.stats.batches;
        self.stats.culled += context.stats.culled;
        self.stats.triangles += context.stats.triangles;
        self.stats.detail_saved += context.stats.detail_saved;
        self.stats.draws += context.stats.draws;
    }
}
/// The entry for a batch's model. Games with hundreds of scripted models publish a sorted list.
pub(super) fn find_transform(transforms: &[(usize, Vec3, Quat)], id: usize) -> Option<&(usize, Vec3, Quat)> {
    if crate::games::active().rules.drawing.unsorted_transforms {
        transforms.iter().find(|t| t.0 == id)
    } else {
        transforms.binary_search_by_key(&id, |t| t.0).ok().map(|at| &transforms[at])
    }
}
