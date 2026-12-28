//! Linked camera apertures, with an independent PVS and a clipped remote view.
//! Original brush transforms own visibility; no gameplay or saved cast is added.
use super::*;
use crate::bsp::vector;
use anyhow::ensure;
use macroquad::camera::Camera;

/// A visual actor visible only in the current map's planar mirror.
#[derive(Clone, Copy)]
pub struct ReflectionActor {
    pub pose: crate::skeletal::Transform, pub time: f32, pub alpha: f32,
}

pub(crate) struct Portal {
    pub(super) surface: usize,
    /// Where its `portal_surface` marker is, which is how a script's links know it.
    marker: Vec3,
    /// The place of the brush model it is part of.
    base: Vec3,
    pub(crate) model: usize,
    center: Vec3,
    normal: Vec3,
    destination: Vec3,
    forward: Vec3,
    mesh: Mesh,
    pub(crate) local: Vec<Vec3>,
    target: Option<RenderTarget>,
    material: Material,
    pub(crate) ready: bool,
    mirror: bool,
    pub(crate) figure: Option<Figure>,
    actor: Option<ReflectionActor>,
    extra: Vec<(usize, Vec3, Quat)>,
    hide: Vec<usize>,
}

fn frame(forward: Vec3) -> Quat {
    let right = forward.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
    let up = right.cross(forward).normalize();
    Quat::from_mat3(&Mat3::from_cols(right, forward, up))
}

