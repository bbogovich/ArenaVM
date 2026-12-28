//! What the two chess visits share: the placed cast and its movement and combat, the map markers and
//! camera tracks, and the check helpers. Each level keeps its scenes, its events and what differs.
use super::state;
use crate::{assets::Assets, bsp::Bsp, collision::{Collider, World}, skeletal::{Animation, Definition, Skeleton, Transform}};
use crate::games::alice::{
    ant::Timing,
    chess::{Kind, Piece as CombatPiece},
    cinematic::{Camera, Track},
    combat::{DamageKind, Feedback, Hit, Target},
    fortress::spline::Spline,
    level::{Combat, LevelArt, LevelController},
    npc::{attack_fx, Puppet},
};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Model clips by `<model>/<clip>`: duration, frame time and ground speed.
pub(super) type Clips = BTreeMap<String, (f32, f32, f32)>;
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Walk {
    pub points: Vec<Vec3>,
    pub leg: usize,
    pub pause: f32,
    pub remove: bool,
    pub fight_after: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Flight {
    pub velocity: Vec3,
    pub time: f32,
}
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Actor<const BASE: usize> {
    pub flight: Option<Flight>,
    pub pad: Option<usize>,
    pub entity: usize,
    pub instance: usize,
    pub name: String,
    pub source: String,
    pub model: String,
    pub white: bool,
    pub floor: f32,
    pub damageable: bool,
    pub counted: bool,
    pub idle: f32,
    #[serde(default)]
    pub unseen: f32,
    pub foe: Option<String>,
    pub walk: Option<Walk>,
    pub piece: CombatPiece,
}
impl<const BASE: usize> Actor<BASE> {
    pub fn id(&self) -> usize {
        BASE + self.entity * 4 + self.instance
    }
    /// Everything a restored actor must satisfy besides the piece's own limits.
    pub fn validate_motion(&self, walk_limit: usize) -> Result<()> {
        if let Some(f) = &self.flight {
            ensure!(
                f.velocity.is_finite() && f.velocity.length() < 10000.,
                "Invalid chess leap"
            );
            state::clock("chess flight", f.time, 10.)?;
        }
        state::clock("chess inactivity", self.idle, 15.)?;
        state::clock("chess enemy retention", self.unseen, 10.)?;
        ensure!(
            self.instance < 4
                && self.floor.is_finite()
                && (0. ..=self.piece.kind.health()).contains(&self.floor),
            "Invalid chess actor"
        );
        if let Some(w) = &self.walk {
            ensure!(
                w.leg < w.points.len()
                    && w.points.len() <= walk_limit
                    && w.points.iter().all(|v| v.is_finite()),
                "Invalid chess walk"
            );
            state::clock("chess walk pause", w.pause, 3.)?;
        }
        Ok(())
    }
    /// The clip, its time and whether it loops.
    pub fn pose(&self) -> (&'static str, f32, bool) {
        let clip = if self.walk.is_some() {
            walk_clip(self.piece.kind)
        } else {
            self.piece.clip()
        };
        (clip, self.piece.time, self.walk.is_some() || self.piece.loops())
    }
}
pub(super) fn walk_clip(kind: Kind) -> &'static str {
    if kind == Kind::Pawn {
        "walk"
    } else {
        "walk_1"
    }
}
pub(super) fn at(e: &crate::games::alice::Entity) -> Transform {
    Transform {
        translation: e
            .get("origin")
            .and_then(|s| crate::bsp::vector(s))
            .unwrap_or_default(),
        rotation: Quat::from_rotation_z(
            e.get("angle")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.)
                .to_radians(),
        ),
    }
}
pub(super) struct Pad {
    pub id: usize,
    pub volume: Collider,
    pub velocity: Vec3,
}
/// The map's named markers and named trigger volumes.
pub(super) fn markers(map: &Bsp) -> Result<(BTreeMap<String, Transform>, BTreeMap<String, Collider>)> {
        let mut points = BTreeMap::new();
        let mut volumes = BTreeMap::new();
        for e in &map.entities {
            if let Some(n) = e.get("targetname") {
                // Duplicate instructor marker: first BSP entity (#293), stable map order.
                points.entry(n.clone()).or_insert_with(|| at(e));
                if let Some(m) = e
                    .get("model")
                    .and_then(|m| m.strip_prefix('*'))
                    .and_then(|m| m.parse().ok())
                {
                    if e.get("classname").is_some_and(|c| c.starts_with("trigger")) {
                        volumes.insert(
                            n.clone(),
                            Collider::model(map, m, at(e).translation, Quat::IDENTITY, false)?,
                        );
                    }
                }
            }
        }
    Ok((points, volumes))
}
/// The camera tracks `<prefix><name>`, by name.
pub(super) fn tracks(a: &mut Assets, prefix: &str, names: &[&str]) -> Result<BTreeMap<String, Spline>> {
    let mut cameras = BTreeMap::new();
    for n in names {
        cameras.insert(
            (*n).into(),
            Spline::camera_track(
                Track::load(a, &format!("{prefix}{n}"))?
                    .controls()
                    .collect(),
            ),
        );
    }
    Ok(cameras)
}
/// Adds a model's clips to `into`.
pub(super) fn clips(
    a: &mut Assets,
    model: &str,
    names: &[&str],
    into: &mut Clips,
) -> Result<()> {
    let d = Definition::load(a, &format!("models/{model}.tik"))?;
    let rig = Skeleton::parse(&a.read(&format!("{}/{}", d.path, d.model))?)?;
    for n in names {
        let file = d
            .animations
            .get(*n)
            .with_context(|| format!("Missing chess clip {model}/{n}"))?;
        let anim = Animation::parse(&a.read(&format!("{}/{file}", d.path))?, rig.bones.len())?;
        into.insert(
            format!("{model}/{n}"),
            (
                anim.duration(),
                anim.frame_time,
                anim.distance * d.scale / anim.duration(),
            ),
        );
    }
    Ok(())
}
/// The clips every chess cast needs.
pub(super) fn piece_clips(a: &mut Assets, into: &mut Clips) -> Result<()> {
    for kind in Kind::ALL {
        clips(a, kind.model(), kind.clips(), into)?;
    }
    clips(a, "c_chess_red_rook", &["twitchc"], into)
}
/// The map's chess pieces. `place` sets what a level decides about each actor; it is told whether
/// the actor comes from a spawner.
pub(super) fn load<const BASE: usize>(
    map: &Bsp,
    place: impl Fn(&mut Actor<BASE>, bool),
) -> Result<Vec<Actor<BASE>>> {
    let mut result = Vec::new();
    for (id, e) in map.entities.iter().enumerate() {
        let flags = e
            .get("spawnflags")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        if !map.difficulty.allows(flags) {
            continue;
        }
        let class = e.get("classname").map(String::as_str).unwrap_or("");
        if !(class.starts_with("Characters_") || class == "func_spawn") {
            continue;
        }
        let model = e
            .get(if class == "func_spawn" {
                "modelname"
            } else {
                "model"
            })
            .map(|v| v.trim_start_matches("models/").trim_end_matches(".tik"))
            .unwrap_or("");
        let red = model.contains("_red_");
        let normalized = if red {
            model.into()
        } else {
            model.replace("c_chess_", "c_chess_red_")
        };
        let Some(kind) = Kind::from_model(&normalized) else {
            continue;
        };
        let name = e
            .get(if class == "func_spawn" {
                "spawntargetname"
            } else {
                "targetname"
            })
            .cloned()
            .unwrap_or_default();
        for instance in 0..if name == "red_pawn_bully" { 4 } else { 1 } {
            let pose = at(e);
            let mut actor = Actor {
                flight: None,
                pad: None,
                entity: id,
                instance,
                name: name.clone(),
                source: e.get("targetname").cloned().unwrap_or_default(),
                model: model.into(),
                white: !red,
                floor: 0.,
                damageable: true,
                counted: false,
                idle: 0.,
                unseen: 0.,
                foe: None,
                walk: None,
                piece: CombatPiece::new(
                    kind,
                    pose.translation,
                    pose.rotation.to_euler(EulerRot::ZYX).0,
                    e.get("scale").and_then(|s| s.parse().ok()).unwrap_or(1.),
                    BASE + id * 4 + instance,
                ),
            };
            place(&mut actor, class == "func_spawn");
            result.push(actor);
        }
    }
    Ok(result)
}
/// A level that owns a chess cast.
pub(super) trait Cast<const B: usize> {
    type Data: Timing;
    /// Whether a new walk starts its clip from the beginning.
    const WALK_RESTARTS_CLIP: bool;
    fn actors(&self) -> &[Actor<B>];
    fn parts(&mut self) -> (&mut [Actor<B>], &Self::Data);
    /// The map marker of this name.
    fn place(&self, name: &str) -> Transform;
    fn activate_entity(&mut self, id: usize, delay: f32) -> bool {
        let mut found = false;
        for a in self.parts().0 {
            if a.entity == id {
                found = true;
                if !a.piece.active
                    && a.piece.spawn_delay.is_none()
                    && a.piece.health > 0.
                    && a.instance == 0
                {
                    a.piece.spawn_delay = Some(delay.max(0.001));
                }
            }
        }
        found
    }
    fn spawn(&mut self, source: &str) {
        for a in self.parts().0 {
            if a.source == source
                && !a.piece.active
                && a.piece.spawn_delay.is_none()
                && a.piece.health > 0.
            {
                a.piece.spawn_delay = Some(0.1 + a.instance as f32 * 2.1);
            }
        }
    }
    fn show(&mut self, n: &str) {
        for a in self.parts().0 {
            if a.name == n {
                a.piece.active = true;
            }
        }
    }
    fn actor(&self, n: &str) -> Option<&Actor<B>> {
        self.actors().iter().find(|a| a.name == n)
    }
    fn actor_mut(&mut self, n: &str) -> Option<&mut Actor<B>> {
        self.parts().0.iter_mut().find(|a| a.name == n)
    }
    fn walk(&mut self, n: &str, points: &[&str], remove: bool, fight: bool) {
        let points = points.iter().map(|n| self.place(n).translation).collect();
        let restart = Self::WALK_RESTARTS_CLIP;
        if let Some(a) = self.actor_mut(n) {
            if restart {
                a.piece.time = 0.;
            }
            a.walk = Some(Walk {
                points,
                leg: 0,
                pause: 0.,
                remove,
                fight_after: fight,
            });
            a.piece.script_wait = true;
        }
    }
    fn warp_actor(&mut self, n: &str, point: &str) {
        let p = self.place(point);
        if let Some(a) = self.actor_mut(n) {
            a.piece.feet = p.translation;
            a.piece.yaw = p.rotation.to_euler(EulerRot::ZYX).0;
            a.walk = None;
        }
    }
    fn move_cast(&mut self, dt: f32) {
        let (actors, data) = self.parts();
        for a in actors {
            if a.walk.is_some() {
                if let Some(delay) = &mut a.piece.spawn_delay {
                    *delay = (*delay - dt).max(0.);
                    if *delay == 0. {
                        a.piece.active = true;
                        a.piece.spawn_delay = None;
                    }
                }
            }
            if !a.piece.active || a.piece.health <= 0. {
                continue;
            }
            let Some(w) = &mut a.walk else {
                continue;
            };
            a.piece.time += dt;
            if w.pause > 0. {
                w.pause = (w.pause - dt).max(0.);
                continue;
            }
            let delta = w.points[w.leg] - a.piece.feet;
            let speed = data
                .speed(a.piece.kind.model(), walk_clip(a.piece.kind))
                .max(1.);
            if delta.length() > 0.01 {
                a.piece.yaw = delta.y.atan2(delta.x);
            }
            a.piece.feet += delta.normalize_or_zero() * (speed * dt).min(delta.length());
            if a.piece.feet.distance(w.points[w.leg]) < 0.01 {
                w.leg += 1;
                if w.leg == w.points.len() {
                    a.piece.active = !w.remove;
                    a.piece.script_wait = !w.fight_after;
                    a.damageable |= w.fight_after;
                    a.walk = None;
                } else if a.name == "pawn_victim" {
                    w.pause = 3.;
                }
            }
        }
    }
    fn cast_targets(&self) -> Vec<Target> {
        self.actors()
            .iter()
            .filter(|a| a.piece.active && a.piece.health > 0. && a.damageable)
            .map(|a| a.piece.target(a.id()))
            .collect()
    }
    fn cast_hit(&mut self, mut h: Hit) -> Option<&'static str> {
        let a = self
            .parts()
            .0
            .iter_mut()
            .find(|a| a.id() == h.id && a.damageable)?;
        h.damage = h.damage.min((a.piece.health - a.floor).max(0.));
        a.piece.hit(h)
    }
    fn cast_loot(&self) -> Vec<crate::games::alice::loot::Source> {
        self.actors()
            .iter()
            .filter(|a| !a.white)
            .map(|a| crate::games::alice::loot::Source {
                id: a.id(),
                feet: a.piece.feet,
                grade: a.piece.kind.grade(),
                dead: a.piece.health == 0.,
            })
            .collect()
    }
    fn hostile_actor(&self, id: usize) -> bool {
        self.actors().iter().any(|a| a.id() == id && !a.white)
    }
    fn melee_actor(&self, id: usize) -> bool {
        self.actors()
            .iter()
            .any(|a| a.id() == id && a.piece.kind != Kind::Bishop)
    }
    /// Whether a saved cast is this map's cast.
    fn roster_matches(&self, saved: &[Actor<B>]) -> bool {
        saved.len() == self.actors().len()
            && saved.iter().zip(self.actors()).all(|(a, b)| {
                a.entity == b.entity
                    && a.instance == b.instance
                    && a.model == b.model
                    && a.name == b.name
                    && a.white == b.white
                    && a.floor == b.floor
                    && a.counted == b.counted
                    && a.piece.kind == b.piece.kind
            })
    }
}
/// One actor as the others see it at the start of a tick: name, side, standing, body, damageable.
pub(super) type Rival = (String, bool, bool, Target, bool);
pub(super) fn roster<const B: usize>(cast: &[Actor<B>]) -> Vec<Rival> {
    cast.iter()
        .map(|a| {
            (
                a.name.clone(),
                a.white,
                a.piece.active && a.piece.health > 0.,
                a.piece.target(a.id()),
                a.damageable,
            )
        })
        .collect()
}
/// One actor's share of a combat tick. Returns where it aimed.
pub(super) fn engage<const B: usize>(
    a: &mut Actor<B>,
    dt: f32,
    roster: &[Rival],
    c: &mut Combat<'_>,
    data: &impl Timing,
    hits: &mut Vec<Hit>,
    out: &mut Feedback,
) -> Vec3 {
        let forced = a
            .foe
            .as_ref()
            .and_then(|n| roster.iter().find(|r| &r.0 == n && r.2));
        let foe = forced.or_else(|| {
            roster
                .iter()
                .filter(|r| {
                    r.1 != a.white && r.2 && r.4 && r.3.center.distance(a.piece.feet) < 600.
                })
                .min_by(|x, y| {
                    x.3.center
                        .distance(a.piece.feet)
                        .total_cmp(&y.3.center.distance(a.piece.feet))
                })
        });
        // Explicit duels win over proximity. Otherwise red pieces may choose Alice.
        let foe = foe.filter(|f| {
            a.white
                || forced.is_some()
                || f.3.center.distance(a.piece.feet) < c.player.eye().distance(a.piece.feet)
        });
        a.piece.notarget = if foe.is_some() {
            false
        } else {
            c.notarget || a.white
        };
        a.piece.opponents.summon = if foe.is_none() && !a.white {
            c.summon
        } else {
            None
        };
        a.piece.threatened((c.threatens)(&a.piece.target(a.id())));
        let mut f = Feedback::default();
        a.piece.update(
            dt,
            c.world,
            foe.map_or(c.player.eye(), |f| f.3.center),
            data,
            &mut f,
        );
        if let Some(v) = foe {
            if f.damage > 0. {
                hits.push(Hit {
                    id: v.3.id,
                    damage: f.damage,
                    kind: DamageKind::Other,
                    knockback: Vec3::ZERO,
                });
            }
        } else if !a.white {
            out.damage += f.damage;
            out.impulse += f.impulse;
            out.summon_hits.extend(f.summon_hits);
        }
        out.sounds.extend(f.sounds);
        out.spatial_sounds.extend(f.spatial_sounds);
    foe.map_or(c.player.eye(), |f| f.3.center)
}
/// Draws the standing pieces and their beams; `pose` picks each one's clip.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_cast<const B: usize>(
    cast: &[Actor<B>],
    data: &impl Timing,
    actors: &mut BTreeMap<String, Puppet>,
    beams: &attack_fx::Art,
    atmo: &crate::environment::Atmosphere,
    camera: Vec3,
    bright: bool,
    pose: impl Fn(&Actor<B>) -> (&'static str, f32, bool),
) {
    for a in cast {
        if !a.piece.active {
            continue;
        }
        let scale = a.piece.visual_scale(data);
        if scale <= 0. {
            continue;
        }
        let puppet = actors.get_mut(&a.model).unwrap();
        puppet.atmosphere(atmo, camera);
        let (clip, time, looping) = pose(a);
        puppet.draw(
            clip,
            time,
            looping,
            Transform {
                translation: a.piece.feet,
                rotation: Quat::from_rotation_z(a.piece.yaw),
            },
            scale,
            bright,
        );
        if let Some(b) = &a.piece.beam {
            beams.lightning(b.from, b.to, camera, b.age, 500., true, atmo);
        }
    }
}
/// Writes every supported body position in the box to `path`, for planning routes.
pub(super) fn survey(
    a: &mut Assets,
    map: &str,
    x: std::ops::RangeInclusive<i32>,
    y: std::ops::RangeInclusive<i32>,
    z: std::ops::RangeInclusive<i32>,
    path: &str,
) -> Result<()> {
    use std::io::Write;
    let map = Bsp::parse(&a.read(map)?)?;
    let w = World::from_bsp(&map)?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(file, "x,y,z")?;
    let mut count = 0;
    for x in x.step_by(32) {
        for y in y.clone().step_by(32) {
            let mut heights = BTreeSet::new();
            for z in z.clone().step_by(64) {
                let p = vec3(x as f32, y as f32, z as f32 + 0.1);
                if !w.body_clear(p) {
                    continue;
                }
                let t = w.body_trace(p, p - Vec3::Z * 128.);
                if !t.start_solid && t.fraction < 1. && t.normal.z > 0.65 {
                    heights.insert(((p.z - 128. * t.fraction) * 32.).round() as i32);
                }
            }
            for z in heights {
                writeln!(file, "{x},{y},{}", z as f32 / 32.)?;
                count += 1;
            }
        }
    }
    println!("Survey: {count} supported body positions");
    Ok(())
}
/// Draws one view of the level and saves the third frame to `path`.
pub(super) async fn capture(
    scene: &mut crate::render::Scene,
    art: &mut dyn LevelArt,
    r: &dyn LevelController,
    age: f32,
    c: Camera,
    path: &str,
) -> Result<()> {
    for frame in 0..3 {
        clear_background(BLACK);
        let view = Camera3D {
            position: c.eye,
            target: c.target,
            up: c.up,
            fovy: 75_f32.to_radians(),
            z_near: 2.,
            z_far: 20000.,
            ..Default::default()
        };
        set_camera(&view);
        crate::render_fx::begin_view(&view, age, &scene.atmosphere, false);
        scene.draw(c.eye, age, false, false, &r.transforms());
        art.draw(r, &scene.atmosphere, c.eye, false);
        crate::render::depth_read_only(|| {
            scene.draw(c.eye, age, false, true, &r.transforms())
        });
        art.effects(r, c.eye, &scene.atmosphere);
        crate::render_fx::finish();
        set_default_camera();
        if frame == 2 {
            crate::render::save_capture(std::path::Path::new(path))?;
        }
        next_frame().await;
    }
    Ok(())
}
