//! Drawing models made of rigid parts (`crate::parts`): those a map has standing, and those made
//! and moved in play.
use super::*;
use crate::{
    arena::{actors::{LiveHandle, LiveSurface}, script::world::PLACED_BASE},
    light_grid::{Light, LightGrid},
    parts::{Assembly, Placed, Pose, Shape, Surface},
    skeletal::Transform,
};

/// An assembly drawn in play: give it to `pose` whenever the assembly has moved.
pub struct Drawn {
    /// The part and surface each handle is for.
    handles: Vec<(usize, usize, LiveHandle)>,
}
impl Drawn {
    /// Take on the assembly's poses, in the light of where it stands: `turned` is how its entity is
    /// turned, for the side the light comes from. The assembly must have the parts it was added with.
    pub fn pose(&self, assembly: &Assembly, turned: Quat, light: &Light) {
        let places = assembly.places();
        let shapes = assembly.parts.iter().map(|p| if p.shown { p.model.shapes(p.pose) } else { Vec::new() }).collect::<Vec<_>>();
        for (part, surface, handle) in &self.handles {
            let mut live = handle.borrow_mut();
            live.positions.clear();
            live.colors.clear();
            let (Some(Some(at)), Some(shape)) = (places.get(*part), shapes.get(*part).and_then(|s| s.get(*surface))) else { continue };
            let scale = assembly.parts[*part].scale;
            live.positions.extend(shape.positions.iter().map(|p| at.point(*p * scale)));
            live.colors.extend(shape.normals.iter().map(|n| doubled(light.shade(turned * at.rotation * *n))));
            (live.min, live.max) = around(live.positions.iter().copied());
        }
    }
}

fn around(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(lo, hi), p| (lo.min(p), hi.max(p)))
}
fn spec_of<'a>(specs: &'a BTreeMap<String, texture::MaterialSpec>, name: &str) -> Option<&'a texture::MaterialSpec> {
    specs.get(name).or_else(|| specs.get(name.rsplit_once('.').map_or(name, |(s, _)| s)))
}
fn batch(surface: &Surface, vertices: Vec<Vertex>, normals: Vec<Vec3>, spec: Option<&texture::MaterialSpec>, layers: Vec<Layer>) -> Batch {
    let bounds = around(vertices.iter().map(|v| v.position));
    Batch {
        sky_box: None,
        live: None,
        name: surface.name.clone(),
        overlay: false,
        normals_ready: true,
        face_side: shown_side(spec, false),
        motion: None,
        full_indices: surface.indices.clone(),
        parts: Vec::new(),
        bounds,
        detail: Vec::new(),
        animation: None,
        center: (bounds.0 + bounds.1) * 0.5,
        base: vertices.clone(),
        normals,
        mesh: Mesh { vertices, indices: surface.indices.clone(), texture: None },
        layers,
        deforms: spec.map(|s| s.deforms.clone()).unwrap_or_default(),
        sky: false,
        portal: false,
        model: None,
    }
}