/// Replace the near plane by the destination aperture. This prevents the back
/// of the remote room from covering the view when the virtual eye is outside it.
fn clipped_projection(projection: Mat4, view: Mat4, plane: Vec4) -> Mat4 {
    let plane = view.inverse().transpose() * plane;
    let inverse = projection.inverse();
    // Choose the far corner in clip space. A mirror reverses the projection's
    // horizontal axis, so view-space signs select the opposite corner and can
    // invert the clipping volume at grazing angles.
    let clip_plane = inverse.transpose() * plane;
    let corner = inverse * vec4(clip_plane.x.signum(), clip_plane.y.signum(), 1., 1.);
    let scale = 2. / plane.dot(corner);
    let clip = plane * scale;
    let mut p = projection;
    p.x_axis.z = clip.x - p.x_axis.w;
    p.y_axis.z = clip.y - p.y_axis.w;
    p.z_axis.z = clip.z - p.z_axis.w;
    p.w_axis.z = clip.w - p.w_axis.w;
    p
}
struct View {
    matrix: Mat4,
    target: RenderTarget,
}
impl Camera for View {
    fn matrix(&self) -> Mat4 {
        self.matrix
    }
    fn depth_enabled(&self) -> bool {
        true
    }
    fn render_pass(&self) -> Option<RenderPass> {
        Some(self.target.render_pass.clone())
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

pub(super) fn load(
    assets: &mut Assets,
    name: &str,
    map: &Bsp,
    world: &World,
    specs: &BTreeMap<String, texture::MaterialSpec>,
) -> Result<Vec<Portal>> {
    let drawing = crate::games::active().rules.drawing;
    let mut portals = Vec::new();
    for (model, m) in map.models.iter().enumerate() {
        let owner = map
            .entities
            .iter()
            .find(|e| e.get("model").is_some_and(|s| s == &format!("*{model}")));
        // Brush models are stored where they stand unless the game stores them about their origin.
        let base = owner
            .filter(|_| drawing.brushes_about_origin)
            .and_then(|e| e.get("origin"))
            .and_then(|s| vector(s))
            .unwrap_or(Vec3::ZERO);
        for surface in m.surfaces.clone() {
            let s = &map.surfaces[surface];
            if !specs
                .get(&map.shaders[s.shader].name.to_lowercase())
                .is_some_and(|s| s.camera_portal)
            {
                continue;
            }
            let (vertices, indices) = map.triangulate(s);
            if vertices.is_empty() || indices.is_empty() {
                continue;
            }
            let center = vertices.iter().map(|v| v.position).sum::<Vec3>() / vertices.len() as f32;
            let normal = vertices[0].normal.normalize_or_zero();
            let marker = map
                .entities
                .iter()
                .filter(|e| e.get("classname").is_some_and(|s| s == "portal_surface"))
                .filter_map(|e| Some((e, vector(e.get("origin")?)?.distance(center + base))))
                .filter(|(_, d)| *d < 64.)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|p| p.0);
            let mirror = drawing.mirror.is_some_and(|f| f(name, owner, marker));
            let (destination, forward) = if mirror { (Vec3::ZERO, normal) } else {
            let Some(link) = marker.and_then(|e| e.get("target")) else {
                continue;
            };
            let Some(camera) = map.entities.iter().find(|e| {
                e.get("classname").is_some_and(|s| s == "portal_camera")
                    && e.get("targetname") == Some(link)
            }) else {
                continue;
            };
            let Some(destination) = camera.get("origin").and_then(|s| vector(s)) else {
                continue;
            };
            let aim = map
                .entities
                .iter()
                .find(|e| {
                    e.get("targetname")
                        .is_some_and(|s| Some(s) == camera.get("target"))
                })
                .and_then(|e| e.get("origin"))
                .and_then(|s| vector(s));
            let forward = match aim {
                Some(aim) => (aim - destination).normalize_or_zero(),
                // A camera can be aimed by its angles alone. What it is linked to while
                // playing replaces this (`link_camera_portals`).
                None if !drawing.portal_cameras_need_targets => Vec3::X,
                None => continue,
            };
            (destination, forward) };
            if normal.length_squared() < 0.9 || forward.length_squared() < 0.9 {
                continue;
            }
            let material = load_material(
                ShaderSource::Glsl {
                    vertex: VERTEX,
                    fragment: FRAGMENT,
                },
                MaterialParams {
                    pipeline_params: PipelineParams {
                        depth_test: Comparison::LessOrEqual,
                        depth_write: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )?;
            let figure = match drawing.portal_figure {
                Some(load) => load(assets, map, world, specs, &Aperture { map_name: name, owner, mirror })?,
                None => None,
            };
            portals.push(Portal {
                actor: None,
                surface,
                marker: marker.and_then(|e| vector(e.get("origin")?)).unwrap_or(center + base),
                base,
                model,
                center,
                normal,
                destination,
                forward,
                local: vertices.iter().map(|v| v.position).collect(),
                mesh: Mesh {
                    vertices: vertices
                        .iter()
                        .map(|v| {
                            Vertex::new(v.position.x, v.position.y, v.position.z, 0., 0., WHITE)
                        })
                        .collect(),
                    indices,
                    texture: None,
                },
                target: None,
                material,
                ready: false,
                figure, mirror, extra: vec![], hide: vec![],
            });
        }
    }
    Ok(portals)
}

impl Portal {
    fn transform(&self, transforms: &[(usize, Vec3, Quat)]) -> Option<(Vec3, Quat)> {
        if self.model == 0 {
            Some((Vec3::ZERO, Quat::IDENTITY))
        } else {
            transforms
                .iter()
                .find(|t| t.0 == self.model)
                .map(|t| (t.1, t.2))
        }
    }
    fn visible(&self, camera: &Camera3D, origin: Vec3, rotation: Quat) -> bool {
        let center = origin + rotation * self.center;
        if (camera.position - center).dot(rotation * self.normal) <= 0.5 {
            return false;
        }
        let matrix = camera.matrix();
        let points: Vec<_> = self
            .local
            .iter()
            .map(|p| matrix * (origin + rotation * *p).extend(1.))
            .collect();
        !(0..3).any(|axis| {
            points.iter().all(|p| p[axis] < -p.w) || points.iter().all(|p| p[axis] > p.w)
        })
    }
    pub(super) fn draw(&mut self, camera: Vec3, transforms: &[(usize, Vec3, Quat)]) {
        if !self.ready {
            return;
        }
        let Some((origin, rotation)) = self.transform(transforms) else {
            return;
        };
        if (camera - origin - rotation * self.center).dot(rotation * self.normal) <= 0. {
            return;
        }
        for (v, p) in self.mesh.vertices.iter_mut().zip(&self.local) {
            v.position = origin + rotation * *p;
        }
        self.mesh.texture = self.target.as_ref().map(|t| t.texture.clone());
        gl_use_material(&self.material);
        draw_mesh(&self.mesh);
        gl_use_default_material();
    }
}

impl Scene {
    pub(crate) fn check_reflection_culled(&self) -> Result<()> {
        ensure!(self.camera_portals.iter().all(|p| !p.mirror || !p.ready),
            "Hidden mirror still prepared a reflection");
        println!("PASS hidden mirror skipped");
        Ok(())
    }
    pub(crate) fn check_reflection_pixels(&self) -> Result<()> {
        unsafe { get_internal_gl().flush(); }
        let mirrors: Vec<_> = self.camera_portals.iter().filter(|p| p.mirror && p.ready).collect();
        ensure!(!mirrors.is_empty(), "Visible mirror was not prepared");
        for p in mirrors {
            let frame = p.target.as_ref().unwrap().texture.get_texture_data();
            let lit = frame.bytes.chunks_exact(4).filter(|p| p[..3].iter().any(|&v| v > 8)).count();
            ensure!(lit > 3000, "Reflected room disappeared: {lit} lit pixels");
            println!("PASS mirror reflected room: {lit} lit pixels");
        }
        Ok(())
    }
    pub fn set_reflection_actor(&mut self, actor: Option<ReflectionActor>) {
        for p in &mut self.camera_portals { p.actor = actor; }
    }
    pub fn set_reflection(&mut self, extra: Vec<(usize, Vec3, Quat)>, hide: Vec<usize>) {
        for portal in self.camera_portals.iter_mut().filter(|p| p.mirror) { portal.extra=extra.clone(); portal.hide=hide.clone(); }
    }
    /// Point the apertures at the cameras a script has linked them to: each marker's place, with
    /// where its camera is and the way it looks.
    pub fn link_camera_portals(&mut self, links: &[(Vec3, Vec3, Vec3)]) {
        for (marker, at, forward) in links {
            for portal in self.camera_portals.iter_mut().filter(|p| !p.mirror && p.marker.distance_squared(*marker) < 1.) {
                (portal.destination, portal.forward) = (*at, *forward);
            }
        }
    }
    /// Prepare visible, one-level portal views before beginning the main frame's
    /// transparency queue. No main-view sky, lights or camera state is inherited.
    pub fn prepare_camera_portals(
        &mut self,
        camera: &Camera3D,
        time: f32,
        fullbright: bool,
        transforms: &[(usize, Vec3, Quat)],
    ) {
        if self.camera_portals.is_empty() {
            return;
        }
        let cluster = self.map.visibility.cluster(camera.position, &self.map.planes);
        let faces = self.map.visibility.faces(cluster);
        let mut portals = std::mem::take(&mut self.camera_portals);
        for portal in &mut portals {
            portal.ready = false;
            // Only stationary world apertures have reliable leaf membership.
            // Moving mirrors keep their transformed visibility checks; absent
            // PVS data and viewpoints outside the map deliberately fail open.
            if portal.model == 0 && faces.as_ref().is_some_and(|f| !f[portal.surface]) {
                continue;
            }
            let Some((origin, rotation)) = portal.transform(transforms) else {
                continue;
            };
            if !portal.visible(camera, origin, rotation) {
                continue;
            }
            let aspect = camera.aspect.unwrap_or(screen_width() / screen_height());
            let width = screen_width().min(1024.) as u32;
            let height = (width as f32 / aspect).round().max(1.) as u32;
            if portal.target.as_ref().is_none_or(|t| {
                t.texture.width() as u32 != width || t.texture.height() as u32 != height
            }) {
                let target = render_target_ex(
                    width,
                    height,
                    RenderTargetParams {
                        depth: true,
                        ..Default::default()
                    },
                );
                target.texture.set_filter(FilterMode::Linear);
                portal.target = Some(target);
            }
            // A camera stands where the marker does, put onto the surface, unless the game
            // turns its views about the aperture's centre.
            let pivot = if portal.mirror || crate::games::active().rules.drawing.portals_from_center {
                portal.center
            } else {
                portal.marker - portal.base - portal.normal * (portal.marker - portal.base - portal.center).dot(portal.normal)
            };
            let source = origin + rotation * pivot;
            let (eye, direction, up, plane, pvs) = if portal.mirror {
                let normal = rotation * portal.normal;
                let reflect = |v: Vec3| v - 2. * normal * v.dot(normal);
                (source + reflect(camera.position-source), reflect(camera.target-camera.position), reflect(camera.up), normal.extend(-normal.dot(source)), source+normal*2.)
            } else {
                let mapping=frame(portal.forward)*(rotation*frame(-portal.normal)).inverse();
                (portal.destination+mapping*(camera.position-source),mapping*(camera.target-camera.position),mapping*camera.up,portal.forward.extend(-portal.forward.dot(portal.destination)),portal.destination+portal.forward)
            };
            let view=Mat4::look_at_rh(eye,eye+direction,up);
            let mut projection=Mat4::perspective_rh_gl(camera.fovy,aspect,0.1,camera.z_far);
            if portal.mirror { projection.x_axis.x = -projection.x_axis.x; }
            let view = View {
                matrix: clipped_projection(projection, view, plane) * view,
                target: portal.target.as_ref().unwrap().clone(),
            };
            set_camera(&view);
            clear_background(BLACK);
            let atmosphere = Atmosphere::default();
            crate::lighting::select(Vec::new(), eye, &self.world);
            crate::render_fx::begin(eye, direction, time, &atmosphere, fullbright);
            crate::render_fx::set_projection(view.matrix);
            self.bind_atlas();
            for m in &self.bound_materials {
                atmosphere.apply(m, eye);
                m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
                m.set_uniform("SkyFade", 0_f32);
            }
            let cluster = self
                .map
                .visibility
                .cluster(pvs, &self.map.planes);
            let mut context = DrawContext {
                fade: 1.,
                enabled: self.optimize,
                required_pvs: true,
                faces: self.map.visibility.faces(cluster),
                cluster,
                visibility: &self.map.visibility,
                stats: DrawStats::default(),
            };
            let reflected:Vec<_> = transforms.iter().filter(|t| !portal.mirror || !portal.hide.contains(&t.0)).cloned().chain(portal.extra.iter().cloned()).collect();
            for b in self.batches.iter_mut().filter(|b| !b.sky && !b.overlay) {
                let t = b.model.and_then(|model| if portal.mirror { reflected.iter().find(|t| t.0 == model) } else { find_transform(&reflected, model) });
                if b.model.is_some() && t.is_none() {
                    continue;
                }
                draw_batch(
                    b,
                    &self.materials,
                    eye,
                    time,
                    t,
                    Vec3::ZERO,
                    false,
                    &mut context,
                );
            }
            if let Some(figure) = &mut portal.figure {
                figure(&FigureView { atmosphere: &atmosphere, eye, time, fullbright, actor: portal.actor });
            }
            crate::render_fx::finish();
            gl_use_default_material();
            set_camera(camera);
            portal.ready = true;
        }
        self.camera_portals = portals;
    }
}

const VERTEX: &str = r#"#version 100
attribute vec3 position;
uniform mat4 Model;
uniform mat4 Projection;
varying highp vec4 screenPosition;
void main() { gl_Position=Projection*Model*vec4(position,1.0); screenPosition=gl_Position; }
"#;
const FRAGMENT: &str = r#"#version 100
precision mediump float;
uniform sampler2D Texture;
varying highp vec4 screenPosition;
void main() { gl_FragColor=vec4(texture2D(Texture,screenPosition.xy/screenPosition.w*0.5+0.5).rgb,1.0); }
"#;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirror_flip_preserves_clipping_at_oblique_angles() {
        let flip = Mat4::from_scale(vec3(-1., 1., 1.));
        for aspect in [4. / 3., 16. / 9., 21. / 9.] {
            let projection = Mat4::perspective_rh_gl(75_f32.to_radians(), aspect, 0.1, 20000.);
            for degrees in [-110_f32, -70., -30., 0., 30., 70., 110.] {
                let angle = degrees.to_radians();
                let eye = vec3(0., -34., 390.);
                let direction = vec3(angle.sin(), angle.cos(), -0.03).normalize();
                let view = Mat4::look_at_rh(eye, eye + direction, Vec3::Z);
                let plane = Vec3::Y.extend(0.);
                let ordinary = clipped_projection(projection, view, plane);
                let reflected = clipped_projection(flip * projection, view, plane);
                let difference = (reflected - flip * ordinary).to_cols_array();
                assert!(difference.iter().all(|v| v.abs() < 0.001),
                    "Mirroring changed the clipping volume at {degrees} degrees, aspect {aspect}");
                // The aperture still forms the near plane on both projections.
                let point = vec3(80., 0., 380.).extend(1.);
                let clipped = reflected * view * point;
                assert!((clipped.z + clipped.w).abs() < 0.001);
            }
        }
    }
    #[test]
    fn oblique_plane_clips_remote_back_wall_and_keeps_room() {
        let eye = vec3(40., -400., 24.);
        let view = Mat4::look_at_rh(eye, Vec3::ZERO, Vec3::Z);
        let projection = Mat4::perspective_rh_gl(1.2, 1.5, 0.1, 30000.);
        let matrix = clipped_projection(projection, view, Vec3::Y.extend(0.)) * view;
        for (p, visible) in [(vec3(0., -20., 0.), false), (vec3(0., 20., 0.), true)] {
            let clip = matrix * p.extend(1.);
            assert_eq!(clip.z >= -clip.w, visible);
        }
    }
}
