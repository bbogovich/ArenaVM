//! What a game does differently when its world is drawn. Each game declares it in `Profile::rules`;
//! `Drawing::NONE` is what a game that declares nothing gets.
use super::ReflectionActor;
use crate::{assets::Assets, bsp::Bsp, collision::World, environment::Atmosphere, texture::MaterialSpec};
use anyhow::Result;
use macroquad::prelude::*;
use std::collections::BTreeMap;

type Entity = BTreeMap<String, String>;

#[derive(Debug)]
pub struct Drawing {
    /// Brush models are stored about their entity's `origin`, not where they stand.
    pub brushes_about_origin: bool,
    /// A portal camera with nothing to aim at shows nothing, rather than looking along +X.
    pub portal_cameras_need_targets: bool,
    /// A view through a portal turns about the aperture's centre, not about its marker.
    pub portals_from_center: bool,
    /// Whether an aperture is a mirror, from the map's name, the brush's entity and the marker on it.
    pub mirror: Option<fn(&str, Option<&Entity>, Option<&Entity>) -> bool>,
    /// Someone seen only through one of a map's apertures.
    pub portal_figure: Option<LoadFigure>,
    /// A placed model's skin is under the model's own folder even when its name has a folder.
    pub folder_relative_skins: bool,
    /// A lightmap stage stays where the material puts it instead of lighting the layers under it.
    pub lightmap_in_order: bool,
    /// Animated props are never culled.
    pub animated_never_culled: bool,
    /// A surface whose shader moves its vertices is never culled, rather than by wider bounds.
    pub moving_never_culled: bool,
    /// A see-through placed model is sorted by its origin, not by the middle of each surface.
    pub placed_sorted_by_origin: bool,
    /// A material's `if` blocks are all drawn, whatever they ask of the renderer.
    pub every_material_block: bool,
    /// The sky backdrop is neither culled nor lit.
    pub bare_backdrop: bool,
    /// Sky rooms are drawn from the map alone, without what scripts move in them.
    pub bare_sky_rooms: bool,
    /// Sky rooms are painted: drawn at full brightness.
    pub painted_skies: bool,
    /// Which brush models a controller draws, by map and entity. Those not named are left out,
    /// apart from the world, doors and ropes. A game without this draws them all.
    pub draws_submodel: Option<fn(&str, &Entity) -> bool>,
    /// Vertex lighting is drawn as stored, without the doubling lightmaps get.
    pub vertex_light_as_stored: bool,
    /// Model transforms come in no particular order; otherwise they are sorted by id.
    pub unsorted_transforms: bool,
    /// Vertex-animated models get levels of detail as they load.
    pub model_detail: bool,
    /// A map with more fog volumes than the shader holds is an error, not cut to the largest.
    pub fog_volumes_must_fit: bool,
    /// The placed models of a map, in place of every entity that names one.
    pub placements: Option<fn(&mut Assets, &Bsp, &str) -> Result<crate::decorations::Catalog>>,
    pub emitters: Option<&'static crate::particles::Emitters>,
    /// What a map's sky does that its script and materials don't say.
    pub skies: Option<&'static crate::sky::Rules>,
    /// How the pieces of a map's sky move, by entity name.
    pub sky_motions: Option<fn(&mut Assets, &Bsp, &str) -> Result<BTreeMap<String, crate::sky::Motion>>>,
    /// The clip a skeletal prop with no "idle" one stands still in.
    pub still_clip: Option<&'static str>,
    /// The skin of a rope whose brush names none, or names one that is not in the data.
    pub rope_skin: Option<&'static str>,
}
impl Drawing {
    pub const NONE: Self = Self {
        brushes_about_origin: false,
        portal_cameras_need_targets: false,
        portals_from_center: false,
        mirror: None,
        portal_figure: None,
        folder_relative_skins: false,
        lightmap_in_order: false,
        animated_never_culled: false,
        moving_never_culled: false,
        placed_sorted_by_origin: false,
        every_material_block: false,
        bare_backdrop: false,
        bare_sky_rooms: false,
        painted_skies: false,
        draws_submodel: None,
        vertex_light_as_stored: false,
        unsorted_transforms: false,
        model_detail: false,
        fog_volumes_must_fit: false,
        placements: None,
        emitters: None,
        skies: None,
        still_clip: None,
        sky_motions: None,
        rope_skin: None,
    };
}

/// The aperture a figure may be loaded for.
pub struct Aperture<'a> {
    pub map_name: &'a str,
    /// The entity of the brush model it is part of.
    pub owner: Option<&'a Entity>,
    pub mirror: bool,
}
/// What a figure is drawn with, inside its aperture's view.
pub struct FigureView<'a> {
    pub atmosphere: &'a Atmosphere,
    pub eye: Vec3,
    pub time: f32,
    pub fullbright: bool,
    pub actor: Option<ReflectionActor>,
}
pub type Figure = Box<dyn FnMut(&FigureView)>;
pub type LoadFigure = fn(&mut Assets, &Bsp, &World, &BTreeMap<String, MaterialSpec>, &Aperture) -> Result<Option<Figure>>;