/// The batches of an assembly a map has standing, lit where it stands.
#[allow(clippy::too_many_arguments)]
pub(super) fn placed_batches(
    assets: &mut Assets,
    placed: &Placed,
    grid: Option<&LightGrid>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<Vec<Batch>> {
    let mut out = Vec::new();
    let light = light_at(grid, &placed.assembly, placed.at);
    for (part, place) in placed.assembly.parts.iter().zip(placed.assembly.places()).filter(|(p, _)| p.shown) {
        let Some(place) = place else { continue };
        let at = Transform { rotation: placed.at.rotation * place.rotation, translation: placed.at.point(place.translation) };
        let frames = part.model.frames();
        // Every frame's shapes, for one that goes round them.
        let round = placed.cycles.filter(|_| frames > 1).map(|speed| (speed, (0..frames).map(|f| part.model.shapes(Pose::still(f))).collect::<Vec<_>>()));
        for (index, (surface, Shape { positions, normals })) in part.model.surfaces.iter().zip(part.model.shapes(part.pose)).enumerate() {
            let Some(material) = part.skin.material(surface) else { continue };
            let spec = spec_of(specs, material);
            let layers = load_layers(assets, material, spec, specs, cache, fallback, white, missing)?;
            let normals = normals.iter().map(|n| at.rotation * *n).collect::<Vec<_>>();
            let vertices = positions
                .iter()
                .zip(&surface.uv)
                .zip(&normals)
                .map(|((p, uv), n)| Vertex { position: at.point(*p * part.scale), uv: *uv, color: doubled(light.shade(*n)), normal: Vec4::ZERO })
                .collect();
            let mut made = batch(surface, vertices, normals, spec, layers);
            made.model = placed.parent;
            if let Some((speed, shapes)) = &round {
                // One that goes by once ends on its first frame, and waits there to be asked.
                let back = placed.once.then(|| &shapes[0]);
                let positions = shapes.iter().chain(back).map(|s| s[index].positions.clone()).collect::<Vec<_>>();
                made.bounds = around(positions.iter().flatten().map(|p| at.point(*p * part.scale)));
                made.animation = Some(crate::decorations::Frames { positions: Rc::new(positions), frame_time: 1. / speed, transform: at, scale: part.scale, start: if placed.once { -1e6 } else { 0. }, looping: !placed.once, held: None });
            }
            out.push(made);
        }
    }
    Ok(out)
}
/// The map's light in the middle of an assembly that stands `at` (assumed: which point the game
/// takes it from is not in the data). Full where the map has none.
fn light_at(grid: Option<&LightGrid>, assembly: &Assembly, at: Transform) -> Light {
    let (lo, hi) = assembly.bounds();
    grid.and_then(|g| g.at(at.point((lo + hi) * 0.5))).unwrap_or(Light::FULL)
}

impl Scene {
    /// The map's light on an assembly standing there, for `Drawn::pose`.
    pub fn light_on(&self, assembly: &Assembly, at: Transform) -> Light {
        light_at(self.map.light_grid.as_ref(), assembly, at)
    }
    /// Draw an assembly wherever the transform with the id `PLACED_BASE + id` says, in place of any
    /// other added under that id. Nothing shows until `Drawn::pose`.
    pub fn add_parts(&mut self, assets: &mut Assets, id: usize, assembly: &Assembly) -> Drawn {
        let model = PLACED_BASE + id;
        self.remove_parts(id);
        let mut handles = Vec::new();
        let Some(bank) = &mut self.bank else { return Drawn { handles } };
        let mut fresh = false;
        for (part_index, part) in assembly.parts.iter().enumerate() {
            for (index, surface) in part.model.surfaces.iter().enumerate() {
                let Some(material) = part.skin.material(surface) else { continue };
                let spec = spec_of(&bank.specs, material);
                let layers = match load_layers(assets, material, spec, &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing) {
                    Ok(layers) => layers,
                    Err(error) => {
                        println!("Material {material}: {error:#}");
                        continue;
                    }
                };
                fresh |= Self::ready_materials(&mut self.materials, &mut self.bound_materials, &layers);
                let vertices = surface.uv.iter().map(|uv| Vertex { position: Vec3::ZERO, uv: *uv, color: [255; 4], normal: Vec4::ZERO }).collect::<Vec<_>>();
                let handle = Rc::new(std::cell::RefCell::new(LiveSurface { positions: Vec::new(), colors: Vec::new(), min: Vec3::ZERO, max: Vec3::ZERO }));
                let normals = vec![Vec3::Z; vertices.len()];
                self.batches.push(Batch { live: Some(handle.clone()), normals_ready: false, model: Some(model), ..batch(surface, vertices, normals, spec, layers) });
                handles.push((part_index, index, handle));
            }
        }
        if fresh {
            self.bind_atlas();
        }
        Drawn { handles }
    }
    /// Stop drawing what `add_parts` added under that id.
    pub fn remove_parts(&mut self, id: usize) {
        self.batches.retain(|b| b.live.is_none() || b.model != Some(PLACED_BASE + id));
    }
}
