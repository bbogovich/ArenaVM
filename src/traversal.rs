//! Reviewed BSP movement volumes and ropes. No original scripts are executed.
pub mod current;
use crate::{bsp::Bsp, collision::{Collider, World, PLAYER_CENTER, PLAYER_HALF}, entity::Id, movement::{Player, GRAVITY}};
use crate::bsp::vector;
use anyhow::{Context, Result};
use macroquad::prelude::*;

#[derive(Clone, Debug)]
pub struct Push {
    pub id: Id,
    pub enabled: bool,
    pub volume: Collider,
    pub origin: Vec3,
    pub direction: Vec3,
    pub speed: f32,
    pub launch: bool,
    pub accelerate: bool,
}
#[derive(Debug)]
pub struct Rope {
    pub id: Id,
    pub model: usize,
    pub enabled: bool,
    pub origin: Vec3,
    pub anchor: Vec3,
    pub length: f32,
}
#[derive(Default, Debug)]
pub struct Traversal {
    pub currents: Vec<current::Path>,
    pub pushes: Vec<Push>,
    /// Reviewed map-owned forces for live actors; empty in visits without a binding.
    pub actor_pushes: Vec<Push>,
    pub ropes: Vec<Rope>,
    pub managed_ropes: bool,
}
fn number(e: &std::collections::BTreeMap<String, String>, key: &str, default: f32) -> f32 {
    e.get(key)
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|n| n.is_finite())
        .unwrap_or(default)
}
pub fn launch_velocity(origin: Vec3, target: Vec3) -> Option<Vec3> {
    let height = target.z - origin.z;
    if height <= 0. {
        return None;
    }
    let time = (2. * height / GRAVITY).sqrt();
    Some(((target - origin).truncate() / time).extend(GRAVITY * time))
}
impl Traversal {
    pub fn load(map: &Bsp) -> Result<Self> {
        let mut out = Self::default();
        let rules = crate::games::active().rules.collision;
        for (index, e) in map.entities.iter().enumerate() {
            let class = e.get("classname").map(String::as_str).unwrap_or("");
            let rope = rules.rope_class == Some(class);
            let accelerate = rules.accelerator_class == Some(class);
            if !(rope || accelerate || class == "trigger_push") {
                continue;
            }
            // TriggerPush responds to players unless bit 4 excludes them. Bits 8/16
            // independently exclude monsters/projectiles; they do not invert Alice's push.
            if !rope && number(e, "spawnflags", 0.) as u32 & 4 != 0 {
                continue;
            }
            let model = e
                .get("model")
                .and_then(|s| s.strip_prefix('*'))
                .and_then(|s| s.parse::<usize>().ok())
                .context("Movement entity lacks inline model")?;
            let m = map
                .models
                .get(model)
                .context("Movement inline model out of range")?;
            let origin = e
                .get("origin")
                .and_then(|s| vector(s))
                .unwrap_or(Vec3::ZERO);
            if rope {
                out.ropes.push(Rope {
                    id: Id(index),
                    model,
                    enabled: true,
                    origin,
                    anchor: origin + Vec3::Z * m.max.z,
                    length: m.max.z - m.min.z,
                });
            } else {
                let target = e
                    .get("target")
                    .and_then(|n| map.entities.iter().find(|p| p.get("targetname") == Some(n)))
                    .and_then(|p| p.get("origin"))
                    .and_then(|s| vector(s));
                let angle = number(e, "angle", 0.);
                let mut direction = if angle == -1. {
                    Vec3::Z
                } else if angle == -2. {
                    -Vec3::Z
                } else {
                    vec3(angle.to_radians().cos(), angle.to_radians().sin(), 0.)
                };
                let launch = target.is_some();
                if let Some(target) = target {
                    direction = launch_velocity(origin, target).with_context(|| {
                        format!("Push {index} has a target below its launch origin")
                    })?;
                }
                out.pushes.push(Push {
                    id: Id(index),
                    enabled: true,
                    volume: Collider::model(map, model, origin, Quat::IDENTITY, false)?,
                    origin,
                    direction,
                    speed: number(e, "speed", 1000.).clamp(-1., 10000.),
                    launch,
                    accelerate,
                });
            }
        }
        Ok(out)
    }
    /// Take over which volumes and ropes the level has on, and whether it moves the ropes itself.
    pub fn sync(&mut self, enabled: impl Fn(Id) -> bool, managed_ropes: bool) {
        self.managed_ropes = managed_ropes;
        for p in &mut self.pushes {
            p.enabled = enabled(p.id);
        }
        for r in &mut self.ropes {
            r.enabled = enabled(r.id);
        }
    }
    pub fn push(&self, feet: Vec3, velocity: &mut Vec3) -> bool {
        let mut launch = false;
        for p in self
            .pushes
            .iter()
            .filter(|p| p.enabled && !(p.accelerate && p.speed < 0.))
        {
            // Include the next swept body segment, so fast falls cannot miss a thin pad.
            let center = feet + PLAYER_CENTER;
            if p.volume.touches(
                center,
                center + *velocity * crate::movement::FIXED_DT,
                PLAYER_HALF,
            ) {
                if p.accelerate {
                    *velocity += p.direction * p.speed * (20. * crate::movement::FIXED_DT);
                } else if p.launch {
                    *velocity = p.direction;
                    launch = true;
                } else {
                    *velocity += p.direction * (p.speed - velocity.dot(p.direction));
                }
            }
        }
        launch
    }
    pub fn updraft(&self, feet: Vec3) -> bool {
        let center = feet + PLAYER_CENTER;
        self.pushes.iter().any(|p| {
            p.enabled
                && p.accelerate
                && p.speed < 0.
                && p.volume.touches(center, center, PLAYER_HALF)
        })
    }
    pub fn rope(&self, id: Id) -> Option<&Rope> {
        (!self.managed_ropes)
            .then(|| self.ropes.iter().find(|r| r.id == id && r.enabled))
            .flatten()
    }
    pub fn nearest_rope(&self, world: &World, eye: Vec3, reach: f32) -> Option<&Rope> {
        if self.managed_ropes {
            return None;
        }
        self.ropes
            .iter()
            .filter(|r| r.enabled && r.length > 32.)
            .filter_map(|r| {
                let hand = vec3(
                    r.anchor.x,
                    r.anchor.y,
                    eye.z.clamp(r.anchor.z - r.length, r.anchor.z - 24.),
                );
                let t = world.sweep(eye, hand, Vec3::splat(0.5));
                let distance = eye.distance(hand);
                (distance < reach && !t.start_solid && t.fraction >= 1.).then_some((r, distance))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(r, _)| r)
    }
    pub fn transforms(&self, player: &Player) -> Vec<(usize, Vec3, Quat)> {
        if self.managed_ropes {
            return vec![];
        }
        self.ropes
            .iter()
            .map(|r| {
                let rotation = if player.rope.as_ref().is_some_and(|g| g.id == r.id) {
                    Quat::from_rotation_arc(
                        -Vec3::Z,
                        (player.feet + Vec3::Z * 40. - r.anchor).normalize_or_zero(),
                    )
                } else {
                    Quat::IDENTITY
                };
                (
                    r.model,
                    r.anchor + rotation * (r.origin - r.anchor),
                    rotation,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::movement::{Controls, FixedClock};
    fn current_world() -> World {
        let mut w = World::fixture(&[(vec3(100., -200., -200.), vec3(120., 200., 200.))]);
        w.add_liquid(Vec3::splat(-500.), Vec3::splat(500.), 32, None);
        w.traversal.pushes.push(Push {
            id: Id(1),
            enabled: true,
            origin: Vec3::ZERO,
            volume: Collider::fixture(Vec3::splat(-80.), Vec3::splat(80.)),
            direction: Vec3::X,
            speed: 200.,
            launch: false,
            accelerate: false,
        });
        w
    }
    #[test]
    fn current_moves_idle_swimmer_respects_walls_and_activation() {
        let mut w = current_world();
        let mut p = Player::new(Vec3::ZERO);
        for _ in 0..240 {
            p.tick(&w, Controls::default());
            assert!(w.body_clear(p.feet));
        }
        assert!(p.feet.x > 84. && p.feet.x < 85.1);
        w.traversal.pushes[0].enabled = false;
        let mut stopped = Player::new(Vec3::ZERO);
        for _ in 0..240 {
            stopped.tick(&w, Controls::default());
        }
        assert_eq!(stopped.feet, Vec3::ZERO);
        stopped.feet = vec3(-200., 0., 0.);
        w.traversal.pushes[0].enabled = true;
        for _ in 0..120 {
            stopped.tick(&w, Controls::default());
        }
        assert_eq!(stopped.feet, vec3(-200., 0., 0.));
    }
    #[test]
    fn target_pad_reaches_authored_apex_without_cancelling_crosswise_current_velocity() {
        let mut w = World::fixture(&[]);
        let target = vec3(200., 0., 100.);
        let v = launch_velocity(Vec3::ZERO, target).unwrap();
        let mut p = Player::new(Vec3::ZERO);
        p.velocity = v;
        p.knockback_time = 0.2;
        for _ in 0..60 {
            p.tick(&w, Controls::default());
        }
        assert!(p.feet.distance(target) < 0.1, "{:?}", p.feet);
        w.traversal = current_world().traversal;
        let mut velocity = vec3(-400., 90., -20.);
        w.traversal.push(Vec3::ZERO, &mut velocity);
        assert_eq!(velocity, vec3(200., 90., -20.));
    }
    #[test]
    fn current_and_impulses_are_fixed_rate_pause_safe_and_swept() {
        let w = current_world();
        let mut reference = None;
        for hz in [30, 60, 144] {
            let mut p = Player::new(Vec3::ZERO);
            p.knockback(vec3(600., 0., 0.));
            let mut c = FixedClock::default();
            for _ in 0..hz {
                c.advance(1. / hz as f64, &w, &mut p, Controls::default());
            }
            let json = serde_json::to_value(&p).unwrap();
            if let Some(r) = &reference {
                assert_eq!(&json, r);
            }
            reference = Some(json.clone());
            c.pause();
            c.advance(0., &w, &mut p, Controls::default());
            assert_eq!(serde_json::to_value(p).unwrap(), json);
        }
        let w = World::fixture(&[(vec3(50., -100., -100.), vec3(55., 100., 200.))]);
        let mut p = Player::new(Vec3::ZERO);
        p.knockback(Vec3::X * 1000.);
        for _ in 0..30 {
            p.tick(&w, Controls::default());
            assert!(w.body_clear(p.feet));
        }
        assert!(p.feet.x < 35.);
    }
    fn rope_world() -> World {
        let mut w = World::fixture(&[(vec3(-500., -500., -20.), vec3(500., 500., 0.))]);
        w.traversal.ropes.push(Rope {
            id: Id(2),
            model: 1,
            enabled: true,
            origin: Vec3::Z * 150.,
            anchor: Vec3::Z * 300.,
            length: 290.,
        });
        w
    }
    #[test]
    fn rope_climbs_swings_releases_and_restores_without_teleporting() {
        let w = rope_world();
        let mut p = Player::new(vec3(25., 0., 0.));
        p.grounded = true;
        p.tick(
            &w,
            Controls {
                use_pressed: true,
                ..Default::default()
            },
        );
        assert!(p.rope.is_some());
        let mut restored: Player =
            serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        for _ in 0..120 {
            let input = Controls {
                rise: 1.,
                wish: Vec2::Y,
                ..Default::default()
            };
            p.tick(&w, input);
            restored.tick(&w, input);
            p.validate_world(&w).unwrap();
            assert!(w.body_clear(p.feet));
        }
        assert!(p.feet.z > 90. && p.feet.y > 50.);
        assert_eq!(
            serde_json::to_value(&p).unwrap(),
            serde_json::to_value(restored).unwrap()
        );
        p.tick(
            &w,
            Controls {
                use_pressed: true,
                ..Default::default()
            },
        );
        assert!(p.rope.is_none() && p.script_motion == 0 && p.velocity.length() > 10.);
        for _ in 0..20 {
            p.tick(&w, Controls::default());
        }
        assert!(p.rope.is_none());
    }
    #[test]
    fn rope_rejects_through_wall_grabs_and_blocked_climb_and_releases_on_knockback() {
        let mut w = rope_world();
        let mut p = Player::new(vec3(25., 0., 0.));
        p.grounded = true;
        // Add a moving obstruction after mounting: neither climbing nor swinging may penetrate it.
        p.tick(
            &w,
            Controls {
                use_pressed: true,
                ..Default::default()
            },
        );
        w.set_dynamic(vec![Collider::fixture(
            vec3(-100., -100., 80.),
            vec3(100., 100., 90.),
        )]);
        for _ in 0..120 {
            p.tick(
                &w,
                Controls {
                    rise: 1.,
                    ..Default::default()
                },
            );
            assert!(w.body_clear(p.feet));
        }
        assert!(p.feet.z < 24.1);
        p.knockback(Vec3::Y * 80.);
        assert!(p.rope.is_none());
        w.set_dynamic(vec![Collider::fixture(
            vec3(5., -100., -10.),
            vec3(7., 100., 500.),
        )]);
        assert!(w
            .traversal
            .nearest_rope(&w, vec3(30., 0., 48.), 76.)
            .is_none());
    }
    #[test]
    fn use_press_is_buffered_once_across_high_refresh_frames() {
        let w = rope_world();
        let mut p = Player::new(vec3(25., 0., 0.));
        p.grounded = true;
        let mut c = FixedClock::default();
        c.advance(
            1. / 144.,
            &w,
            &mut p,
            Controls {
                use_pressed: true,
                ..Default::default()
            },
        );
        assert!(p.rope.is_none());
        c.advance(1. / 144., &w, &mut p, Controls::default());
        assert!(p.rope.is_some());
        c.advance(1. / 30., &w, &mut p, Controls::default());
        assert!(p.rope.is_some());
    }
}
