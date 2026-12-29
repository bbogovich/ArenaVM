//! A TIKI model drawn inside a menu widget (`RenderModel`): the starfield turning behind the main
//! menus and the player on the controls screen.
use crate::arena::actors::{rig::Rig, Actor, LiveSurface};
use crate::assets::Assets;
use crate::materials::{Blend, Stage};
use crate::texture::MaterialSpec;
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// Where and how a widget shows its model, from its `rendermodel*` keys.
#[derive(Clone, Debug, Default)]
pub struct View {
    pub model: String,
    /// Where the model stands, in the widget camera's space (x ahead, y left, z up).
    pub offset: Vec3,
    /// Added to `offset`: the model turns about its own origin and is then raised by this. Assumed:
    /// the game's menus give "0 0 35" with an offset of z -85, which only centres a figure about
    /// 98 units tall in the view this way (as a turning point, a vertical value would do nothing).
    pub rotate_offset: Vec3,
    /// Pitch, yaw and roll, in degrees.
    pub angles: Vec3,
    pub animation: String,
    /// Horizontal and vertical field of view, in degrees.
    pub fov: (f32, f32),
}

/// The view when a widget gives none. The tricorder's routing pieces, which give none, are 100 units
/// wide and 86.6 ahead, so they fill their widgets at exactly 60 degrees (derived from the files).
const DEFAULT_FOV: f32 = 60.;

/// One drawn surface: its texture coordinates, triangles and shader stages.
struct Part {
    uvs: Vec<Vec2>,
    indices: Vec<u16>,
    stages: Vec<(Texture2D, Stage)>,
}

pub struct Shown {
    /// What moves it: a skeleton's clips, or a mesh file's own frames.
    shape: Shape,
    parts: Vec<Part>,
    last: f64,
    time: f32,
}

enum Shape {
    Skeletal(Box<Actor>),
    /// Each part's vertices frame by frame, and seconds a frame.
    Mesh(Vec<Vec<Vec<Vec3>>>, f32),
}

/// The middle of a standing figure's head: of the points within a head's height of the highest.
fn head_of(points: &[Vec3]) -> Option<Vec3> {
    let top = points.iter().map(|p| p.z).reduce(f32::max)?;
    let head = points.iter().filter(|p| p.z > top - 12.);
    let count = head.clone().count() as f32;
    let middle = head.copied().sum::<Vec3>() / count;
    Some(vec3(middle.x, middle.y, top - 7.))
}

/// A surface's stages with their images, from its shader or else the plain image it names.
pub(super) fn stages(assets: &mut Assets, specs: &BTreeMap<String, MaterialSpec>, dir: &str, skin: &str) -> Vec<(Texture2D, Stage)> {
    match specs.get(skin).or_else(|| specs.get(&format!("{dir}/{skin}"))) {
        Some(spec) => spec
            .stages
            .iter()
            .filter(|st| st.blend != Blend::Invisible)
            .filter_map(|st| Some((stage_image(assets, st)?, st.clone())))
            .collect(),
        // A plain image named by the definition.
        None => {
            let stage = Stage { images: vec![format!("{dir}/{skin}")], ..Default::default() };
            let plain = Stage { images: vec![skin.to_owned()], ..Default::default() };
            stage_image(assets, &plain).map(|t| (t, plain)).or_else(|| stage_image(assets, &stage).map(|t| (t, stage))).into_iter().collect()
        }
    }
}

/// A stage's image, tiling unless the stage clamps it. The page blends only by alpha, so an added image's brightness becomes that,
/// which looks the same over the dark backgrounds these models have.
fn stage_image(assets: &mut Assets, stage: &Stage) -> Option<Texture2D> {
    let name = stage.images.iter().find(|i| !i.starts_with('$'))?;
    let path = crate::texture::resolve(assets, name, &BTreeMap::new())?;
    let mut image = crate::texture::decode(assets, &path).ok()?;
    if matches!(stage.blend, Blend::Add | Blend::AlphaAdd | Blend::ColorAdd) {
        for px in image.pixels.chunks_exact_mut(4) {
            px[3] = px[0].max(px[1]).max(px[2]);
        }
    } else if stage.blend == Blend::Opaque && stage.alpha_test == 0 {
        // An opaque layer covers whatever its alpha channel holds.
        for px in image.pixels.chunks_exact_mut(4) {
            px[3] = 255;
        }
    }
    if !stage.clamp {
        return Some(crate::render::upload(image));
    }
    let texture = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
    texture.set_filter(FilterMode::Linear);
    Some(texture)
}

