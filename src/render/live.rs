//! What is added to a scene in play: props, characters' surfaces and the swing of ropes.
use super::*;

impl Scene {
    /// Batches for a model with no skeleton made in play, drawn wherever the world says its
    /// entity stands.
    pub fn add_prop(&mut self, assets: &mut Assets, placement: &crate::decorations::Placement) {
        let Some(bank) = &mut self.bank else { return };
        let batches = match placement_batches(assets, placement, None, &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing) {
            Ok(batches) => batches,
            Err(error) => {
                println!("Model {}: {error:#}", placement.name);
                return;
            }
        };
        if let Some(id) = placement.parent {
            self.clip_models.insert(id, placement.name.clone());
        }
        let mut fresh = false;
        for batch in &batches {
            fresh |= Self::ready_materials(&mut self.materials, &mut self.bound_materials, &batch.layers);
        }
        self.batches.extend(batches);
        if fresh {
            self.bind_atlas();
        }
    }
    /// Batches for a character, drawn wherever the world says entity `id` stands. The handles
    /// are for its body to write its vertices into.
    pub fn add_live(
        &mut self,
        assets: &mut Assets,
        id: usize,
        rig: &crate::arena::actors::rig::Rig,
    ) -> Vec<crate::arena::actors::LiveHandle> {
        let mut handles = Vec::new();
        let mut fresh_material = false;
        // A change of model: the body it had would stay, still in its last pose, inside the new one.
        let model = crate::arena::script::world::PLACED_BASE + id;
        self.batches.retain(|b| b.live.is_none() || b.model != Some(model));
        let Some(bank) = &mut self.bank else { return handles };
        for &index in &rig.drawn {
            let surface = &rig.skeleton.surfaces[index];
            let handle = Rc::new(std::cell::RefCell::new(crate::arena::actors::LiveSurface {
                positions: Vec::new(),
                colors: Vec::new(),
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            }));
            handles.push(handle.clone());
            let Some(skin) = rig.skins.get(&surface.name).or_else(|| rig.skins.get("all")) else { continue };
            let skin = skin.to_ascii_lowercase();
            let name = if bank.specs.contains_key(&skin) || skin.contains('/') {
                skin
            } else {
                format!("{}/{skin}", rig.dir)
            };
            let spec = bank
                .specs
                .get(&name)
                .or_else(|| bank.specs.get(name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s)))
                .cloned();
            let layers = match load_layers(
                assets,
                &name,
                spec.as_ref(),
                &bank.specs,
                &mut bank.cache,
                &bank.fallback,
                &bank.white,
                &mut self.missing,
            ) {
                Ok(layers) => layers,
                Err(error) => {
                    println!("Skin {name}: {error:#}");
                    continue;
                }
            };
            let vertices = surface
                .vertices
                .iter()
                .map(|v| Vertex { position: Vec3::ZERO, uv: v.uv, color: [255; 4], normal: Vec4::ZERO })
                .collect::<Vec<_>>();
            fresh_material |= Self::ready_materials(&mut self.materials, &mut self.bound_materials, &layers);
            self.batches.push(Batch {
                sky_box: None,
                name: surface.name.clone(),
                overlay: false,
                normals_ready: false,
                live: Some(handle),
                face_side: shown_side(spec.as_ref(), false),
                motion: None,
                full_indices: surface.indices.clone(),
                parts: Vec::new(),
                bounds: (Vec3::ZERO, Vec3::ZERO),
                detail: Vec::new(),
                animation: None,
                base: vertices.clone(),
                normals: vec![Vec3::Z; vertices.len()],
                mesh: Mesh { vertices, indices: surface.indices.clone(), texture: None },
                deforms: spec.map(|s| s.deforms).unwrap_or_default(),
                sky: false,
                portal: false,
                layers,
                center: Vec3::ZERO,
                model: Some(model),
            });
        }
        if fresh_material {
            self.bind_atlas();
        }
        handles
    }
    pub fn update_ropes(
        &mut self,
        dt: f32,
        hand: Option<(usize, Vec3)>,
        transforms: &[(usize, Vec3, Quat)],
    ) {
        for shape in &mut self.rope_shapes {
            shape.update(
                dt,
                hand.filter(|h| h.0 == shape.model).map(|h| h.1),
                &self.world,
            );
            let Some((_, origin, rotation)) = transforms.iter().find(|t| t.0 == shape.model) else {
                continue;
            };
            if let Some(batch) = self
                .batches
                .iter_mut()
                .find(|b| b.model == Some(shape.model))
            {
                batch.base = shape.vertices(*origin, *rotation);
                batch.bounds = batch.base.iter().fold(
                    (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                    |(lo, hi), v| (lo.min(v.position), hi.max(v.position)),
                );
                batch.center = (batch.bounds.0 + batch.bounds.1) * 0.5;
            }
        }
    }
}
