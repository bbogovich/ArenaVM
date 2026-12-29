//! World batches, animated material layers and inline door models.
use crate::{assets::Assets, bsp::Bsp, collision::World, environment::Atmosphere, materials::{Blend, Stage}, texture};
use anyhow::{Context, Result};
use macroquad::{
    miniquad::{
        BlendFactor, BlendState, BlendValue, Comparison, Equation, PipelineParams, ShaderSource,
    },
    prelude::*,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::{Rc, Weak},
};

mod sky_box;
mod parts;
pub use parts::Drawn;
mod camera_portal;
pub use camera_portal::ReflectionActor;
mod drawing;
pub use drawing::*;
mod load;
mod surfaces;
use surfaces::*;
mod frame;
use frame::find_transform;
mod batch_draw;
pub(crate) use batch_draw::axial_billboard;
use batch_draw::{draw_batch, transform_bounds};
mod effects;
mod live;
mod pipelines;
use pipelines::blend;
pub(crate) use pipelines::{blend_index, upload, world_material, BLEND_COUNT};
pub use pipelines::{clear_view_depth, depth_pipeline, depth_read_only};
mod checks;
pub use checks::{check_depth, check_layers};
pub(crate) use checks::save_capture;
#[cfg(test)]
mod billboard_tests;

pub(crate) struct Layer {
    spec: Stage,
    pub(crate) textures: Vec<Texture2D>,
    material: usize,
    lit: bool,
}
impl Layer {
    fn share(&self) -> Self {
        Self { spec: self.spec.clone(), textures: self.textures.clone(), material: self.material, lit: self.lit }
    }
}
pub(crate) struct Batch {
    /// The sky box seen through it, under its own layers.
    sky_box: Option<[Texture2D; 6]>,
    /// The surface it draws, for matching it to a clip's frames.
    name: String,
    /// Drawn over everything else, as hands holding a weapon are.
    overlay: bool,
    normals_ready: bool,
    /// A character's surface: vertices and bounds come from the actor layer, in its own space.
    live: Option<crate::arena::actors::LiveHandle>,
    pub(crate) face_side: crate::materials::FaceSide,
    motion: Option<crate::sky::Motion>,
    full_indices: Vec<u16>,
    parts: Vec<Part>,
    bounds: (Vec3, Vec3),
    detail: Vec<crate::model_detail::Level>,
    animation: Option<crate::decorations::Frames>,
    mesh: Mesh,
    base: Vec<Vertex>,
    normals: Vec<Vec3>,
    pub(crate) deforms: Vec<crate::materials::Deform>,
    sky: bool,
    portal: bool,
    pub(crate) layers: Vec<Layer>,
    pub(crate) center: Vec3,
    model: Option<usize>,
}
pub struct Scene {
    pub(crate) camera_portals: Vec<camera_portal::Portal>,
    rope_shapes: Vec<crate::rope::Strand>,
    pub optimize: bool,
    pub stats: DrawStats,
    pub map: Bsp,
    pub world: World,
    pub atmosphere: Atmosphere,
    pub(crate) batches: Vec<Batch>,
    pub(crate) decoration_start: usize,
    materials: Vec<Rc<Material>>,
    bound_materials: Vec<Rc<Material>>,
    atlas: Texture2D,
    atlas_grid: Vec2,
    /// How bright each of the map's light groups is drawn now.
    group_levels: Vec<f32>,
    /// The batch and first vertex of each surface in `LightGroups::vertices` that is drawn.
    group_vertices: Vec<(usize, usize, usize)>,
    pub missing: Vec<String>,
    pub triangles: usize,
    pub(crate) sky_origin: Option<Vec3>,
    /// The renderer id of the sky camera's own entity, left out of the sky view.
    sky_marker: Option<usize>,
    sky_rotation: Quat,
    sky_motion: Option<crate::sky::Motion>,
    pub(crate) sky_props: Vec<Batch>,
    sky_backdrop: Option<Texture2D>,
    bank: Option<Bank>,
    /// Definitions of placed models scripts can reach, for playing their clips.
    clip_models: BTreeMap<usize, String>,
    /// Models part way through fading, sorted by id, with their opacity. Only `arena` sets it.
    pub fades: Vec<(usize, f32)>,
    /// Transporter beams to draw over characters: renderer id, where it stands, shader, strength.
    pub beams: Vec<(usize, Vec3, Quat, String, f32)>,
    /// The layers of each beam shader, once loaded.
    beam_layers: BTreeMap<String, Option<Vec<Layer>>>,
    /// The layers of each weapon effect's shader, once loaded.
    effect_layers: BTreeMap<String, Option<Vec<Layer>>>,
}
/// What it takes to dress something new during play.
struct Bank {
    specs: BTreeMap<String, texture::MaterialSpec>,
    cache: BTreeMap<String, Texture2D>,
    fallback: Texture2D,
    white: Texture2D,
}
#[derive(Default, Clone, Copy, serde::Serialize)]
pub struct DrawStats {
    pub batches: usize,
    pub culled: usize,
    pub triangles: usize,
    pub detail_saved: usize,
    /// Draw calls made, counting each pass handed to the effects renderer.
    pub draws: usize,
    /// The BSP cluster the view is in; none when the map has no visibility data or the eye is
    /// outside the world, and then nothing is culled by visibility.
    pub cluster: Option<usize>,
}
struct Part {
    face: usize,
    indices: std::ops::Range<usize>,
    min: Vec3,
    max: Vec3,
}
struct DrawContext<'a> {
    enabled: bool,
    required_pvs: bool,
    faces: Option<Vec<bool>>,
    cluster: Option<usize>,
    visibility: &'a crate::visibility::Visibility,
    stats: DrawStats,
    /// Below 1, the batch is an entity fading in or out, blended by this much.
    fade: f32,
}
