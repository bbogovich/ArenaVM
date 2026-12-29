//! Script-owned actors and headless rigs that pose the same models.
use super::*;

/// A script-owned actor using the same mesh, attachment and animation path as placed NPCs.
pub struct Puppet(
    pub(super) Model,
    pub(super) bool,
    pub(super) f32,
    pub(super) crate::games::alice::character::SkinMaterial,
    pub(super) Option<crate::games::alice::cinematic::ActorPose>,
    pub(super) crate::games::alice::facial::Watch,
);
impl Puppet {
    pub fn draw_electric(&self, remaining: f32) {
        self.0.draw_electric(remaining);
        self.3.bind();
    }
    pub fn atmosphere(&self, atmosphere: &Atmosphere, camera: Vec3) {
        self.3.atmosphere(atmosphere, camera);
    }
    pub fn handoff_pose(&self) -> Option<&crate::games::alice::cinematic::ActorPose> {
        self.4.as_ref().filter(|p| !p.local.is_empty())
    }
    pub fn idle_clip(&self) -> &str {
        &self.0.data.idle
    }
    pub fn load(
        assets: &mut Assets,
        name: &str,
        clips: &[&str],
        specs: &BTreeMap<String, texture::MaterialSpec>,
    ) -> Result<Self> {
        Ok(Self(
            Model::load(
                assets,
                name,
                &clips.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                specs,
            )?,
            true,
            0.,
            crate::games::alice::character::skin_material()?,
            (name == "alice").then(|| crate::games::alice::cinematic::ActorPose {
                local: Vec::new(),
                transform: Transform {
                    translation: Vec3::ZERO,
                    rotation: Quat::IDENTITY,
                },
                scale: 1.,
            }),
            Default::default(),
        ))
    }
    pub fn tag(
        &self,
        name: &str,
        clip: &str,
        time: f32,
        transform: Transform,
        scale: f32,
    ) -> Option<Transform> {
        self.sample_tag(name, clip, time, transform, scale, false)
    }
    pub fn looping_tag(
        &self,
        name: &str,
        clip: &str,
        time: f32,
        transform: Transform,
        scale: f32,
    ) -> Option<Transform> {
        self.sample_tag(name, clip, time, transform, scale, true)
    }
    pub(super) fn sample_tag(
        &self,
        name: &str,
        clip: &str,
        time: f32,
        transform: Transform,
        scale: f32,
        looping: bool,
    ) -> Option<Transform> {
        let d = &self.0.data;
        let tag = d.skeleton.bones.iter().position(|b| b.name == name)?;
        let mut local = d.clips.get(clip)?.sample(time, looping);
        self.5.apply(&d.skeleton, &mut local);
        let mut pose = d.skeleton.global_pose(&local);
        crate::skeletal::scale_pose(&d.skeleton, &mut pose, &self.0.bone_scales);
        Some(Transform {
            translation: transform.point(pose[tag].translation * d.def.scale * scale),
            rotation: transform.rotation * pose[tag].rotation,
        })
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_filtered(
        &mut self,
        clip: &str,
        time: f32,
        looping: bool,
        transform: Transform,
        scale: f32,
        fullbright: bool,
        hidden: &[&str],
    ) {
        let mut removed = Vec::new();
        for (i, surface) in self.0.data.skeleton.surfaces.iter().enumerate() {
            if hidden.contains(&surface.name.as_str()) {
                removed.push((i, self.0.meshes[i].take()));
            }
        }
        self.draw(clip, time, looping, transform, scale, fullbright);
        for (i, mesh) in removed {
            self.0.meshes[i] = mesh;
        }
    }
    pub fn mouth(&mut self, amount: f32) {
        self.2 = amount;
    }
    /// Scene-local authored jaw range; caller resets it between scenes.
    pub fn mouth_angle(&mut self, degrees: f32) {
        self.0.face.mouth_angle(degrees);
    }
    pub fn watch(&mut self, watch: crate::games::alice::facial::Watch) {
        self.5 = watch;
    }
    pub(crate) fn bone_scales(&mut self, scales: &[(&str, f32)]) {
        self.0.bone_scales = scales.iter().filter_map(|(name, scale)| {
            self.0.data.skeleton.bones.iter().position(|b| b.name.eq_ignore_ascii_case(name)).map(|i| (i, scale.clamp(0., 4.)))
        }).collect();
    }
    /// A translucent skeletal silhouette, used by the Duchess's phase trail.
    pub(crate) fn draw_afterimage(
        &mut self,
        clip: &str,
        time: f32,
        transform: Transform,
        alpha: f32,
    ) {
        let d = &self.0.data;
        let Some(animation) = d.clips.get(clip) else {
            return;
        };
        let pose = d.skeleton.global_pose(&animation.sample(time, true));
        for (surface, mesh) in d.skeleton.surfaces.iter().zip(&mut self.0.meshes) {
            if surface.name.starts_with("cap_") {
                continue;
            }
            let Some(mesh) = mesh else { continue };
            for (src, dst) in surface.vertices.iter().zip(&mut mesh.vertices) {
                dst.position = transform.point(src.position(&pose) * d.def.scale);
                dst.color = [255, 255, 255, (alpha.clamp(0., 1.) * 255.) as u8];
            }
            crate::render_fx::effect(mesh, crate::materials::Blend::Alpha);
        }
        gl_use_default_material();
    }
    pub fn show_attachments(&mut self, visible: bool) {
        self.1 = visible;
    }
    /// Persist script-owned surface state across animation changes.
    pub(crate) fn surface_visible(&mut self, name: &str, visible: bool) {
        let name = name.to_lowercase();
        if visible { self.0.data.meta.hidden.remove(&name); }
        else { self.0.data.meta.hidden.insert(name); }
    }
    pub(crate) fn reset_effects(&mut self) {
        if let Some(effect) = &self.0.own_effect {
            self.0.own_effect = Some(effect.fork());
        }
        for effect in self.0.effects.values_mut() {
            *effect = effect.fork();
        }
    }
    pub(crate) fn tune_effects(&mut self, size: f32, opacity: f32) {
        for effect in self
            .0
            .own_effect
            .iter_mut()
            .chain(self.0.effects.values_mut())
        {
            effect.resize(size);
            effect.attenuate(opacity);
        }
    }
    pub fn draw(
        &mut self,
        clip: &str,
        time: f32,
        looping: bool,
        transform: Transform,
        scale: f32,
        fullbright: bool,
    ) {
        self.draw_dissolving(clip, time, looping, transform, scale, fullbright, 0.);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_dissolving(
        &mut self,
        clip: &str,
        time: f32,
        looping: bool,
        transform: Transform,
        scale: f32,
        fullbright: bool,
        dissolve: f32,
    ) {
        let d = &self.0.data;
        let animation = d.clips.get(clip).unwrap_or(&d.clips[&d.idle]);
        let mut local = animation.sample(time, looping);
        self.5.apply(&d.skeleton, &mut local);
        if let Some(pose) = &mut self.4 {
            pose.local.clone_from(&local);
            pose.transform = transform;
            pose.scale = scale;
        }
        let visual = d.events.visual(
            clip,
            time,
            animation.duration(),
            animation.frame_time,
            looping,
        );
        let material = self.3.clone();
        material.draw_dissolving(dissolve, || {
            self.0.draw_pose(
                &local,
                self.2,
                time,
                !clip.starts_with("death"),
                transform,
                scale,
                fullbright,
                self.1,
                &visual,
                None,
            )
        });
        if clip == "death_frozen" {
            self.0.draw_frozen();
        }
    }
    pub fn draw_performance(
        &mut self,
        speaking: bool,
        time: f32,
        transform: Transform,
        scale: f32,
        fullbright: bool,
    ) {
        let d = &self.0.data;
        let (local, clip, at, looping) = d.performance(&d.idle, speaking, false, time);
        if let Some(pose) = &mut self.4 {
            pose.local.clone_from(&local);
            pose.transform = transform;
            pose.scale = scale;
        }
        let animation = &d.clips[&clip];
        let visual = d.events.visual(
            &clip,
            at,
            animation.duration(),
            animation.frame_time,
            looping,
        );
        self.3.bind();
        self.0.draw_pose(
            &local, self.2, time, true, transform, scale, fullbright, self.1, &visual, None,
        );
    }
    pub fn draw_guard(
        &mut self,
        guard: &Guard,
        fullbright: bool,
        camera: Vec3,
        atmosphere: &Atmosphere,
    ) {
        self.3.atmosphere(atmosphere, camera);
        self.0
            .draw_guard(guard, fullbright, camera, atmosphere, &self.3);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw_effects(
        &mut self,
        clip: &str,
        time: f32,
        looping: bool,
        transform: Transform,
        scale: f32,
        camera: Vec3,
        atmosphere: &Atmosphere,
    ) {
        self.0
            .draw_effects(clip, time, looping, transform, scale, camera, atmosphere);
        self.3.bind();
    }
}
/// Headless rig access for scene-owned Heart/Spade encounter pools.
pub struct CardRig(pub(super) Data);
impl CardRig {
    pub fn load(assets: &mut Assets, kind: crate::games::alice::cards::Kind) -> Result<Self> { Ok(Self(Data::load(assets, kind.model(), &kind.clips().iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())?)) }
    pub fn step(&self, guard: &mut crate::games::alice::cards::Guard, world: &World, eye: Vec3, out: &mut combat::Feedback) { guard.step(world, eye, &self.0, out); }
}
impl Puppet {
    /// Draw a supplied death animation with only one side of its authored surface split.
    pub fn draw_split(&mut self, clip: &str, time: f32, looping: bool, at: Transform, pattern: &str, detached: bool, bright: bool) {
        let data=&self.0.data;let animation=&data.clips[clip];
        let local=animation.sample(time,looping);
        let visual=data.events.visual(clip,time,animation.duration(),animation.frame_time,looping);
        self.3.bind();self.0.draw_pose(&local,0.,time,looping,at,1.,bright,false,&visual,Some((pattern,"",detached)));
    }
    pub fn draw_card(&mut self, guard: &crate::games::alice::cards::Guard, bright: bool, camera: Vec3, atmosphere: &Atmosphere) {
        self.3.atmosphere(atmosphere, camera); self.0.draw_card(guard, bright, &self.3);
    }
}
pub fn guard_timing(assets: &mut Assets) -> Result<Timing> {
    Data::load(assets, "cardguard_club", &[])?
        .combat
        .context("Missing club guard clips")
}
