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

/// One drawn surface: its texture coordinates, triangles and shader stages.
struct Part {
    uvs: Vec<Vec2>,
    indices: Vec<u16>,
    stages: Vec<(Texture2D, Stage)>,
}

pub struct Shown {
    actor: Actor,
    parts: Vec<Part>,
    last: f64,
    time: f32,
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
        let rig = Rc::new(Rig::load(assets, &path).ok()??);
        let mut actor = Actor::new(rig.clone(), 1.);
        let mut parts = Vec::new();
        for &index in &rig.drawn {
            let surface = &rig.skeleton.surfaces[index];
            let skin = rig.skins.get(&surface.name).or_else(|| rig.skins.get("all")).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let spec = specs.get(&skin).or_else(|| specs.get(&format!("{}/{skin}", rig.dir)));
            let stages = match spec {
                Some(spec) => spec
                    .stages
                    .iter()
                    .filter(|st| st.blend != Blend::Invisible)
                    .filter_map(|st| Some((stage_image(assets, st)?, st.clone())))
                    .collect(),
                // A plain image named by the definition.
                None => {
                    let stage = Stage { images: vec![format!("{}/{skin}", rig.dir)], ..Default::default() };
                    let plain = Stage { images: vec![skin.clone()], ..Default::default() };
                    stage_image(assets, &plain).map(|t| (t, plain)).or_else(|| stage_image(assets, &stage).map(|t| (t, stage))).into_iter().collect()
                }
            };
            parts.push(Part { uvs: surface.vertices.iter().map(|v| v.uv).collect(), indices: surface.indices.clone(), stages });
            actor.live.push(Rc::new(RefCell::new(LiveSurface { positions: Vec::new(), min: Vec3::ZERO, max: Vec3::ZERO })));
        }
        let clip = if view.animation.is_empty() { "idle" } else { view.animation.as_str() };
        if !actor.play(assets, clip, true) {
            actor.rest(assets);
        }
        Some(Self { actor, parts, last: -1., time: 0. })
    }

    /// Draw into the screen rectangle (x, y, width, height), in window coordinates.
    pub fn draw(&mut self, view: &View, now: f64, (x, y, width, height): (f32, f32, f32, f32)) {
        let dt = if self.last < 0. { 0. } else { (now - self.last).clamp(0., 0.25) as f32 };
        self.last = now;
        self.time += dt;
        self.actor.advance(dt);
        self.actor.skin(None, dt, true);
        // The viewport is in the framebuffer's pixels, counted from the bottom.
        let (pixels_w, pixels_h) = macroquad::miniquad::window::screen_size();
        let (kx, ky) = (pixels_w / screen_width(), pixels_h / screen_height());
        let viewport = ((x * kx) as i32, (pixels_h - (y + height) * ky) as i32, (width * kx) as i32, (height * ky) as i32);
        if viewport.2 <= 0 || viewport.3 <= 0 {
            return;
        }
        let fovy = if view.fov.1 > 0. { view.fov.1 } else { 45. };
        set_camera(&Camera3D {
            position: Vec3::ZERO,
            target: Vec3::X,
            up: Vec3::Z,
            fovy: fovy.to_radians(),
            aspect: Some(width / height),
            viewport: Some(viewport),
            z_near: 1.,
            z_far: 65536.,
            ..Default::default()
        });
        crate::render::clear_view_depth();
        let [pitch, yaw, roll] = view.angles.to_array().map(f32::to_radians);
        let turn = Quat::from_rotation_z(yaw) * Quat::from_rotation_y(pitch) * Quat::from_rotation_x(roll);
        for (part, live) in self.parts.iter().zip(&self.actor.live) {
            let live = live.borrow();
            if live.positions.len() != part.uvs.len() || part.indices.is_empty() {
                continue;
            }
            let positions = live.positions.iter().map(|p| view.offset + view.rotate_offset + turn * *p).collect::<Vec<_>>();
            for (texture, stage) in &part.stages {
                let vertices = positions
                    .iter()
                    .zip(&part.uvs)
                    .map(|(p, uv)| Vertex {
                        position: *p,
                        uv: stage.view_uv(*uv, *p, (*p - view.offset).normalize_or_zero(), Vec3::ZERO, self.time),
                        color: [255; 4],
                        normal: Vec4::ZERO,
                    })
                    .collect();
                draw_mesh(&Mesh { vertices, indices: part.indices.clone(), texture: Some(texture.clone()) });
            }
        }
        set_default_camera();
    }
}
