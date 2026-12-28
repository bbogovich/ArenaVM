//! How Alice's maps differ from the other games' when drawn.
use crate::render::{Aperture, Drawing, Figure, FigureView};
use crate::skeletal::{Animation, Definition, Skeleton, Transform};
use crate::{assets::Assets, bsp::{vector, Bsp}, collision::World, games::alice::weapons::Prop, texture};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use std::collections::BTreeMap;

type Entity = BTreeMap<String, String>;

pub const DRAWING: Drawing = Drawing {
    brushes_about_origin: true,
    portal_cameras_need_targets: true,
    // The centre is what Alice's levels were checked with.
    portals_from_center: true,
    mirror: Some(mirror),
    portal_figure: Some(portal_figure),
    folder_relative_skins: true,
    lightmap_in_order: true,
    animated_never_culled: true,
    moving_never_culled: true,
    placed_sorted_by_origin: true,
    every_material_block: true,
    bare_backdrop: true,
    bare_sky_rooms: true,
    painted_skies: true,
    draws_submodel: Some(super::draws_submodel),
    vertex_light_as_stored: true,
    unsorted_transforms: true,
    model_detail: true,
    fog_volumes_must_fit: true,
    placements: Some(super::map_props::load),
    emitter_opacity: Some(emitter_opacity),
    sky_motions: Some(super::sky_sequence::motions),
    rope_skin: Some("models/vine/skin01.tga"),
};

fn mirror(map: &str, owner: Option<&Entity>, marker: Option<&Entity>) -> bool {
    (map == "keep" && owner.and_then(|e| e.get("targetname")).is_some_and(|n| n == "mirror"))
        || (map == "hatter1" && marker.is_some_and(|e| !e.contains_key("target")))
}

/// The original 200+100/s additive altar plume saturates this renderer's LDR target. Keep the
/// weapon readable without reducing the authored motion, colours or other emitters.
fn emitter_opacity(model: &str) -> f32 {
    if super::inventory::WEAPONS.iter().any(|(id, _)| model == format!("altar_{id}.tik")) {
        0.12
    } else {
        1.
    }
}

/// The pupil who walks past the school's window, and the Cat in the Hatter's mirror.
fn portal_figure(
    assets: &mut Assets,
    map: &Bsp,
    world: &World,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    aperture: &Aperture,
) -> Result<Option<Figure>> {
    let window = aperture.owner.and_then(|e| e.get("targetname")).is_some_and(|s| s == "window_portal");
    if aperture.map_name == "fortress1" && window {
        let mut pupil = Pupil::load(assets, map, world, specs)?;
        return Ok(Some(Box::new(move |view: &FigureView| {
            pupil.art.draw_frame(pupil.pose(view.time), pupil.scale, view.fullbright, view.time, true);
        })));
    }
    if aperture.map_name == "hatter1" && aperture.mirror {
        let mut cat = super::npc::Puppet::load(assets, "c_cheshire", &["sit_talk1"], specs)?;
        return Ok(Some(Box::new(move |view: &FigureView| {
            if let Some(actor) = view.actor {
                cat.atmosphere(view.atmosphere, view.eye);
                cat.draw_dissolving("sit_talk1", actor.time, true, actor.pose, 1., view.fullbright, 1. - actor.alpha);
            }
        })));
    }
    Ok(None)
}

struct Pupil {
    art: Prop,
    path: Vec<Vec3>,
    speed: f32,
    scale: f32,
}
impl Pupil {
    fn load(
        assets: &mut Assets,
        map: &Bsp,
        world: &World,
        specs: &BTreeMap<String, texture::MaterialSpec>,
    ) -> Result<Self> {
        let actor = map
            .entities
            .iter()
            .find(|e| {
                e.get("classname")
                    .is_some_and(|s| s == "Characters_InsaneChild_Muzzle")
                    && e.get("target").is_some_and(|s| s == "t171")
            })
            .context("Missing school portal pupil")?;
        let mut path = Vec::new();
        let first = actor["target"].as_str();
        let mut name = first;
        loop {
            ensure!(path.len() < 16, "Portal pupil path does not close");
            let node = map
                .entities
                .iter()
                .find(|e| e.get("targetname").is_some_and(|s| s == name))
                .context("Missing portal pupil waypoint")?;
            let point = node
                .get("origin")
                .and_then(|s| vector(s))
                .context("Invalid pupil waypoint")?;
            path.push(
                world
                    .actor_footing(
                        point + Vec3::Z * 8.,
                        Vec3::Z * 30.,
                        vec3(16., 16., 30.),
                        64.,
                    )
                    .context("Portal pupil has no floor")?,
            );
            name = node.get("target").context("Broken portal pupil path")?;
            if name == first {
                break;
            }
        }
        let model = "c_insanechild_muzzle";
        let def = Definition::load(assets, &format!("models/{model}.tik"))?;
        let bones = Skeleton::parse(&assets.read(&format!("{}/{}", def.path, def.model))?)?
            .bones
            .len();
        let clip = Animation::parse(
            &assets.read(&format!("{}/{}", def.path, def.animations["walk"]))?,
            bones,
        )?;
        let scale = actor
            .get("scale")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.);
        Ok(Self {
            art: Prop::load_animation(assets, model, "walk", specs)?,
            path,
            speed: clip.distance * def.scale * scale / clip.duration(),
            scale,
        })
    }
    fn pose(&self, time: f32) -> Transform {
        let segments = self
            .path
            .iter()
            .copied()
            .zip(self.path.iter().copied().cycle().skip(1))
            .map(|(a, b)| (a, b, a.distance(b)))
            .collect::<Vec<_>>();
        let total: f32 = segments.iter().map(|s| s.2).sum();
        let mut distance = (time.max(0.) * self.speed).rem_euclid(total.max(0.001));
        for (a, b, length) in segments {
            if distance <= length {
                let direction = b - a;
                return Transform {
                    translation: a.lerp(b, distance / length.max(0.001)),
                    rotation: Quat::from_rotation_z(direction.y.atan2(direction.x)),
                };
            }
            distance -= length;
        }
        Transform {
            translation: self.path[0],
            rotation: Quat::IDENTITY,
        }
    }
}
