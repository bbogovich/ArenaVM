//! Effects drawn over a scene: clips of animated props, weapons held over the view, transporter
//! beams and the scripts' effects.
use super::*;

/// Whether an effect's picture, with no shader to say how it is drawn, is light on black, added to
/// what is behind it: one of a kind that holds no alpha has no other way to leave its ground out
/// (assumed).
fn is_light(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    path.ends_with(".jpg") || path.ends_with(".jpeg")
}

impl Scene {
    /// A script told a prop with vertex animation to play a clip.
    pub fn play_vertex_clip(&mut self, assets: &mut Assets, id: usize, clip: &str, time: f32, looping: bool) -> bool {
        let batch_id = crate::arena::script::world::PLACED_BASE + id;
        let Some(path) = self.clip_models.get(&batch_id).cloned() else { return false };
        let Some(model) = crate::arena::models::vertex_clip(assets, &path, clip) else { return false };
        for surface in model.surfaces {
            let frames = Rc::new(surface.frames);
            for batch in self.batches.iter_mut().filter(|b| b.model == Some(batch_id)) {
                let Some(animation) = &mut batch.animation else {
                    continue;
                };
                if batch.name == surface.name && frames.first().is_some_and(|f| f.len() == animation.positions[0].len()) {
                    animation.positions = frames.clone();
                    animation.frame_time = model.frame_time;
                    animation.start = time;
                    animation.looping = looping;
                }
            }
        }
        true
    }
    /// Play once more, from `time`, the frames a placed model goes through.
    pub fn replay(&mut self, id: usize, time: f32) {
        let model = Some(crate::arena::script::world::PLACED_BASE + id);
        for animation in self.batches.iter_mut().filter(|b| b.model == model).filter_map(|b| b.animation.as_mut()) {
            animation.start = time;
        }
    }
    /// Take a placed model from one of its frames to another, where it stays.
    pub fn hold_frame(&mut self, id: usize, from: usize, to: usize, time: f32) {
        let model = Some(crate::arena::script::world::PLACED_BASE + id);
        for animation in self.batches.iter_mut().filter(|b| b.model == model).filter_map(|b| b.animation.as_mut()) {
            animation.held = Some((from, to, time));
        }
    }
    /// Mark one entity's surfaces as drawn over everything.
    pub fn set_overlay(&mut self, id: usize) {
        let model = Some(crate::arena::script::world::PLACED_BASE + id);
        for batch in self.batches.iter_mut().filter(|b| b.model == model) {
            batch.overlay = true;
        }
    }
    /// What goes over the finished view, on a clean depth buffer.
    pub fn draw_overlay(&mut self, camera: Vec3, time: f32, fullbright: bool, transforms: &[(usize, Vec3, Quat)]) {
        if !self.batches.iter().any(|b| b.overlay) {
            return;
        }
        clear_view_depth();
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        let mut context = DrawContext {
            fade: 1.,
            enabled: false,
            required_pvs: false,
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        for pass in [false, true] {
            for batch in self.batches.iter_mut().filter(|b| b.overlay && b.transparent() == pass) {
                let t = batch.model.and_then(|i| find_transform(transforms, i));
                if t.is_some() {
                    draw_batch(batch, &self.materials, camera, time, t, Vec3::ZERO, false, &mut context);
                }
            }
        }
        gl_use_default_material();
    }
    /// Load a beam shader's layers, falling back to `transport`, before `beams` names it.
    pub fn prepare_beam(&mut self, assets: &mut Assets, shader: &str) {
        if self.beam_layers.contains_key(shader) {
            return;
        }
        let Some(bank) = &mut self.bank else { return };
        let name = if bank.specs.contains_key(shader) { shader } else { "transport" };
        let spec = bank.specs.get(name).cloned();
        let layers = spec.as_ref().and_then(|spec| {
            load_layers(assets, name, Some(spec), &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing).ok()
        });
        if let Some(layers) = &layers {
            let mut fresh = false;
            for layer in layers {
                let slot = layer.material;
                let base = slot % BLEND_COUNT;
                let stand_in = if slot >= BLEND_COUNT { base } else { 0 };
                if slot != stand_in && Rc::ptr_eq(&self.materials[slot], &self.materials[stand_in]) {
                    if let Ok(material) = world_material(slot) {
                        self.bound_materials.push(material.clone());
                        self.materials[slot] = material;
                        fresh = true;
                    }
                }
            }
            if fresh {
                self.bind_atlas();
            }
        }
        self.beam_layers.insert(shader.to_owned(), layers);
    }
    /// Whether the game's shaders define this one.
    pub fn has_shader(&self, name: &str) -> bool {
        self.bank.as_ref().is_some_and(|b| b.specs.contains_key(name))
    }
    /// Weapon effects: sprites and beams, each drawn in its own shader. They join the sorted
    /// transparent queue, where quads sharing a shader layer go out in one draw. A sprite is its
    /// image's size times its scale, facing the view unless it lies flat.
    pub fn draw_effects(&mut self, assets: &mut Assets, eye: Vec3, forward: Vec3, time: f32, draws: &[crate::arena::script::fx::Draw]) {
        use crate::arena::script::fx::Shape;
        if draws.is_empty() {
            return;
        }
        let right = forward.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::Y);
        let up = right.cross(forward).normalize_or_zero();
        let mut order = (0..draws.len()).filter(|&i| !draws[i].shader.is_empty()).collect::<Vec<_>>();
        order.sort_by(|a, b| draws[*a].shader.cmp(&draws[*b].shader));
        for group in order.chunk_by(|a, b| draws[*a].shader == draws[*b].shader) {
            let shader = draws[group[0]].shader.clone();
            if !self.effect_layers.contains_key(&shader) {
                let layers = self.bank.as_mut().and_then(|bank| {
                    let spec = bank.specs.get(&shader).cloned();
                    let mut layers = load_layers(assets, &shader, spec.as_ref(), &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing).ok()?;
                    let flat = !matches!(draws[group[0]].shape, Shape::Piece { .. });
                    if spec.is_none() && flat && texture::resolve(assets, &shader, &BTreeMap::new()).is_some_and(|path| is_light(&path)) {
                        layers.iter_mut().for_each(|l| l.spec.blend = Blend::Add);
                    }
                    // A shader with no image found at all draws nothing rather than a grey square.
                    (spec.is_some() || !self.missing.last().is_some_and(|m| *m == shader)).then_some(layers)
                });
                self.effect_layers.insert(shader.clone(), layers);
            }
            let Some(Some(layers)) = self.effect_layers.get(&shader) else { continue };
            let Some(first) = layers.first().and_then(|l| l.textures.first()) else { continue };
            let image = vec2(first.width(), first.height());
            // As many to a mesh as its 16-bit indices reach.
            let mut rest = group;
            while !rest.is_empty() {
                let mut size = 0;
                let count = rest.iter().take_while(|&&i| {
                    size += match &draws[i].shape {
                        Shape::Piece { piece, surface, .. } => piece.surfaces[*surface].vertices.len(),
                        _ => 4,
                    };
                    size <= 64000
                });
                let (chunk, later) = rest.split_at(count.count().max(1));
                rest = later;
                let solid = chunk.iter().all(|&i| matches!(draws[i].shape, Shape::Piece { .. }));
                let mut vertices = Vec::with_capacity(chunk.len() * 4);
                let mut indices = Vec::with_capacity(chunk.len() * 6);
                let mut tinted = false;
                for &i in chunk {
                    let d = &draws[i];
                    tinted |= d.color[0] < 255 || d.color[1] < 255 || d.color[2] < 255;
                    if let Shape::Piece { piece, surface, at, turn, scale } = &d.shape {
                        let (look, base) = (&piece.surfaces[*surface], vertices.len() as u16);
                        vertices.extend(look.vertices.iter().map(|(p, uv)| Vertex { position: *at + *turn * (*p * *scale), uv: *uv, normal: Vec4::ZERO, color: d.color }));
                        indices.extend(look.indices.iter().map(|i| base + i));
                        continue;
                    }
                    let corners = match d.shape {
                        Shape::Sprite { center, scale, absolute, roll, facing } => {
                            let (r, u) = match facing {
                                Some(n) => {
                                    let r = n.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
                                    (r, r.cross(n).normalize_or_zero())
                                }
                                None => (right, up),
                            };
                            let (sin, cos) = roll.to_radians().sin_cos();
                            let (r, u) = (r * cos + u * sin, u * cos - r * sin);
                            let half = if absolute { Vec2::splat(scale * 0.5) } else { image * scale * 0.5 };
                            let (r, u) = (r * half.x, u * half.y);
                            [center - r + u, center + r + u, center + r - u, center - r - u]
                        }
                        Shape::Beam { from, to, width } => {
                            let side = (to - from).cross(eye - (from + to) * 0.5).try_normalize().unwrap_or(up) * (width * 0.5);
                            [from + side, to + side, to - side, from - side]
                        }
                        Shape::Streak { tail, head, width } => {
                            let side = (head - tail).cross(eye - (tail + head) * 0.5).try_normalize().unwrap_or(up) * (width * 0.5);
                            [tail - side, tail + side, head + side, head - side]
                        }
                        Shape::Quad { corners } => corners,
                        Shape::Piece { .. } => unreachable!("drawn above"),
                    };
                    let base = vertices.len() as u16;
                    for (corner, uv) in corners.into_iter().zip([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)]) {
                        vertices.push(Vertex { position: corner, uv, normal: Vec4::ZERO, color: d.color });
                    }
                    indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
                let mut passes = Vec::new();
                for layer in layers {
                    let mut stage = layer.spec.clone();
                    // Additive layers fade by their vertex alpha, as the effect's opacity.
                    if stage.blend == Blend::Add {
                        stage.blend = Blend::AlphaAdd;
                    }
                    stage.depth_write &= solid;
                    // A solid model's own light and colours aren't its owner's to change.
                    let own_colours = solid && (stage.diffuse || stage.identity || stage.rgb.is_some() || stage.constant_rgb.is_some());
                    // One that brightens what is behind it (`GL_DST_COLOR GL_ONE`) takes no notice of
                    // alpha, so it fades by its colour.
                    let brightens = stage.blend == Blend::ColorAdd;
                    let tinted = (tinted && !own_colours) || brightens;
                    let mut mesh = Mesh { vertices: vertices.clone(), indices: indices.clone(), texture: Some(layer.textures[layer.spec.frame(time)].clone()) };
                    for v in &mut mesh.vertices {
                        let view = (eye - v.position).normalize_or_zero();
                        v.uv = layer.spec.view_uv(v.uv, v.position, Vec3::Z, eye, time);
                        let own = layer.spec.opacity(Vec3::Z, view, v.color[3]);
                        let alpha = if layer.spec.vertex_alpha { own } else { own * v.color[3] as f32 / 255. };
                        v.color[3] = (alpha * 255.) as u8;
                        if brightens {
                            let base = if own_colours { [255; 4] } else { v.color };
                            for c in 0..3 {
                                v.color[c] = (base[c] as f32 * alpha.clamp(0., 1.)) as u8;
                            }
                        }
                    }
                    if let Ok(pass) = crate::render_fx::pass(mesh, &stage, false, tinted, Default::default()) {
                        passes.push(pass);
                    }
                }
                crate::render_fx::submit(passes, true);
            }
        }
    }
    /// Each blend takes a pipeline, and only so many are allowed, so a level builds just the ones
    /// it uses. A character or a model made in play can bring one the level had no use for.
    /// True when one was built.
    pub(super) fn ready_materials(materials: &mut [Rc<Material>], bound: &mut Vec<Rc<Material>>, layers: &[Layer]) -> bool {
        let mut fresh = false;
        for layer in layers {
            let slot = layer.material;
            let base = slot % BLEND_COUNT;
            let stand_in = if slot >= BLEND_COUNT { base } else { 0 };
            if slot != stand_in && Rc::ptr_eq(&materials[slot], &materials[stand_in]) {
                match world_material(slot) {
                    Ok(material) => {
                        bound.push(material.clone());
                        materials[slot] = material;
                        fresh = true;
                    }
                    Err(error) => println!("Blend {slot}: {error:#}"),
                }
            }
        }
        fresh
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_picture_without_alpha_or_shader_is_light() {
        assert!(super::is_light("gfx/misc/Glow.JPG"));
        assert!(!super::is_light("gfx/misc/smoke.tga"));
    }
}
