//! Alice's skies: the maps whose sky her scripts and materials don't settle by themselves.
use crate::sky::Rules;
use macroquad::prelude::*;

pub const SKIES: Rules = Rules {
    marked_viewpoint: |map| (map == "keep").then_some("black_sky"),
    starts_in: |map| match map {
        "hedge1" | "hedge3" => Some("main"),
        "grounds1" => Some("WorldInit"),
        _ => None,
    },
    offset: |map| match map {
        "fortress1" => vec3(0., -64., 40.),
        "fortress2" => vec3(0., -40., 32.),
        _ => Vec3::ZERO,
    },
    rotation: |map| {
        if matches!(map, "fortress1" | "fortress2") {
            Quat::from_rotation_z(110_f32.to_radians()) * Quat::from_rotation_y(35_f32.to_radians())
        } else {
            Quat::IDENTITY
        }
    },
    opens: fortress_exterior,
    over_black: |map| map == "fortress1",
    camera: "skycamera01",
};

/// Remaster presentation: carry the existing vortex into Fortress 1's outer void.
/// Only large outer-shell faces in the playable exterior and airship staging
/// rooms qualify. Windows, props and the interior sky room remain opaque.
pub fn fortress_exterior(name: &str, model: usize, material: &str, min: Vec3, max: Vec3) -> bool {
    name == "fortress1"
        && model == 0
        && material == "textures/common/black"
        && min.y >= 1600.
        && (max.x <= 2752. || (min.x >= 3144. && max.x <= 6720. && min.z >= 200. && max.z <= 1528.))
        && (max - min).max_element() >= 1000.
}
