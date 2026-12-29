//! One placed character: its reactions, footing and saved state.
use super::*;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Actor {
    #[serde(default, skip_serializing_if = "crate::games::alice::electric::inactive")]
    pub(super) electric: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) walk: Option<ambient::Walk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) guide: Option<companions::State>,
    #[serde(default)]
    pub(super) watch: crate::games::alice::facial::Watch,
    #[serde(skip)]
    pub(super) mouth: f32,
    pub(super) story_visible: bool,
    pub(super) speaking: bool,
    #[serde(default)]
    pub(super) ending_talk: bool,
    pub(super) model: usize,
    pub(super) spawn: Spawn,
    pub(super) yaw: f32,
    pub(super) time: f32,
    pub(super) greeting: f32,
    pub(super) cooldown: f32,
    pub(super) guard: Option<Guard>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) ant: Option<crate::games::alice::ant::Ant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) chess: Option<crate::games::alice::chess::Piece>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) imp: Option<crate::games::alice::fire_imp::Imp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) clock: Option<crate::games::alice::clockwork::Automaton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) resident: Option<resident::Resident>,
    // Keep the authored Spawn unchanged: it is the identity used by old saves.
    #[serde(default)]
    pub(super) footing: Option<Vec3>,
    #[serde(default)]
    pub(super) falling: f32,
}
impl Actor {
    /// The bounds `Npcs::restore` enforces on every saved actor.
    pub(super) fn validate_save(&self) -> Result<()> {
        ensure!(
            self.watch.valid()
                && (0. ..=crate::games::alice::electric::LIFE).contains(&self.electric)
                && self
                    .walk
                    .as_ref()
                    .is_none_or(|w| self.spawn.name == "return_insane2" && w.valid())
                && self.time >= 0.
                && self.greeting >= 0.
                && self.cooldown >= 0.
                && self.footing.is_none_or(|p| p.is_finite())
                && self.yaw.is_finite()
                && (0. ..=800.).contains(&self.falling),
            "Invalid saved NPC timers"
        );
        ensure!(
            self.guide.as_ref().is_none_or(|g| g.valid(&self.spawn)
                && self.resident.is_none()
                && self.guard.is_none()),
            "Invalid companion state"
        );
        if let Some(g) = &self.guard {
            g.validate_save()?;
        }
        if let Some(a) = &self.ant {
            a.validate()?;
            ensure!(
                (a.enabled || garden::can_wait(&self.spawn))
                    && a.model() == self.spawn.model
                    && a.scale == self.spawn.scale
                    && self.guard.is_none(),
                "Saved Ant type changed"
            );
        }
        if let Some(p) = &self.resident {
            p.validate(&self.spawn)?;
            ensure!(
                self.guard.is_none()
                    && self.ant.is_none()
                    && self.chess.is_none()
                    && self.imp.is_none()
                    && self.clock.is_none(),
                "Resident has two owners"
            );
        }
        if let Some(p) = &self.clock {
            p.validate()?;
            ensure!(
                self.spawn.model == crate::games::alice::clockwork::MODEL
                    && p.scale == self.spawn.scale
                    && self.guard.is_none()
                    && self.ant.is_none()
                    && self.chess.is_none()
                    && self.imp.is_none(),
                "Saved Clockwork type changed"
            );
        }
        if let Some(p) = &self.imp {
            p.validate()?;
            ensure!(
                self.spawn.model == crate::games::alice::fire_imp::MODEL
                    && p.scale == self.spawn.scale
                    && self.guard.is_none()
                    && self.ant.is_none()
                    && self.chess.is_none(),
                "Saved Fire Imp type changed"
            );
        }
        if let Some(p) = &self.chess {
            p.validate()?;
            ensure!(
                p.kind.model() == self.spawn.model
                    && p.scale == self.spawn.scale
                    && self.guard.is_none()
                    && self.ant.is_none(),
                "Saved chess type changed"
            );
        }
        Ok(())
    }
    pub(super) fn position(&self) -> Vec3 {
        self.ant
            .as_ref()
            .map(|a| a.feet)
            .or_else(|| self.chess.as_ref().map(|p| p.feet))
            .or_else(|| self.imp.as_ref().map(|p| p.feet))
            .or_else(|| self.clock.as_ref().map(|p| p.feet))
            .or_else(|| self.resident.as_ref().map(|p| p.position()))
            .or_else(|| self.guard.as_ref().map(|g| g.feet))
            .unwrap_or(self.footing.unwrap_or(self.spawn.origin))
    }
    pub(super) fn target(&self) -> Vec3 {
        self.position() + Vec3::Z * (32. * self.spawn.scale).clamp(12., 100.)
    }
    pub(super) fn visible(&self, world: &World, eye: Vec3) -> bool {
        let trace = world.sweep(eye, self.target(), Vec3::splat(0.5));
        !trace.start_solid && trace.fraction >= 1.
    }
    pub(super) fn can_greet(&self, world: &World, eye: Vec3, aim: Vec3) -> bool {
        self.cooldown <= 0. && talk_reachable(world, eye, aim, self.target())
    }
    pub(super) fn tick(&mut self, dt: f32, world: &World, eye: Vec3) {
        if dt <= 0. {
            return;
        }
        self.time += dt;
        let was_greeting = self.greeting > 0.;
        self.greeting = (self.greeting - dt).max(0.);
        if was_greeting && self.greeting == 0. && !self.speaking {
            self.ending_talk = true;
            self.time = 0.;
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        self.face(dt, world, eye, self.greeting > 0.);
    }
    pub(super) fn face(&mut self, dt: f32, world: &World, eye: Vec3, attentive: bool) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let delta = eye - self.target();
        if delta.truncate().length_squared() < 0.01 {
            return;
        }
        let range = if attentive { 1200. } else { 400. };
        let desired = if delta.length_squared() < range * range && self.visible(world, eye) {
            delta.y.atan2(delta.x)
        } else if attentive {
            self.yaw
        } else {
            self.spawn.yaw
        };
        let difference = (desired - self.yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        self.yaw += difference.clamp(-dt * 1.8, dt * 1.8);
    }
    pub(super) fn ground(&mut self, dt: f32, world: &World, meta: &Metadata) {
        if let Some(p) = &mut self.resident {
            p.place(world);
            return;
        }
        if let Some(p) = &mut self.clock {
            if self.footing.is_none() {
                let target = p.target(0);
                p.feet = world
                    .actor_footing(p.feet, Vec3::Z * target.half.z, target.half, 1024.)
                    .unwrap_or(p.feet);
                self.footing = Some(p.feet);
            }
            return;
        }
        if let Some(p) = &mut self.imp {
            if p.launch.is_some() { self.footing = Some(p.feet); }
            if self.footing.is_none() {
                let target = p.target(0);
                p.feet = world
                    .actor_footing(p.feet, Vec3::Z * target.half.z, target.half, 1024.)
                    .unwrap_or(p.feet);
                self.footing = Some(p.feet);
            }
            return;
        }
        if let Some(p) = &mut self.chess {
            if self.footing.is_none() {
                let target = p.target(0);
                p.feet = world
                    .actor_footing(p.feet, Vec3::Z * target.half.z, target.half, 1024.)
                    .unwrap_or(p.feet);
                self.footing = Some(p.feet);
            }
            return;
        }
        if let Some(a) = &mut self.ant {
            if self.footing.is_none() {
                let target = a.target(0);
                a.feet = world
                    .actor_footing(a.feet, Vec3::Z * target.half.z, target.half, 1024.)
                    .unwrap_or(a.feet);
                self.footing = Some(a.feet);
            }
            return;
        }
        if let Some(g) = &mut self.guard {
            g.place(world);
            return;
        }
        if meta.airborne {
            return;
        }
        let (min, max) = meta
            .bounds
            .unwrap_or((vec3(-16., -16., 0.), vec3(16., 16., 60.)));
        let center = (min + max) * (0.5 * self.spawn.scale);
        let half = (max - min) * (0.5 * self.spawn.scale);
        let feet = self.position();
        if self.footing.is_none() {
            self.footing = Some(
                world
                    .actor_footing(feet, center, half, 1024.)
                    .unwrap_or(feet),
            );
            return;
        }
        if dt <= 0. || !dt.is_finite() {
            return;
        }
        // Follow support under a stationary actor, and fall if it moves away.
        // Do not snap downward to a different floor after initial placement.
        let dt = dt.min(0.1);
        self.falling = (self.falling + 800. * dt).min(800.);
        let end = feet - Vec3::Z * self.falling * dt;
        let trace = world.sweep(feet + center, end + center, half);
        if !trace.start_solid {
            self.footing = Some(feet.lerp(end, trace.fraction));
        } else if let Some(p) = world.actor_footing(feet, center, half, 8.) {
            self.footing = Some(p);
        }
        if trace.start_solid || trace.fraction < 1. {
            self.falling = 0.;
        }
    }
}
/// Original port interaction geometry, shared by placed and controller-owned actors.
pub fn talk_reachable(world: &World, eye: Vec3, aim: Vec3, target: Vec3) -> bool {
    let delta = target - eye;
    delta.length_squared() < 140. * 140.
        && (delta.length_squared() < 20. * 20. || delta.normalize().dot(aim) > 0.75)
        && {
            let trace = world.sweep(eye, target, Vec3::splat(0.5));
            !trace.start_solid && trace.fraction >= 1.
        }
}