impl Shown {
    /// The model posed in its clip, or `None` if the definition can't be read.
    pub fn load(assets: &mut Assets, view: &View, specs: &BTreeMap<String, MaterialSpec>) -> Option<Self> {
        let path = view.model.trim_start_matches('/').replace('\\', "/").to_ascii_lowercase();
        let Some(rig) = Rig::load(assets, &path).ok()?.map(Rc::new) else { return Self::mesh(assets, &path, view, specs) };
        let mut actor = Actor::new(rig.clone(), 1.);
        let mut parts = Vec::new();
        for &index in &rig.drawn {
            let surface = &rig.skeleton.surfaces[index];
            let skin = rig.skins.get(&surface.name).or_else(|| rig.skins.get("all")).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let stages = stages(assets, specs, &rig.dir, &skin);
            parts.push(Part { uvs: surface.vertices.iter().map(|v| v.uv).collect(), indices: surface.indices.clone(), stages });
            actor.live.push(Rc::new(RefCell::new(LiveSurface { positions: Vec::new(), colors: Vec::new(), min: Vec3::ZERO, max: Vec3::ZERO })));
        }
        let clip = if view.animation.is_empty() { "idle" } else { view.animation.as_str() };
        if !actor.play(assets, clip, true) {
            actor.rest(assets);
        }
        Some(Self { shape: Shape::Skeletal(Box::new(actor)), parts, last: -1., time: 0. })
    }
    /// A definition whose clip is a mesh file, as the tricorder's routing pieces are.
    fn mesh(assets: &mut Assets, path: &str, view: &View, specs: &BTreeMap<String, MaterialSpec>) -> Option<Self> {
        let text = super::models::expand(assets, path).ok()?;
        let parsed = super::models::parse(&text).ok()?;
        let clip = if view.animation.is_empty() { "idle" } else { view.animation.as_str() };
        let (_, file) = parsed.animations.iter().find(|(name, _)| name == clip).or_else(|| parsed.animations.first())?.clone();
        let model = crate::tan::Model::parse(&super::models::read_any(assets, &parsed.path, &file).ok()?).ok()?;
        let (mut parts, mut frames) = (Vec::new(), Vec::new());
        for surface in model.surfaces {
            let skin = parsed.skins.get(&surface.name).or_else(|| parsed.skins.get("all")).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let stages = stages(assets, specs, &parsed.path, &skin);
            parts.push(Part { uvs: surface.uv, indices: surface.indices, stages });
            frames.push(surface.frames);
        }
        Some(Self { shape: Shape::Mesh(frames, model.frame_time), parts, last: -1., time: 0. })
    }

