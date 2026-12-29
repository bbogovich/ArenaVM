//! The posed mesh with its attachments and effects, and how it is drawn.
use super::*;

pub(super) struct Model {
    pub(super) bone_scales: Vec<(usize, f32)>,
    pub(super) frozen: Option<std::rc::Rc<crate::games::alice::frozen::Art>>,
    pub(super) electric: Option<std::rc::Rc<crate::games::alice::electric::Art>>,
    pub(super) burst: Option<crate::games::alice::dismember::burst::Art>,
    pub(super) visible: Vec<bool>,
    pub(super) props: BTreeMap<String, Prop>,
    pub(super) effects: BTreeMap<String, crate::particles::Attached>,
    pub(super) magma_skins: Option<magma_art::Skins>,
    pub(super) own_effect: Option<crate::particles::Attached>,
    pub(super) _material_layers: Vec<std::rc::Rc<crate::render_fx::Surface>>,
    pub(super) face: crate::games::alice::facial::Face,
    pub(super) data: Data,
    pub(super) meshes: Vec<Option<Mesh>>,
    pub(super) attachments: Vec<(usize, f32, Prop)>,
    pub(super) electric_attachments: Vec<usize>,
    pub(super) electric_props: Vec<String>,
}
impl Model {
    pub(super) fn draw_electric(&self, remaining: f32) {
        if remaining <= 0. {
            return;
        }
        if let Some(art) = &self.electric {
            for (mesh, visible) in self.meshes.iter().zip(&self.visible) {
                if *visible {
                    if let Some(mesh) = mesh {
                        art.draw(mesh, remaining);
                    }
                }
            }
            for &i in &self.electric_attachments {
                self.attachments[i].2.draw_electric(art, remaining);
            }
            for name in &self.electric_props {
                self.props[name].draw_electric(art, remaining);
            }
        }
    }
    pub(super) fn draw_frozen(&self) {
        if let Some(art) = &self.frozen {
            for (mesh, visible) in self.meshes.iter().zip(&self.visible) {
                if *visible {
                    if let Some(mesh) = mesh {
                        art.draw(mesh);
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_pose(
        &mut self,
        local: &[Transform],
        mouth: f32,
        time: f32,
        alive: bool,
        transform: Transform,
        scale: f32,
        fullbright: bool,
        attachments: bool,
        visual: &crate::animation_events::VisualState,
        piece: Option<(&str, &str, bool)>,
    ) {
        self.visible.fill(false);
        self.electric_attachments.clear();
        self.electric_props.clear();
        if scale <= 0. {
            return;
        }
        let d = &self.data;
        let mut pose = self.face.pose(&d.skeleton, local, mouth);
        let scales = if self.bone_scales.is_empty() { Vec::new() } else { crate::skeletal::scale_pose(&d.skeleton, &mut pose, &self.bone_scales) };
        self.face.blink(&mut self.meshes, time, alive);
        let mut removed = Vec::new();
        for (i, surface) in d.skeleton.surfaces.iter().enumerate() {
            let mut hidden = d
                .meta
                .hidden
                .iter()
                .any(|p| crate::animation_events::matches(p, &surface.name));
            for (pattern, value) in &visual.surfaces {
                if crate::animation_events::matches(pattern, &surface.name) {
                    hidden = *value;
                }
            }
            if let Some((pattern, cap, fragment)) = piece {
                hidden = if surface.name == cap {
                    false
                } else if fragment {
                    !crate::animation_events::matches(pattern, &surface.name)
                } else {
                    hidden || crate::animation_events::matches(pattern, &surface.name)
                };
            }
            if hidden {
                removed.push((i, self.meshes[i].take()));
            }
        }
        crate::games::alice::character::draw_skin_scaled(
            &d.skeleton,
            &mut self.meshes,
            &pose,
            transform,
            d.def.scale * scale,
            fullbright,
            &scales,
        );
        for (visible, mesh) in self.visible.iter_mut().zip(&self.meshes) {
            *visible = mesh.is_some();
        }
        // Model instances are shared by many actors. Always restore every mesh.
        for (i, mesh) in removed {
            self.meshes[i] = mesh;
        }
        if !attachments {
            return;
        }
        let tag_pose = |bone: usize| Transform {
            translation: transform.point(pose[bone].translation * d.def.scale * scale),
            rotation: transform.rotation * pose[bone].rotation,
        };
        for (i, (tag, size, prop)) in self.attachments.iter_mut().enumerate() {
            let (model, name, _) = &d.meta.attachments[i];
            if visual.removed.contains(name)
                || visual.removed.contains(model)
                || visual.removed.contains(&format!("{model}.tik"))
                || (visual.hide_weapon && name == "tag_weapon")
                || visual.attachments.contains_key(name)
            {
                continue;
            }
            prop.draw_frame(tag_pose(*tag), *size * scale, fullbright, time, true);
            self.electric_attachments.push(i);
        }
        for (name, attachment) in &visual.attachments {
            if let (Some(prop), Some(tag)) = (
                self.props.get_mut(&attachment.model),
                d.skeleton.bones.iter().position(|b| b.name == *name),
            ) {
                prop.draw_frame(
                    tag_pose(tag),
                    attachment.scale * scale,
                    fullbright,
                    attachment.age,
                    true,
                );
                self.electric_props.push(attachment.model.clone());
            }
        }
    }
    pub(super) fn draw_guard(
        &mut self,
        g: &Guard,
        fullbright: bool,
        camera: Vec3,
        atmosphere: &Atmosphere,
        material: &crate::games::alice::character::SkinMaterial,
    ) {
        if let Some(state) = &g.burst {
            material.bind();
            if let Some(art) = &mut self.burst {
                art.draw(state, fullbright);
            }
            material.bind();
            return;
        }
        let d = &self.data;
        let clip = &d.clips[g.clip()];
        let visual = d.events.visual(
            g.clip(),
            g.time,
            clip.duration(),
            clip.frame_time,
            g.state.loops(),
        );
        let recipe = d
            .events
            .clips
            .get(g.clip())
            .into_iter()
            .flatten()
            .find_map(|e| match &e.command {
                crate::animation_events::Command::Gib {
                    cap,
                    animation,
                    surfaces,
                    ..
                } => Some((surfaces.clone(), cap.clone(), animation.clone())),
                _ => None,
            });
        let pose_time = if g.frozen {
            g.time
                .min(if g.ranged { 5. } else { 30. } * clip.frame_time)
        } else {
            g.time
        };
        let local = clip.sample(pose_time, g.state.loops());
        let piece = recipe
            .as_ref()
            .filter(|_| g.dismember.severed)
            .map(|(pattern, cap, _)| (pattern.as_str(), cap.as_str(), false));
        let scale = if g.frozen {
            g.scale * (2.5 - g.time).clamp(0., 1.)
        } else if g.cut {
            g.scale * (1. - g.dismember.fade())
        } else if g.health <= 0. {
            g.scale * (clip.duration() - g.time).clamp(0., 1.)
        } else {
            g.scale
        };
        material.bind();
        self.draw_pose(
            &local,
            0.,
            g.time,
            g.health > 0.,
            Transform {
                translation: g.feet,
                rotation: Quat::from_rotation_z(g.yaw),
            },
            scale,
            fullbright,
            true,
            &visual,
            piece,
        );
        if g.frozen {
            self.draw_frozen();
        }
        if let Some(art) = &self.electric {
            if g.electric > 0. {
                for (mesh, visible) in self.meshes.iter().zip(&self.visible) {
                    if *visible {
                        if let Some(mesh) = mesh {
                            art.draw(mesh, g.electric);
                        }
                    }
                }
            }
        }
        if let (Some(fragment), Some((pattern, cap, animation))) = (&g.dismember.fragment, &recipe)
        {
            let local = self.data.clips[animation].sample(g.dismember.age, false);
            material.draw_dissolving(g.dismember.fade(), || {
                self.draw_pose(
                    &local,
                    0.,
                    g.dismember.age,
                    false,
                    fragment.transform(),
                    fragment.scale,
                    fullbright,
                    false,
                    &Default::default(),
                    Some((pattern, cap, true)),
                )
            });
        }
        if g.cut && g.dismember.age < crate::games::alice::dismember::LIFE {
            self.draw_effects(
                g.clip(),
                g.time,
                false,
                Transform {
                    translation: g.feet,
                    rotation: Quat::from_rotation_z(g.yaw),
                },
                scale,
                camera,
                atmosphere,
            );
        }
        material.bind();
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_effects(
        &mut self,
        clip: &str,
        time: f32,
        looping: bool,
        transform: Transform,
        scale: f32,
        camera: Vec3,
        atmosphere: &Atmosphere,
    ) {
        let d = &self.data;
        let Some(animation) = d.clips.get(clip) else {
            return;
        };
        let visual = d.events.visual(
            clip,
            time,
            animation.duration(),
            animation.frame_time,
            looping,
        );
        let tag_pose = |tag: Option<&str>, at: f32| {
            let Some(bone) =
                tag.and_then(|name| d.skeleton.bones.iter().position(|b| b.name == name))
            else {
                return transform;
            };
            let mut pose = d.skeleton.global_pose(&animation.sample(at, looping));
            crate::skeletal::scale_pose(&d.skeleton, &mut pose, &self.bone_scales);
            Transform {
                translation: transform.point(pose[bone].translation * d.def.scale * scale),
                rotation: transform.rotation * pose[bone].rotation,
            }
        };
        for (tag, a) in &visual.attachments {
            if let Some(effect) = self.effects.get_mut(&a.model) {
                let start = time - a.age;
                let prop = self.props.get(&a.model);
                effect.draw(
                    a.age,
                    scale * a.scale,
                    |at, child_tag| {
                        let mut pose = tag_pose(Some(tag), start + at);
                        if let (Some(prop), Some(child_tag)) = (prop, child_tag) {
                            pose.translation = prop.point(pose, child_tag, scale * a.scale);
                        }
                        pose
                    },
                    |_, _, default| default,
                    camera,
                    atmosphere,
                );
            }
        }
        if let Some(effect) = &mut self.own_effect {
            effect.draw(
                time,
                scale,
                |at, tag| tag_pose(tag, at),
                |name, at, default| {
                    d.events
                        .visual(
                            clip,
                            at,
                            animation.duration(),
                            animation.frame_time,
                            looping,
                        )
                        .emitters
                        .get(name)
                        .copied()
                        .unwrap_or(default)
                },
                camera,
                atmosphere,
            );
        }
    }
    pub(super) fn load(
        assets: &mut Assets,
        name: &str,
        extra: &[String],
        specs: &BTreeMap<String, texture::MaterialSpec>,
    ) -> Result<Self> {
        let data = Data::load(assets, name, extra)?;
        let mut meshes = Vec::new();
        let mut material_layers = Vec::new();
        let mut textures: BTreeMap<String, Texture2D> = BTreeMap::new();
        for s in &data.skeleton.surfaces {
            let used_by_event = data
                .events
                .clips
                .values()
                .flatten()
                .any(|e| match &e.command {
                    crate::animation_events::Command::Gib { cap, .. } => cap == &s.name,
                    crate::animation_events::Command::Surface { name, .. } => {
                        crate::animation_events::matches(name, &s.name)
                    }
                    _ => false,
                });
            if !used_by_event
                && (data.meta.hidden.contains(&s.name) || data.meta.hidden.contains("all"))
            {
                meshes.push(None);
                continue;
            }
            let skin = data
                .def
                .skins
                .get(&s.name)
                .or_else(|| data.def.skins.get("all"))
                .context("NPC surface skin missing")?;
            let path = texture::resolve(assets, &format!("{}/{skin}", data.def.path), specs)
                .or_else(|| texture::resolve(assets, skin, specs))
                .with_context(|| format!("NPC skin {skin}"))?;
            let tex = if let Some(t) = textures.get(&path) {
                t.clone()
            } else {
                let image = texture::decode(assets, &path)?;
                let t = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
                t.set_filter(FilterMode::Linear);
                textures.insert(path, t.clone());
                t
            };
            material_layers.push(crate::render_fx::register(
                assets,
                &tex,
                &[format!("{}/{skin}", data.def.path), skin.clone()],
                specs,
            )?);
            meshes.push(Some(Mesh {
                vertices: s
                    .vertices
                    .iter()
                    .map(|v| Vertex {
                        position: Vec3::ZERO,
                        uv: v.uv,
                        color: [255; 4],
                        normal: Vec4::ZERO,
                    })
                    .collect(),
                indices: s.indices.clone(),
                texture: Some(tex),
            }));
        }
        let mut attachments = Vec::new();
        for (name, tag, scale) in &data.meta.attachments {
            let bone = data
                .skeleton
                .bones
                .iter()
                .position(|b| &b.name == tag)
                .with_context(|| format!("NPC attachment tag {tag}"))?;
            attachments.push((bone, *scale, Prop::load(assets, name, specs)?));
        }
        let face = crate::games::alice::facial::Face::load(
            assets,
            &format!("models/{name}.tik"),
            &data.def,
            &data.skeleton,
            &meshes,
            specs,
        )?;
        let mut props = BTreeMap::new();
        let mut effects = BTreeMap::new();
        for (clip, events) in &data.events.clips {
            if !data.clips.contains_key(clip) {
                continue;
            }
            for event in events {
                if let crate::animation_events::Command::Attach { model, tag, .. } = &event.command
                {
                    if !data.skeleton.bones.iter().any(|b| b.name == *tag)
                        || props.contains_key(model)
                        || effects.contains_key(model)
                    {
                        continue;
                    }
                    let mut effect = crate::particles::Attached::load(assets, model, specs)?;
                    if effect.is_none() && crate::games::alice::wildlife::Kind::from_model(name).is_some() {
                        effect = crate::particles::Attached::load_bursts(
                            assets,
                            model,
                            1. / 30.,
                            specs,
                        )?;
                    }
                    if let Some(effect) = effect {
                        effects.insert(model.clone(), effect);
                    }
                    // An attachment can have both a mesh and emitters (the elder's
                    // pipe is one). Loading its smoke must not suppress the prop.
                    // Effect-only rigs use unskinned dummy geometry as a tag
                    // carrier. Only attachments with assigned skins draw it.
                    if !effects.contains_key(model)
                        || !Definition::load(assets, &format!("models/{model}.tik"))?
                            .skins
                            .is_empty()
                    {
                        props.insert(model.clone(), Prop::load(assets, model, specs)?);
                    }
                }
            }
        }
        let mut own_effect = crate::particles::Attached::load(assets, name, specs)?;
        if name == "c_jabberwock" {
            if let Some(effect) = &mut own_effect {
                // The breath jet's velocity is local to the animated mouth.
                // Pipe smoke and other ambient emitters keep their world axes.
                effect.orient_velocity("sparkle");
            }
        }
        Ok(Self {
            visible: vec![false; meshes.len()],
            bone_scales: Vec::new(),
            electric: Some(crate::games::alice::electric::Art::load(assets, specs)?),
            burst: matches!(name, "cardguard_club" | "cardguard_diamond")
                .then(|| {
                    crate::games::alice::dismember::burst::Art::load(assets, specs, name == "cardguard_diamond")
                })
                .transpose()?,
            frozen: (data.clips.contains_key("death_frozen") || matches!(name,"c_firesnark" | "c_phantasm"))
                .then(|| crate::games::alice::frozen::Art::load(assets, specs))
                .transpose()?,
            props,
            effects,
            magma_skins: if name == crate::games::alice::magma::MODEL {
                Some(magma_art::Skins::load(assets, &data, specs)?)
            } else {
                None
            },
            own_effect,
            face,
            _material_layers: material_layers,
            data,
            meshes,
            attachments,
            electric_attachments: Vec::new(),
            electric_props: Vec::new(),
        })
    }
}