    /// Draw into the screen rectangle (x, y, width, height), in window coordinates.
    pub fn draw(&mut self, view: &View, now: f64, rect: (f32, f32, f32, f32)) {
        let [pitch, yaw, roll] = view.angles.to_array().map(f32::to_radians);
        let turn = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch) * Quat::from_rotation_x(roll);
        let fovy = if view.fov.1 > 0. { view.fov.1 } else { DEFAULT_FOV };
        self.draw_turned(now, rect, (fovy, rect.2 / rect.3), view.offset + view.rotate_offset, Mat3::from_quat(turn));
    }
    /// Its head alone, face on, filling the rectangle: what stands highest, seen from ahead of it.
    pub fn draw_head(&mut self, now: f64, rect: (f32, f32, f32, f32)) {
        let points = match &self.shape {
            Shape::Skeletal(actor) => actor.live.iter().flat_map(|part| part.borrow().positions.clone()).collect::<Vec<_>>(),
            Shape::Mesh(frames, _) => frames.iter().flat_map(|f| f.first().cloned().unwrap_or_default()).collect(),
        };
        let head = head_of(&points).unwrap_or(Vec3::ZERO);
        // So many units fill the height.
        const HEIGHT: f32 = 20.;
        const FOV: f32 = 30.;
        let distance = HEIGHT / (2. * (FOV.to_radians() / 2.).tan());
        let turn = Mat3::from_rotation_z(std::f32::consts::PI);
        self.draw_turned(now, rect, (FOV, rect.2 / rect.3), vec3(distance, 0., 0.) - turn * head, turn);
    }
    /// Draw it standing at `middle` before the camera, turned by `turn`, seen `fovy` degrees high and
    /// `aspect` times as wide.
    pub fn draw_turned(&mut self, now: f64, (x, y, width, height): (f32, f32, f32, f32), (fovy, aspect): (f32, f32), middle: Vec3, turn: Mat3) {
        let dt = if self.last < 0. { 0. } else { (now - self.last).clamp(0., 0.25) as f32 };
        self.last = now;
        self.time += dt;
        if let Shape::Skeletal(actor) = &mut self.shape {
            actor.advance(dt);
            actor.skin(None, dt, true);
        }
        // The viewport is in the framebuffer's pixels, counted from the bottom.
        let (pixels_w, pixels_h) = macroquad::miniquad::window::screen_size();
        let (kx, ky) = (pixels_w / screen_width(), pixels_h / screen_height());
        let viewport = ((x * kx) as i32, (pixels_h - (y + height) * ky) as i32, (width * kx) as i32, (height * ky) as i32);
        if viewport.2 <= 0 || viewport.3 <= 0 {
            return;
        }
        set_camera(&Camera3D {
            position: Vec3::ZERO,
            target: Vec3::X,
            up: Vec3::Z,
            fovy: fovy.to_radians(),
            aspect: Some(aspect),
            viewport: Some(viewport),
            z_near: 1.,
            z_far: 65536.,
            ..Default::default()
        });
        crate::render::clear_view_depth();
        for (index, part) in self.parts.iter().enumerate() {
            let shape = match &self.shape {
                Shape::Skeletal(actor) => actor.live[index].borrow().positions.clone(),
                Shape::Mesh(frames, seconds) => {
                    let frames = &frames[index];
                    frames[(self.time / seconds) as usize % frames.len().max(1)].clone()
                }
            };
            if shape.len() != part.uvs.len() || part.indices.is_empty() {
                continue;
            }
            let positions = shape.iter().map(|p| middle + turn * *p).collect::<Vec<_>>();
            for (texture, stage) in &part.stages {
                // A colour the shader gives the stage, as a lit routing pipe's.
                let tint = stage.constant_rgb.unwrap_or(Vec3::ONE).extend(stage.constant_alpha.unwrap_or(1.)).clamp(Vec4::ZERO, Vec4::ONE) * 255.;
                let colour = tint.to_array().map(|c| c as u8);
                let vertices = positions
                    .iter()
                    .zip(&part.uvs)
                    .map(|(p, uv)| Vertex {
                        position: *p,
                        uv: stage.view_uv(*uv, *p, (*p - middle).normalize_or_zero(), Vec3::ZERO, self.time),
                        color: colour,
                        normal: Vec4::ZERO,
                    })
                    .collect();
                draw_mesh(&Mesh { vertices, indices: part.indices.clone(), texture: Some(texture.clone()) });
            }
        }
        set_default_camera();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_head_is_the_top_of_the_figure() {
        let figure = [vec3(0., 30., 40.), vec3(2., -2., 96.), vec3(2., 2., 86.)];
        assert_eq!(head_of(&figure), Some(vec3(2., 0., 89.)));
        assert_eq!(head_of(&[]), None);
    }
}
