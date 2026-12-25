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

mod billboard_check;
mod sky_box;
mod sky_face_check;
pub use sky_face_check::check_school_floor;
mod water_check;
pub use water_check::check as check_water;
mod camera_portal;
pub use billboard_check::check as check_billboards;

pub(crate) const BLEND_COUNT: usize = 109;

/// The side of a surface to draw. Sky models always keep to their material's; elsewhere it depends
/// on the game. Sprites turn to face the viewer, so they have no hidden side.
fn shown_side(spec: Option<&texture::MaterialSpec>, sky_model: bool) -> crate::materials::FaceSide {
    use crate::materials::{Deform, FaceSide};
    let sprite = spec.is_some_and(|s| s.deforms.iter().any(|d| matches!(d, Deform::Sprite(_))));
    if !sky_model && (sprite || !crate::games::active().one_sided) {
        return FaceSide::Both;
    }
    spec.map_or(FaceSide::Front, |s| s.face_side)
}

/// Terrain tiles' triangles go round either way: give them the clockwise front other surfaces have,
/// on the side their stored normals point to, whether ground or ceiling.
fn wind_by_normals(vertices: &[crate::bsp::MapVertex], indices: &mut [u16]) {
    for t in indices.chunks_exact_mut(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| &vertices[i as usize]);
        let up = (b.position - a.position).cross(c.position - a.position);
        if up.dot(a.normal + b.normal + c.normal) > 0. {
            t.swap(1, 2);
        }
    }
}

/// The batches that draw one placed model, posed where it stands.
#[allow(clippy::too_many_arguments)]
fn placement_batches(
    assets: &mut Assets,
    placement: &crate::decorations::Placement,
    motion: Option<crate::games::alice::sky_sequence::Motion>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<Vec<Batch>> {
    let mut out = Vec::new();
    let def = &placement.model.def;
    for surface in &placement.model.surfaces {
        let skin = def
            .skins
            .get(&surface.name)
            .or_else(|| def.skins.get("all"))
            .context("Environmental model surface skin missing")?
            .to_ascii_lowercase();
        let full_path = skin.contains('/') && crate::games::active().id != crate::games::GameId::Alice;
        let name = if specs.contains_key(&skin) || full_path { skin } else { format!("{}/{skin}", def.path) };
        let spec = specs
            .get(&name.to_lowercase())
            .or_else(|| specs.get(name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s)));
        let layers = load_layers(assets, &name, spec, specs, cache, fallback, white, missing)?;
        let vertices = surface.frames[0]
            .iter()
            .zip(&surface.uv)
            .map(|(p, uv)| Vertex { position: placement.point(*p), uv: *uv, color: [255; 4], normal: Vec4::ZERO })
            .collect::<Vec<_>>();
        let mut normals = vec![Vec3::ZERO; vertices.len()];
        for tri in surface.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let n = (vertices[b].position - vertices[a].position).cross(vertices[c].position - vertices[a].position);
            for i in [a, b, c] {
                normals[i] += n;
            }
        }
        for n in &mut normals {
            *n = n.normalize_or_zero();
        }
        let center = vertices.iter().map(|v| v.position).sum::<Vec3>() / vertices.len().max(1) as f32;
        out.push(Batch {
            sky_box: None,
            live: None,
            name: surface.name.clone(),
            overlay: false,
            normals_ready: false,
            face_side: shown_side(spec, placement.sky),
            motion: motion.clone(),
            full_indices: surface.indices.clone(),
            parts: Vec::new(),
            bounds: surface
                .frames
                .iter()
                .flatten()
                .map(|p| placement.point(*p))
                .fold((Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)), |(a, b), p| (a.min(p), b.max(p))),
            detail: surface
                .detail
                .iter()
                .map(|l| crate::model_detail::Level { indices: l.indices.clone(), error: l.error * placement.scale })
                .collect(),
            animation: (surface.frames.len() > 1).then(|| crate::games::alice::ambient_animation::Frames {
                positions: surface.frames.clone(),
                frame_time: placement.model.frame_time,
                transform: placement.pose,
                scale: placement.scale,
                start: 0.,
                looping: true,
            }),
            center,
            base: vertices.clone(),
            normals,
            mesh: Mesh { vertices, indices: surface.indices.clone(), texture: None },
            layers,
            deforms: spec.map(|s| s.deforms.clone()).unwrap_or_default(),
            sky: false,
            portal: false,
            model: placement.parent,
        });
    }
    Ok(out)
}

const VERTEX: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; attribute vec4 normal;
uniform mat4 Model; uniform mat4 Projection;
varying highp vec2 uv; varying highp vec3 lm; varying lowp vec4 color; varying highp vec3 worldPosition;
void main(){worldPosition=(Model*vec4(position,1.0)).xyz; gl_Position=Projection*vec4(worldPosition,1.0);uv=texcoord;lm=normal.xyz;color=color0/255.0;}
"#;
const FRAGMENT: &str = r#"#version 100
precision mediump float;
varying highp vec2 uv; varying highp vec3 lm; varying lowp vec4 color;
uniform sampler2D Texture; uniform sampler2D LightAtlas; uniform vec2 AtlasGrid;
uniform sampler2D SkyBackdrop; uniform vec2 SkySize; uniform float SkyFade;
uniform float Fullbright; uniform float Lit; uniform float ClampUV; uniform float Cutout; uniform vec4 Gain; uniform float FogMode;
uniform float CutoutReference;
uniform float FxModel; uniform vec4 FxAppearance;
// LIGHTS
// FOG
void main(){
 if(FxAppearance.x>0.0 && (mod(floor(gl_FragCoord.x)*3.0+floor(gl_FragCoord.y)*5.0,16.0)+0.5)/16.0<FxAppearance.x)discard;
 if(FxAppearance.y>0.5 && mod(floor(gl_FragCoord.x)+floor(gl_FragCoord.y),4.0)>0.5)discard;
 vec2 coords=mix(uv,clamp(uv,vec2(0.001),vec2(0.999)),ClampUV);vec4 diffuse=texture2D(Texture,coords);
 float alpha=diffuse.a*Gain.a*color.a;
 if((Cutout>0.5&&Cutout<1.5&&alpha<=0.0)||(Cutout>1.5&&Cutout<2.5&&alpha<0.5)||(Cutout>2.5&&Cutout<3.5&&alpha>=0.5)||(Cutout>3.5&&Cutout<4.5&&alpha<0.35))discard;
 if((Cutout>4.5&&Cutout<5.5&&alpha<CutoutReference)||(Cutout>5.5&&Cutout<6.5&&alpha<=CutoutReference)||(Cutout>6.5&&Cutout<7.5&&alpha>=CutoutReference)||(Cutout>7.5&&alpha>CutoutReference))discard;
 vec3 lighting=max(color.rgb,vec3(0.18));
 if(lm.z>0.5&&FxModel<0.5){float index=floor(lm.z-1.0+0.1);vec2 tile=vec2(mod(index,AtlasGrid.x),floor(index/AtlasGrid.x));vec2 sampleUV=(tile+clamp(lm.xy,vec2(0.5/128.0),vec2(127.5/128.0)))/AtlasGrid;lighting=min(vec3(1.0),texture2D(LightAtlas,sampleUV).rgb*2.0);}
 vec3 rgb=diffuse.rgb*mix(vec3(1.0),lighting,Lit*(1.0-Fullbright))*Gain.rgb;
 if(FxModel>0.5&&Lit<0.5)rgb*=color.rgb;
 rgb+=diffuse.rgb*dynamicLight(worldPosition)*Gain.rgb;
 if(FxAppearance.z>1.5)rgb=mix(rgb,rgb*vec3(0.65,1.15,0.7),0.6);else if(FxAppearance.z>0.5)rgb=mix(rgb,rgb*vec3(1.3,0.55,0.4),0.6);
 // Multiplicative actor layers fade toward their neutral blend colour.
 if(FxAppearance.w>0.0)rgb=mix(rgb,vec3(1.0),FxAppearance.w);else if(FxAppearance.w<0.0)rgb=mix(rgb,vec3(0.5),-FxAppearance.w);
 if(FogMode>3.5){
  // Source-alpha/source-colour needs white RGB and zero alpha to leave a
  // fully fogged destination unchanged.
  float visible=fogged(vec3(1.0),1.0).r;
  rgb=mix(vec3(1.0),rgb,visible);alpha*=visible;
 }else if(FogMode>=0.0)rgb=fogged(rgb,FogMode);
 // The remastered Fortress exterior fades its towers into the actual portal
 // sky, preserving the authored fog distances without black rectangular caps.
 if(SkyFade>0.5 && FogMode>=0.0 && FogMode<0.5){
  float a=FogA.w>0.0?clamp(fogLength(FogAMin,FogAMax)/FogA.w,0.0,1.0):0.0;
  float b=FogB.w>0.0?clamp(fogLength(FogBMin,FogBMax)/FogB.w,0.0,1.0):0.0;
  rgb+=texture2D(SkyBackdrop,gl_FragCoord.xy/SkySize).rgb*(1.0-(1.0-a)*(1.0-b));
 }
 gl_FragColor=vec4(rgb,alpha);
}"#;
struct Layer {
    spec: Stage,
    textures: Vec<Texture2D>,
    material: usize,
    lit: bool,
}
impl Layer {
    fn share(&self) -> Self {
        Self { spec: self.spec.clone(), textures: self.textures.clone(), material: self.material, lit: self.lit }
    }
}
fn rgb(c: &[u8]) -> Vec3 {
    vec3(c[0] as f32, c[1] as f32, c[2] as f32)
}
/// Baked light is stored at half strength.
fn doubled([r, g, b, a]: [u8; 4]) -> [u8; 4] {
    [r.saturating_mul(2), g.saturating_mul(2), b.saturating_mul(2), a]
}
struct Batch {
    /// The sky box seen through it, under its own layers.
    sky_box: Option<[Texture2D; 6]>,
    /// The surface it draws, for matching it to a clip's frames.
    name: String,
    /// Drawn over everything else, as hands holding a weapon are.
    overlay: bool,
    normals_ready: bool,
    /// A character's surface: vertices and bounds come from the actor layer, in its own space.
    live: Option<crate::arena::actors::LiveHandle>,
    face_side: crate::materials::FaceSide,
    motion: Option<crate::games::alice::sky_sequence::Motion>,
    full_indices: Vec<u16>,
    parts: Vec<Part>,
    bounds: (Vec3, Vec3),
    detail: Vec<crate::model_detail::Level>,
    animation: Option<crate::games::alice::ambient_animation::Frames>,
    mesh: Mesh,
    base: Vec<Vertex>,
    normals: Vec<Vec3>,
    deforms: Vec<crate::materials::Deform>,
    sky: bool,
    portal: bool,
    layers: Vec<Layer>,
    center: Vec3,
    model: Option<usize>,
}
pub struct Scene {
    camera_portals: Vec<camera_portal::Portal>,
    rope_shapes: Vec<crate::rope::Strand>,
    pub optimize: bool,
    pub stats: DrawStats,
    pub map: Bsp,
    pub world: World,
    pub atmosphere: Atmosphere,
    batches: Vec<Batch>,
    decoration_start: usize,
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
    sky_origin: Option<Vec3>,
    /// The renderer id of the sky camera's own entity, left out of the sky view.
    sky_marker: Option<usize>,
    sky_rotation: Quat,
    sky_motion: Option<crate::games::alice::sky_sequence::Motion>,
    sky_props: Vec<Batch>,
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
fn transform_bounds(
    min: Vec3,
    max: Vec3,
    transform: Option<&(usize, Vec3, Quat)>,
    offset: Vec3,
) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for x in [min.x, max.x] {
        for y in [min.y, max.y] {
            for z in [min.z, max.z] {
                let p = vec3(x, y, z);
                let p = transform.map_or(p, |(_, o, r)| *o + *r * p) + offset;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
    }
    (lo, hi)
}
fn outside_bounds(min: Vec3, max: Vec3) -> bool {
    let Some(m) = crate::render_fx::projection() else {
        return false;
    };
    let points = [
        vec3(min.x, min.y, min.z),
        vec3(min.x, min.y, max.z),
        vec3(min.x, max.y, min.z),
        vec3(min.x, max.y, max.z),
        vec3(max.x, min.y, min.z),
        vec3(max.x, min.y, max.z),
        vec3(max.x, max.y, min.z),
        vec3(max.x, max.y, max.z),
    ]
    .map(|p| m * p.extend(1.));
    (0..3).any(|a| points.iter().all(|p| p[a] < -p.w) || points.iter().all(|p| p[a] > p.w))
}
fn selected_mesh(mesh: &Mesh, compact: bool) -> Mesh {
    if !compact {
        return crate::render_fx::copy_mesh(mesh);
    }
    let mut mapping = vec![u16::MAX; mesh.vertices.len()];
    let mut vertices = Vec::new();
    let indices = mesh
        .indices
        .iter()
        .map(|&i| {
            let next = &mut mapping[i as usize];
            if *next == u16::MAX {
                *next = vertices.len() as u16;
                vertices.push(mesh.vertices[i as usize]);
            }
            *next
        })
        .collect();
    Mesh {
        vertices,
        indices,
        texture: mesh.texture.clone(),
    }
}
pub(crate) fn upload(image: texture::RgbaImage) -> Texture2D {
    let t = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
    t.set_filter(FilterMode::Linear);
    // World UVs tile. Use the sampler's wrap instead of fract() in the shader:
    // fract introduces derivative discontinuities and incorrect mip levels.
    unsafe {
        let gl = get_internal_gl();
        gl.quad_context.texture_set_wrap(
            t.raw_miniquad_id(),
            macroquad::miniquad::TextureWrap::Repeat,
            macroquad::miniquad::TextureWrap::Repeat,
        );
        gl.quad_context
            .texture_generate_mipmaps(t.raw_miniquad_id());
        gl.quad_context.texture_set_min_filter(
            t.raw_miniquad_id(),
            FilterMode::Linear,
            macroquad::miniquad::MipmapFilterMode::Linear,
        );
    }
    t
}
pub(crate) fn blend_index(b: Blend) -> usize {
    match b {
        Blend::Opaque => 0,
        Blend::Alpha => 1,
        Blend::Add => 2,
        Blend::Filter => 3,
        Blend::DoubleFilter => 4,
        Blend::AlphaAdd => 5,
        Blend::ColorAdd => 6,
        Blend::Invisible => 7,
        Blend::AlphaColor => 8,
        Blend::Factors(s, d) => 9 + s as usize * 10 + d as usize,
    }
}
fn blend(i: usize) -> Option<BlendState> {
    if i >= 9 {
        let factor = |i| match i {
            0 => BlendFactor::Zero,
            1 => BlendFactor::One,
            2 => BlendFactor::Value(BlendValue::SourceColor),
            3 => BlendFactor::OneMinusValue(BlendValue::SourceColor),
            4 => BlendFactor::Value(BlendValue::DestinationColor),
            5 => BlendFactor::OneMinusValue(BlendValue::DestinationColor),
            6 => BlendFactor::Value(BlendValue::SourceAlpha),
            7 => BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            8 => BlendFactor::Value(BlendValue::DestinationAlpha),
            _ => BlendFactor::OneMinusValue(BlendValue::DestinationAlpha),
        };
        return Some(BlendState::new(
            Equation::Add,
            factor((i - 9) / 10),
            factor((i - 9) % 10),
        ));
    }
    let (s, d) = match i {
        0 => return None,
        1 => (
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ),
        2 => (BlendFactor::One, BlendFactor::One),
        3 => (
            BlendFactor::Value(BlendValue::DestinationColor),
            BlendFactor::Zero,
        ),
        4 => (
            BlendFactor::Value(BlendValue::DestinationColor),
            BlendFactor::Value(BlendValue::SourceColor),
        ),
        5 => (
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::One,
        ),
        7 => (BlendFactor::Zero, BlendFactor::One),
        8 => (
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::Value(BlendValue::SourceColor),
        ),
        _ => (
            BlendFactor::Value(BlendValue::DestinationColor),
            BlendFactor::One,
        ),
    };
    Some(BlendState::new(Equation::Add, s, d))
}
thread_local! {
    // Macroquad has only 32 simultaneous pipeline slots. Save restoration and
    // map transitions keep two scenes alive; share immutable pipeline definitions.
    // Weak entries release GPU resources when the last scene goes away.
    static WORLD_MATERIALS: RefCell<BTreeMap<usize, Weak<Material>>> = RefCell::default();
}
pub(crate) fn world_material(index: usize) -> Result<Rc<Material>> {
    WORLD_MATERIALS.with(|cache| {
        if let Some(material) = cache.borrow().get(&index).and_then(Weak::upgrade) {
            return Ok(material);
        }
        let fragment = crate::lighting::fragment(&crate::environment::fragment(FRAGMENT));
        let mut uniforms = vec![
            UniformDesc::new("AtlasGrid", UniformType::Float2),
            UniformDesc::new("Fullbright", UniformType::Float1),
            UniformDesc::new("Lit", UniformType::Float1),
            UniformDesc::new("ClampUV", UniformType::Float1),
            UniformDesc::new("Cutout", UniformType::Float1),
            UniformDesc::new("CutoutReference", UniformType::Float1),
            UniformDesc::new("Gain", UniformType::Float4),
            UniformDesc::new("FogMode", UniformType::Float1),
            UniformDesc::new("SkySize", UniformType::Float2),
            UniformDesc::new("SkyFade", UniformType::Float1),
            UniformDesc::new("FxModel", UniformType::Float1),
            UniformDesc::new("FxAppearance", UniformType::Float4),
        ];
        uniforms.extend(crate::lighting::uniforms());
        uniforms.extend(crate::environment::uniforms());
        let material = Rc::new(
            load_material(
                ShaderSource::Glsl {
                    vertex: VERTEX,
                    fragment: &fragment,
                },
                MaterialParams {
                    pipeline_params: PipelineParams {
                        depth_test: if index >= BLEND_COUNT {
                            Comparison::Equal
                        } else {
                            Comparison::LessOrEqual
                        },
                        ..depth_pipeline(blend(index % BLEND_COUNT))
                    },
                    uniforms,
                    textures: vec!["LightAtlas".into(), "SkyBackdrop".into()],
                },
            )
            .map_err(|e| anyhow::anyhow!("World shader: {e:?}"))?,
        );
        cache.borrow_mut().insert(index, Rc::downgrade(&material));
        Ok(material)
    })
}
#[allow(clippy::too_many_arguments)]
/// The six pictures of a material's sky box, if it names one and all are there.
fn sky_pictures(assets: &mut Assets, spec: Option<&texture::MaterialSpec>, cache: &mut BTreeMap<String, Texture2D>) -> Option<[Texture2D; 6]> {
    let name = spec?.sky_box.as_ref()?;
    let mut pictures = Vec::new();
    for (end, ..) in sky_box::FACES {
        let path = texture::resolve(assets, &format!("{name}_{end}"), &BTreeMap::new())?;
        if !cache.contains_key(&path) {
            cache.insert(path.clone(), upload(texture::decode(assets, &path).ok()?));
        }
        pictures.push(cache[&path].clone());
    }
    pictures.try_into().ok()
}

fn draw_sky_box(batch: &Batch, pictures: &[Texture2D; 6], material: &Material, camera: Vec3) {
    material.set_uniform("FxModel", 0_f32);
    material.set_uniform("FxAppearance", Vec4::ZERO);
    crate::lighting::apply(material, false, false);
    for (name, value) in [("Lit", 0_f32), ("ClampUV", 1.), ("Cutout", 0.), ("CutoutReference", 0.), ("FogMode", -1.)] {
        material.set_uniform(name, value);
    }
    material.set_uniform("Gain", Vec4::ONE);
    gl_use_material(material);
    for (face, picture) in pictures.iter().enumerate() {
        let triangles = batch.mesh.indices.chunks_exact(3).map(|t| [0, 1, 2].map(|i| batch.mesh.vertices[t[i] as usize].position));
        let (vertices, indices) = sky_box::seen(face, triangles, camera);
        if !indices.is_empty() {
            draw_mesh(&Mesh { vertices, indices, texture: Some(picture.clone()) });
        }
    }
}

fn load_layers(
    assets: &mut Assets,
    name: &str,
    spec: Option<&texture::MaterialSpec>,
    specs: &BTreeMap<String, texture::MaterialSpec>,
    cache: &mut BTreeMap<String, Texture2D>,
    fallback: &Texture2D,
    white: &Texture2D,
    missing: &mut Vec<String>,
) -> Result<Vec<Layer>> {
    let lightmapped = spec.is_some_and(|s| {
        s.stages
            .iter()
            .any(|p| p.images.iter().any(|i| i == "$lightmap"))
    });
    // A lightmap stage after other stages multiplies everything drawn so far. Lighting each
    // earlier layer gives the same result: (a + b) * l = a * l + b * l, and likewise for alpha.
    let late_lightmap = if crate::games::active().id == crate::games::GameId::Alice {
        0
    } else {
        spec.and_then(|s| {
            s.stages
                .iter()
                .position(|p| p.images.iter().any(|i| i == "$lightmap"))
        })
        .unwrap_or(0)
    };
    let mut stages = world_stages(spec);
    if stages.is_empty() {
        stages.push(Stage {
            images: vec![name.to_owned()],
            ..Default::default()
        });
    }
    let mut layers = Vec::new();
    for (index, mut stage) in stages.into_iter().enumerate() {
        if index == 0
            && lightmapped
            && !spec.is_some_and(|s| s.transparent)
            && stage.blend == Blend::Filter
        {
            stage.blend = Blend::Opaque;
        }
        let mut textures = Vec::new();
        for image in &stage.images {
            if image == "$whiteimage" || image == "*white" {
                textures.push(white.clone());
                continue;
            }
            // Stage names resolve directly, never recursively through their material.
            let path = texture::resolve(assets, image, &BTreeMap::new()).or_else(|| {
                if image == name {
                    texture::resolve(assets, image, specs)
                } else {
                    None
                }
            });
            let tex = if let Some(path) = path {
                if let Some(tex) = cache.get(&path) {
                    tex.clone()
                } else {
                    match texture::decode(assets, &path) {
                        Ok(img) => {
                            let tex = upload(img);
                            cache.insert(path, tex.clone());
                            tex
                        }
                        Err(e) => {
                            eprintln!("Texture {path}: {e:#}");
                            missing.push(path);
                            fallback.clone()
                        }
                    }
                }
            } else {
                missing.push(image.clone());
                fallback.clone()
            };
            textures.push(tex);
        }
        let lit = (index == 0 && !spec.is_some_and(|s| s.unlit) && (lightmapped || !stage.identity))
            || index < late_lightmap;
        layers.push(Layer {
            material: blend_index(stage.blend)
                + if stage.depth_equal && index > 0 {
                    BLEND_COUNT
                } else {
                    0
                },
            spec: stage,
            textures,
            lit,
        });
    }
    Ok(layers)
}
fn world_stages(spec: Option<&texture::MaterialSpec>) -> Vec<Stage> {
    let Some(spec) = spec else { return Vec::new() };
    let mut stages: Vec<_> = spec.stages.iter()
        .filter(|s| !s.images.iter().any(|i| i == "$lightmap") && !s.unsupported)
        .cloned().collect();
    if let Some(base) = spec.stages.first().filter(|s|
        s.images.iter().any(|i| i == "$lightmap") && s.blend == Blend::Opaque)
    {
        // Only an immediately following filter can absorb the lightmap into
        // its diffuse draw. Detail/additive stages need the original opaque
        // destination first, or whole floor triangles blend over one another.
        if spec.transparent || stages.first().is_none_or(|s| s.blend != Blend::Filter) {
            let mut base = base.clone();
            base.images = vec!["$whiteimage".into()];
            stages.insert(0, base);
        }
    }
    stages
}
impl Batch {
    fn transparent(&self) -> bool {
        let s = &self.layers[0].spec;
        !self.sky && s.blend != Blend::Opaque && !(s.depth_write && s.alpha_test > 0)
    }
}
// Autosprite2 turns around the quad's long axis, preserving its two edge
// midpoints. UVs may be offset/tiled/animated and must never drive geometry.
fn axial_billboard(quad: &mut [Vertex], camera: Vec3) {
    let first = if quad[0].position.distance_squared(quad[1].position)
        <= quad[1].position.distance_squared(quad[2].position)
    {
        0
    } else {
        1
    };
    let ids = [first, (first + 1) % 4, (first + 2) % 4, (first + 3) % 4];
    let [a, b, c, d] = ids.map(|i| quad[i].position);
    let lower = (a + b) * 0.5;
    let upper = (c + d) * 0.5;
    let Some(axis) = (upper - lower).try_normalize() else {
        return;
    };
    let authored_right = (b - a).normalize_or_zero();
    let mut right = axis
        .cross(camera - (lower + upper) * 0.5)
        .try_normalize()
        .unwrap_or(authored_right);
    // Both sides are visible. Choose the facing plane's orientation nearest
    // the authored edge, instead of turning the texture over behind the plane.
    // This matters for wide/near-square flames whose locked axis is horizontal
    // (including skool1's 72 x 70 fireplace), and for tilted effects on movers.
    if right.dot(authored_right) < 0. {
        right = -right;
    }
    let low_radius = a.distance(b) * 0.5;
    let high_radius = c.distance(d) * 0.5;
    for (i, position) in ids.into_iter().zip([
        lower - right * low_radius,
        lower + right * low_radius,
        upper + right * high_radius,
        upper - right * high_radius,
    ]) {
        quad[i].position = position;
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_batch(
    batch: &mut Batch,
    materials: &[Rc<Material>],
    camera: Vec3,
    time: f32,
    transform: Option<&(usize, Vec3, Quat)>,
    offset: Vec3,
    backdrop: bool,
    context: &mut DrawContext<'_>,
) {
    context.stats.batches += 1;
    let live = batch.live.clone();
    if let Some(handle) = &live {
        let surface = handle.borrow();
        if surface.positions.is_empty() {
            return;
        }
        batch.bounds = (surface.min, surface.max);
    }
    // Surfaces whose shader moves their vertices (waving plants, sprites) are culled by their
    // bounds widened by how far the deform can move them. Their faces stay in the BSP leaves the
    // map put them in, so visibility still applies.
    let widen = |lo: Vec3, hi: Vec3| {
        let reach = batch.deforms.iter().map(|d| d.reach((hi - lo).length())).sum::<f32>();
        (lo - Vec3::splat(reach), hi + Vec3::splat(reach))
    };
    let moving = batch.deforms.iter().any(crate::materials::Deform::moves_vertices);
    let (min, max) = transform_bounds(batch.bounds.0, batch.bounds.1, transform, offset);
    let (min, max) = widen(min, max);
    // Visibility is about where a thing really is; in a sky pass `min` and `max` have been moved
    // to where the sky room appears to the viewer.
    let (min_world, max_world) = if backdrop { widen(batch.bounds.0, batch.bounds.1) } else { (min, max) };
    let can_cull = (context.enabled || context.required_pvs) && batch.motion.is_none();
    if can_cull && context.enabled && outside_bounds(min, max) {
        context.stats.culled += 1;
        return;
    }
    batch.mesh.indices.clear();
    if can_cull && !batch.parts.is_empty() {
        for p in &batch.parts {
            if context.faces.as_ref().is_some_and(|v| !v[p.face]) {
                continue;
            }
            let (lo, hi) = transform_bounds(p.min, p.max, transform, offset);
            let (lo, hi) = widen(lo, hi);
            if !context.enabled || !outside_bounds(lo, hi) {
                batch
                    .mesh
                    .indices
                    .extend_from_slice(&batch.full_indices[p.indices.clone()]);
            }
        }
    } else {
        // Inline movers and animated props are never culled from stale leaf membership.
        if can_cull
            && (batch.model.is_none() || live.is_some())
            // Bounds of a placed model cover all its frames, and it stays where the map put it.
            && (batch.animation.is_none() || crate::games::active().id != crate::games::GameId::Alice)
            && batch.parts.is_empty()
            && (!backdrop || crate::games::active().id != crate::games::GameId::Alice)
            && !context.visibility.bounds(context.cluster, min_world, max_world)
        {
            context.stats.culled += 1;
            return;
        }
        batch.mesh.indices.extend_from_slice(&batch.full_indices);
    }
    if batch.mesh.indices.is_empty() {
        context.stats.culled += 1;
        return;
    }
    if can_cull && context.enabled && !backdrop && !moving && batch.parts.is_empty() {
        let center = (min + max) * 0.5;
        let radius = (max - min).length() * 0.5;
        if let Some(level) = batch
            .detail
            .iter()
            .rev()
            .find(|l| crate::render_fx::projected_error(center, radius, l.error) <= 0.35)
        {
            context.stats.detail_saved += (batch.mesh.indices.len() - level.indices.len()) / 3;
            batch.mesh.indices.clone_from(&level.indices);
        }
    }
    context.stats.triangles += batch.mesh.indices.len() / 3 * batch.layers.len();
    let posed = live.as_ref().map(|handle| handle.borrow());
    // A character's normals are worked out once, from its first pose; reflections don't need more.
    if let Some(surface) = posed.as_ref().filter(|_| !batch.normals_ready) {
        batch.normals_ready = true;
        batch.normals.iter_mut().for_each(|n| *n = Vec3::ZERO);
        for tri in batch.full_indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            if let (Some(pa), Some(pb), Some(pc)) = (surface.positions.get(a), surface.positions.get(b), surface.positions.get(c)) {
                let n = (*pb - *pa).cross(*pc - *pa);
                for i in [a, b, c] {
                    if let Some(slot) = batch.normals.get_mut(i) {
                        *slot += n;
                    }
                }
            }
        }
        batch.normals.iter_mut().for_each(|n| *n = n.normalize_or_zero());
    }
    for (j, (v, base)) in batch.mesh.vertices.iter_mut().zip(&batch.base).enumerate() {
        // Billboards use source UV corners to build geometry. Animated layer
        // UVs from the previous frame must not move or rotate those corners.
        v.uv = base.uv;
        let mut p = match &posed {
            Some(surface) => surface.positions.get(j).copied().unwrap_or(Vec3::ZERO),
            None => batch
                .animation
                .as_ref()
                .map_or(base.position, |animation| animation.position(j, time)),
        };
        for deform in &batch.deforms {
            p = deform.position(p, batch.normals[j], base.uv, time);
        }
        if let Some(motion) = &batch.motion {
            p = motion.point(p, time);
        }
        v.position = transform.map_or(p, |(_, o, r)| *o + *r * p) + offset;
    }
    if let Some(locked) = batch.deforms.iter().find_map(|d| {
        if let crate::materials::Deform::Sprite(lock) = d {
            Some(*lock)
        } else {
            None
        }
    }) {
        for quad in batch.mesh.vertices.chunks_exact_mut(4) {
            if locked {
                axial_billboard(quad, camera);
                continue;
            }
            let center = quad.iter().map(|v| v.position).sum::<Vec3>() / 4.;
            let direction = (camera - center).normalize_or_zero();
            let right = Vec3::Z.cross(direction).try_normalize().unwrap_or(Vec3::X);
            let up = direction.cross(right).normalize_or_zero();
            let radius = quad[0].position.distance(center) * 0.70710677;
            for v in quad {
                v.position = center
                    + right * ((v.uv.x - 0.5) * 2. * radius)
                    + up * ((0.5 - v.uv.y) * 2. * radius);
            }
        }
    }
    // TAN front faces use clockwise winding. Sky models are viewed from
    // inside their miniature set; showing their reverse faces exposes stretched
    // closure polygons beneath the school floor. Test the final animated pose.
    if batch.face_side != crate::materials::FaceSide::Both {
        let mut kept = 0;
        for i in (0..batch.mesh.indices.len()).step_by(3) {
            let ids = [
                batch.mesh.indices[i],
                batch.mesh.indices[i + 1],
                batch.mesh.indices[i + 2],
            ];
            let points = ids.map(|id| batch.mesh.vertices[id as usize].position);
            if batch.face_side.visible(points, camera) {
                batch.mesh.indices[kept..kept + 3].copy_from_slice(&ids);
                kept += 3;
            }
        }
        batch.mesh.indices.truncate(kept);
    }
    let fading = context.fade < 1. && crate::render_fx::active() && !backdrop && !batch.sky;
    if batch.transparent() && !crate::render_fx::active() {
        let mut triangles = batch
            .mesh
            .indices
            .chunks_exact(3)
            .map(|t| [t[0], t[1], t[2]])
            .collect::<Vec<_>>();
        let distance = |t: &[u16; 3]| {
            (t.iter()
                .map(|i| batch.mesh.vertices[*i as usize].position)
                .sum::<Vec3>()
                / 3.)
                .distance_squared(camera)
        };
        triangles.sort_by(|a, b| distance(b).total_cmp(&distance(a)));
        batch.mesh.indices = triangles.into_iter().flatten().collect();
    }
    if let Some(pictures) = &batch.sky_box {
        draw_sky_box(batch, pictures, &materials[0], camera);
        context.stats.draws += 1;
    }
    let mut queued = Vec::new();
    for layer in &batch.layers {
        let material = &materials[layer.material];
        for (j, (v, base)) in batch.mesh.vertices.iter_mut().zip(&batch.base).enumerate() {
            let mut n = batch.normals[j];
            for deform in &batch.deforms {
                n = deform.normal(base.position, n, time);
            }
            let n = batch
                .motion
                .as_ref()
                .map_or(n, |m| m.normal(n, time));
            let normal = transform.map_or(n, |(_, _, r)| *r * n);
            let uv = if batch.sky && !batch.portal {
                let ray = (v.position - camera).normalize_or_zero();
                // Infinite, curved cloud projection; no translation with player motion.
                ray.truncate() / (ray.z.abs() + 0.25) * 0.25 + Vec2::splat(0.5)
            } else {
                base.uv
            };
            v.uv = layer.spec.view_uv(uv, v.position, normal, camera, time);
            v.color = base.color;
            v.color[3] = (255.
                * layer.spec.opacity(
                    normal,
                    (camera - v.position).normalize_or_zero(),
                    base.color[3],
                )) as u8;
        }
        batch.mesh.texture = Some(layer.textures[layer.spec.frame(time)].clone());
        if fading {
            // As a translucent character is drawn: opaque layers blend by alpha, nothing writes
            // depth, and multiplying layers fade to their neutral colour.
            let alpha = context.fade.clamp(0., 1.);
            let mut mesh = selected_mesh(&batch.mesh, batch.mesh.indices.len() < batch.full_indices.len());
            for v in &mut mesh.vertices {
                v.color[3] = (v.color[3] as f32 * alpha) as u8;
            }
            let mut stage = layer.spec.clone();
            if stage.blend == Blend::Opaque {
                stage.blend = Blend::Alpha;
            }
            stage.alpha_test = 0;
            stage.depth_write = false;
            stage.depth_equal = false;
            if let Ok(mut pass) = crate::render_fx::pass(mesh, &stage, false, layer.lit, Default::default()) {
                pass.filter_fade = crate::render_fx::filter_fade(stage.blend, alpha);
                queued.push(pass);
            }
            continue;
        }
        if crate::render_fx::active() && batch.transparent() && !backdrop && !batch.sky {
            if let Ok(mut pass) = crate::render_fx::pass(
                selected_mesh(
                    &batch.mesh,
                    batch.mesh.indices.len() < batch.full_indices.len(),
                ),
                &layer.spec,
                false,
                layer.lit,
                Default::default(),
            ) {
                pass.material = material.clone();
                queued.push(pass);
            }
            continue;
        }
        material.set_uniform("FxModel", 0_f32);
        material.set_uniform("FxAppearance", Vec4::ZERO);
        crate::lighting::apply(
            material,
            false,
            crate::render_fx::active() && layer.lit && !backdrop && !batch.sky,
        );
        material.set_uniform(
            "Lit",
            if layer.lit
                && !batch.sky
                && (!backdrop || crate::games::active().id != crate::games::GameId::Alice)
            {
                1_f32
            } else {
                0.
            },
        );
        material.set_uniform("ClampUV", if layer.spec.clamp { 1_f32 } else { 0. });
        material.set_uniform("Cutout", layer.spec.alpha_test as f32);
        material.set_uniform("CutoutReference", layer.spec.alpha_reference);
        let gain = layer
            .spec
            .rgb
            .as_ref()
            .map(|w| w.sample(time))
            .unwrap_or(1.)
            .clamp(0., 2.);
        let rgb = layer.spec.constant_rgb.unwrap_or(Vec3::ONE) * gain;
        material.set_uniform(
            "Gain",
            rgb.extend(
                layer
                    .spec
                    .alpha
                    .as_ref()
                    .map(|w| w.sample(time))
                    .or(layer.spec.constant_alpha)
                    .unwrap_or(1.)
                    .clamp(0., 1.),
            ),
        );
        material.set_uniform(
            "FogMode",
            if backdrop || batch.sky {
                -1_f32
            } else {
                match layer.spec.blend {
                    Blend::Add | Blend::AlphaAdd | Blend::ColorAdd => 1.,
                    Blend::Filter => 2.,
                    Blend::DoubleFilter => 3.,
                    Blend::AlphaColor => 4.,
                    _ => 0.,
                }
            },
        );
        gl_use_material(material);
        context.stats.draws += 1;
        if batch.mesh.indices.len() < batch.full_indices.len() {
            draw_mesh(&selected_mesh(&batch.mesh, true));
        } else {
            draw_mesh(&batch.mesh);
        }
    }
    context.stats.draws += queued.len();
    if !queued.is_empty() {
        crate::render_fx::submit(queued, true);
    }
}

impl Scene {
    /// An isolated original prop proves the detail threshold independently of
    /// whether the entrance camera happens to contain a distant decoration.
    pub async fn check_detail(&mut self) -> Result<()> {
        use anyhow::ensure;
        self.bind_atlas();
        let index = self
            .batches
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                !b.detail.is_empty()
                    && b.model.is_none()
                    && b.motion.is_none()
                    && b.deforms.is_empty()
                    && !b.transparent()
            })
            .min_by(|(_, a), (_, b)| {
                let ratio =
                    |b: &Batch| b.detail[0].error / (b.bounds.1 - b.bounds.0).length().max(0.001);
                ratio(a).total_cmp(&ratio(b))
            })
            .map(|(i, _)| i)
            .context("No authored model collapse data in scene")?;
        let b = &self.batches[index];
        let center = (b.bounds.0 + b.bounds.1) * 0.5;
        let radius = (b.bounds.1 - b.bounds.0).length() * 0.5;
        let far = (b.detail[0].error * screen_height() / 0.3 + radius * 2.).max(radius * 6.);
        for (label, distance) in [("near", radius * 3.), ("far", far)] {
            let camera = Camera3D {
                position: center + vec3(0., -distance, distance * 0.25),
                target: center,
                up: Vec3::Z,
                fovy: 75_f32.to_radians(),
                z_near: 0.1,
                z_far: distance * 4. + 100.,
                ..Default::default()
            };
            let mut pixels = Vec::new();
            let mut savings = 0;
            for enabled in [false, true] {
                clear_background(Color::from_hex(0x303038));
                set_camera(&camera);
                crate::render_fx::begin_view(&camera, 0., &Atmosphere::default(), true);
                for m in &self.bound_materials {
                    Atmosphere::default().apply(m, camera.position);
                    m.set_uniform("Fullbright", 1_f32);
                    m.set_uniform("SkyFade", 0_f32);
                }
                let mut context = DrawContext {
                    fade: 1.,
                    enabled,
                    required_pvs: false,
                    faces: None,
                    cluster: None,
                    visibility: &self.map.visibility,
                    stats: DrawStats::default(),
                };
                draw_batch(
                    &mut self.batches[index],
                    &self.materials,
                    camera.position,
                    0.,
                    None,
                    Vec3::ZERO,
                    false,
                    &mut context,
                );
                crate::render_fx::finish();
                let image = get_screen_data();
                image.export_png(&format!(
                    "private/sky-performance/detail-{label}-{enabled}.png"
                ));
                pixels.push(image.bytes);
                savings = context.stats.detail_saved;
                set_default_camera();
                next_frame().await;
            }
            let changed = pixels[0]
                .chunks_exact(4)
                .zip(pixels[1].chunks_exact(4))
                .filter(|(a, b)| a[..3] != b[..3])
                .count();
            if label == "near" {
                ensure!(savings == 0 && changed == 0, "Near prop detail changed");
            } else {
                ensure!(
                    savings > 0 && changed < 8160,
                    "Distant prop detail failed: savings {savings}, changed {changed}"
                );
            }
            println!("PASS original prop {label}: {savings} triangles saved, {changed} changed pixels, distance {distance:.2}");
        }
        Ok(())
    }
    pub fn set_sky_origin(&mut self, origin: Vec3) {
        self.sky_origin = Some(origin);
    }
    /// The sky camera a level's script has chosen (`rendereffects +skyorigin`), or none.
    pub fn set_sky_view(&mut self, origin: Option<Vec3>, marker: Option<usize>) {
        self.sky_origin = origin;
        self.sky_marker = marker;
    }
    /// The entities standing in the sky room seen from `cluster`'s sky camera: inline models,
    /// placed models and characters, with their transform carried into the sky view. Alice's sky
    /// rooms are drawn from the map alone.
    fn sky_entities(
        &self,
        transforms: &[(usize, Vec3, Quat)],
        cluster: Option<usize>,
        sky: &(usize, Vec3, Quat),
    ) -> Vec<(usize, (usize, Vec3, Quat))> {
        if crate::games::active().id == crate::games::GameId::Alice {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, b) in self.batches.iter().enumerate() {
            let Some(model) = b.model.filter(|&m| !b.sky && !b.overlay && Some(m) != self.sky_marker) else { continue };
            let Some(&(id, p, r)) = find_transform(transforms, model) else { continue };
            let (min, max) = match &b.live {
                Some(handle) => {
                    let surface = handle.borrow();
                    if surface.positions.is_empty() {
                        continue;
                    }
                    (surface.min, surface.max)
                }
                None => b.bounds,
            };
            let (min, max) = transform_bounds(min, max, Some(&(id, p, r)), Vec3::ZERO);
            if self.map.visibility.bounds(cluster, min, max) {
                out.push((i, (id, sky.1 + sky.2 * p, sky.2 * r)));
            }
        }
        out
    }
    pub async fn fortress_check(assets: &mut Assets) -> Result<()> {
        camera_portal::check(assets).await?;
        let mut scene = Self::load(assets, "fortress1")?;
        check_layers(&scene).await?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, "fortress1", None)?;
        let mut views = vec![
            (
                "sky-room",
                vec3(5240., -3872., -1296.),
                vec3(5240., -3300., -1336.),
            ),
            (
                "sky-outside",
                vec3(-3264., 2136., 48.),
                vec3(-2800., 2000., 400.),
            ),
            (
                "sky-school",
                vec3(-3060., 2700., 450.),
                vec3(-4060., 3088., 850.),
            ),
            (
                "sky-return",
                vec3(-3840., 3788., 510.),
                vec3(-3872., 3598., 570.),
            ),
            ("room", vec3(80., -2660., -144.), vec3(-250., -2050., 30.)),
            (
                "room-sky",
                vec3(80., -2660., -144.),
                vec3(80., -2100., 750.),
            ),
        ];
        let (eye, yaw) = crate::games::alice::interaction::spawn(&scene.map, None);
        views.push(("entry", eye, eye + vec3(yaw.cos(), yaw.sin(), 0.)));
        let f = interactions.fortress.as_mut().unwrap();
        f.state.cinema.beat = Some(crate::games::alice::fortress::cinema::Beat::Arrival);
        for (label, time) in [
            ("arrival", 4.),
            ("arrival-cave", 23.),
            ("arrival-exterior", 38.),
            ("arrival-landing", 83.2),
        ] {
            f.state.cinema.time = time;
            let c = f.cinema.camera(&f.state.cinema).unwrap();
            views.push((label, c.eye, c.target));
        }
        for (name, eye, target) in views {
            let mut reference = Vec::new();
            for optimized in [false, true] {
                scene.optimize = optimized;
                for frame in 0..3 {
                    clear_background(BLACK);
                    let camera = Camera3D {
                        position: eye,
                        target,
                        up: Vec3::Z,
                        fovy: 75_f32.to_radians(),
                        z_near: 2.,
                        z_far: 30000.,
                        ..Default::default()
                    };
                    set_camera(&camera);
                    crate::lighting::select(vec![], eye, &scene.world);
                    crate::render_fx::begin_view(&camera, 1., &scene.atmosphere, false);
                    let poses = interactions.transforms();
                    scene.draw(eye, 1., false, false, &poses);
                    depth_read_only(|| scene.draw(eye, 1., false, true, &poses));
                    crate::render_fx::finish();
                    set_default_camera();
                    if frame == 2 {
                        crate::render::save_capture(std::path::Path::new(&format!(
                            "private/fortress-{name}-{optimized}.png"
                        )))?;
                        let pixels = get_screen_data().bytes;
                        if matches!(name, "arrival" | "entry") {
                            let image = get_screen_data();
                            let p = image.get_pixel(20, image.height as u32 / 2);
                            anyhow::ensure!(
                                p.b > 0.03 && p.g > 0.03 && p.b > p.r,
                                "Missing Fortress sky in {name}: {p:?}"
                            );
                        }
                        if !optimized {
                            reference = pixels;
                        } else {
                            let changed = reference
                                .iter()
                                .zip(&pixels)
                                .filter(|(a, b)| a != b)
                                .count();
                            println!("Fortress {name} optimized difference: {changed} channels");
                            anyhow::ensure!(
                                reference
                                    .iter()
                                    .zip(&pixels)
                                    .all(|(&a, &b)| a.abs_diff(b) <= 1),
                                "Fortress visibility regression in {name}"
                            );
                        }
                    }
                    next_frame().await;
                }
            }
        }
        Ok(())
    }
    /// Light the map's named groups at these levels: every lightmap page a changed one falls on is
    /// put together again, and every surface lit by vertex coloured again. The lights add up, as the
    /// maps' own vertex colours show; that a page's do too is assumed.
    pub fn light_groups(&mut self, levels: &[f32]) {
        if levels.len() != self.group_levels.len() || levels == self.group_levels {
            return;
        }
        let changed = levels.iter().zip(&self.group_levels).map(|(a, b)| a != b).collect::<Vec<_>>();
        self.group_levels.copy_from_slice(levels);
        const PAGE: usize = 128;
        let groups = &self.map.light_groups;
        let dirty = groups.patches.iter().filter(|p| p.lights.iter().any(|l| changed[l.0])).map(|p| p.at.0).collect::<std::collections::BTreeSet<_>>();
        for page in dirty {
            let base = &self.map.lightmaps[page * PAGE * PAGE * 3..][..PAGE * PAGE * 3];
            let mut image = Image { bytes: base.chunks_exact(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(), width: PAGE as u16, height: PAGE as u16 };
            for patch in groups.patches.iter().filter(|p| p.at.0 == page) {
                for y in 0..patch.size.1 {
                    for x in 0..patch.size.0 {
                        let to = ((patch.at.2 + y) * PAGE + patch.at.1 + x) * 4;
                        let light = patch.lights.iter().map(|&(g, p, px, py)| levels[g] * rgb(&groups.pages[(p * PAGE * PAGE + (py + y) * PAGE + px + x) * 3..])).sum::<Vec3>();
                        let base = [image.bytes[to], image.bytes[to + 1], image.bytes[to + 2]];
                        image.bytes[to..to + 3].copy_from_slice(&crate::bsp::add_light(base, light));
                    }
                }
            }
            let columns = self.atlas_grid.x as usize;
            self.atlas.update_part(&image, (page % columns * PAGE) as i32, (page / columns * PAGE) as i32, PAGE as i32, PAGE as i32);
        }
        for &(i, batch, first) in &self.group_vertices {
            let lit = &self.map.light_groups.vertices[i];
            if !lit.lights.iter().any(|l| changed[l.0]) {
                continue;
            }
            let surface = &self.map.surfaces[lit.surface];
            for (k, base) in lit.base.iter().enumerate() {
                let light = lit.lights.iter().map(|(g, colors)| levels[*g] * rgb(&colors[k])).sum::<Vec3>();
                self.map.vertices[surface.first_vertex + k].color[..3].copy_from_slice(&crate::bsp::add_light(*base, light));
            }
            let batch = &mut self.batches[batch];
            for (k, v) in self.map.triangulate(surface).0.iter().enumerate() {
                let color = doubled(v.color);
                batch.base[first + k].color = color;
                batch.mesh.vertices[first + k].color = color;
            }
        }
    }
    fn bind_atlas(&self) {
        // Extra sampler bindings are read when Macroquad flushes, unlike copied
        // per-draw uniforms. Finish an older scene before changing shared samplers.
        unsafe {
            get_internal_gl().flush();
        }
        for material in &self.bound_materials {
            material.set_texture("LightAtlas", self.atlas.clone());
            material.set_uniform("AtlasGrid", self.atlas_grid);
            material.set_texture(
                "SkyBackdrop",
                self.sky_backdrop.as_ref().unwrap_or(&self.atlas).clone(),
            );
            material.set_uniform(
                "SkySize",
                self.sky_backdrop
                    .as_ref()
                    .map_or(Vec2::ONE, |t| vec2(t.width(), t.height())),
            );
            material.set_uniform(
                "SkyFade",
                if self.sky_backdrop.is_some() {
                    1_f32
                } else {
                    0_f32
                },
            );
        }
    }
    pub fn draw_with_particles(
        &mut self,
        camera: Vec3,
        direction: Vec3,
        time: f32,
        fullbright: bool,
        transforms: &[(usize, Vec3, Quat)],
        particles: &crate::particles::Steam,
    ) {
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        let mut context = DrawContext {
            fade: 1.,
            enabled: self.optimize,
            required_pvs: self.sky_backdrop.is_some(),
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        particles.prepare_draw(camera, &self.atmosphere);
        let mut order = Vec::new();
        for (i, b) in self
            .batches
            .iter()
            .enumerate()
            .filter(|(_, b)| b.transparent())
        {
            let transform = b.model.and_then(|i| find_transform(transforms, i));
            if b.model.is_some() && transform.is_none() {
                continue;
            }
            let center = transform.map_or(b.center, |(_, p, r)| *p + *r * b.center);
            order.push(((center - camera).dot(direction), false, i));
        }
        order.extend(
            particles
                .depths(camera, direction)
                .map(|(i, d)| (d, true, i)),
        );
        if !crate::render_fx::active() {
            order.sort_by(|a, b| b.0.total_cmp(&a.0));
        }
        for (_, particle, i) in order {
            if particle {
                particles.draw_one(i, camera, direction);
            } else {
                let b = &mut self.batches[i];
                let transform = b.model.and_then(|i| find_transform(transforms, i));
                draw_batch(
                    b,
                    &self.materials,
                    camera,
                    time,
                    transform,
                    Vec3::ZERO,
                    false,
                    &mut context,
                );
            }
        }
        gl_use_default_material();
        self.stats.batches += context.stats.batches;
        self.stats.culled += context.stats.culled;
        self.stats.triangles += context.stats.triangles;
        self.stats.detail_saved += context.stats.detail_saved;
        self.stats.draws += context.stats.draws;
    }
    pub fn load(assets: &mut Assets, name: &str) -> Result<Self> {
        Self::load_for(assets, name, Default::default())
    }
    pub fn load_for(
        assets: &mut Assets,
        name: &str,
        difficulty: crate::games::alice::powerups::Difficulty,
    ) -> Result<Self> {
        let mut map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)
            .with_context(|| format!("Loading {name}"))?;
        map.difficulty = difficulty;
        let world = World::from_bsp(&map)?;
        Self::from_parts(assets, name, map, world)
    }
    /// The window half of loading a scene, for a map and collision that `campaign::load_visit`
    /// already built (with the difficulty applied) so that the viewer and a headless route share
    /// one copy of them.
    pub fn from_parts(assets: &mut Assets, name: &str, map: Bsp, world: World) -> Result<Self> {
        crate::lighting::load_art(assets)?;
        let specs = texture::read_materials(assets)?;
        let atmosphere = Atmosphere::load(assets, name, &map, &specs)?;
        let count = map.lightmaps.len() / 49152;
        let light_groups = map.light_groups.names.len();
        let mut group_vertices = Vec::new();
        let cols = 8usize;
        let rows = count.div_ceil(cols).max(1);
        anyhow::ensure!(rows * 128 <= 8192, "Lightmap atlas too large");
        let mut atlas = vec![255u8; cols * 128 * rows * 128 * 4];
        for i in 0..count {
            for y in 0..128 {
                for x in 0..128 {
                    let src = i * 49152 + (y * 128 + x) * 3;
                    let dst = ((i / cols * 128 + y) * cols * 128 + i % cols * 128 + x) * 4;
                    atlas[dst..dst + 3].copy_from_slice(&map.lightmaps[src..src + 3]);
                }
            }
        }
        let atlas = Texture2D::from_rgba8((cols * 128) as u16, (rows * 128) as u16, &atlas);
        atlas.set_filter(FilterMode::Linear);
        let fallback = Texture2D::from_rgba8(
            2,
            2,
            &[
                120, 80, 135, 255, 65, 48, 80, 255, 65, 48, 80, 255, 120, 80, 135, 255,
            ],
        );
        let white = Texture2D::from_rgba8(1, 1, &[255; 4]);
        let mut models = vec![0usize];
        // Alice draws a map model only once a controller owns it. Other games draw them all.
        if crate::games::active().id != crate::games::GameId::Alice {
            models = (0..map.models.len()).collect();
        }
        for e in &map.entities {
            if e.get("classname")
                .is_some_and(|c| c == "func_rotatingdoor" || c == "func_door" || c == "func_rope")
                || (name == "skool1"
                    && (crate::games::alice::interaction::school_platform(e).is_some()
                        || crate::games::alice::school::supported_inline(e)
                        || crate::games::alice::school::theatre_picture(e)))
                || (name == "skool2" && (crate::games::alice::gym::supported(e) || crate::games::alice::school2::supported(e)))
                || (name == "gvillage" && crate::games::alice::village::supported(e))
                || (name == "fortress1" && crate::games::alice::fortress::supported(e))
                || (name == "fortress2" && crate::games::alice::beyond::supported(e))
                || (name == "potears1" && crate::games::alice::pool::supported(e))
                || (name == "pandemonium" && crate::games::alice::pandemonium::supported(e))
                || (name == "potears3" && crate::games::alice::duchess::supported(e))
                || crate::games::alice::levels::owns_submodel(name, e)
            {
                if let Some(i) = e
                    .get("model")
                    .and_then(|s| s.strip_prefix('*'))
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|&i| i < map.models.len())
                {
                    models.push(i);
                }
            }
        }
        models.sort();
        models.dedup();
        let mut cache = BTreeMap::<String, Texture2D>::new();
        let mut missing = Vec::new();
        let mut batches = Vec::<Batch>::new();
        let camera_portals = camera_portal::load(assets, name, &map, &world, &specs)?;
        let mut groups = BTreeMap::<(usize, usize), usize>::new();
        let sky_origin = crate::sky::origin(assets, name, &map)?;
        let mut sky_motions = crate::games::alice::sky_sequence::motions(assets, &map, name)?;
        for model in models {
            if world.traversal.ropes.iter().any(|r| r.model == model) {
                continue;
            }
            for si in map.models[model].surfaces.clone() {
                if camera_portals.iter().any(|p| p.surface == si) {
                    continue;
                }
                let surface = &map.surfaces[si];
                let shader = &map.shaders[surface.shader];
                let spec = specs.get(&shader.name.to_ascii_lowercase());
                if ![1, 2, 3, crate::bsp::TERRAIN].contains(&surface.kind)
                    || shader.flags & 0x80 != 0
                    || spec.is_some_and(|s| s.hidden)
                {
                    continue;
                }
                let (vertices, mut indices) = map.triangulate(surface);
                if indices.is_empty() {
                    continue;
                }
                if surface.kind == crate::bsp::TERRAIN {
                    wind_by_normals(&vertices, &mut indices);
                }
                let min = vertices
                    .iter()
                    .fold(Vec3::splat(f32::INFINITY), |p, v| p.min(v.position));
                let max = vertices
                    .iter()
                    .fold(Vec3::splat(f32::NEG_INFINITY), |p, v| p.max(v.position));
                let exterior = crate::sky::fortress_exterior(name, model, &shader.name, min, max);
                let portal = exterior || spec.is_some_and(|s| s.portal_sky);
                let sky = exterior || shader.flags & 4 != 0 || spec.is_some_and(|s| s.sky);
                let separate = sky
                    || spec.is_some_and(|s| {
                        s.transparent
                            || s.deforms.iter().any(crate::materials::Deform::moves_vertices)
                            || s.stages.first().is_some_and(|s| s.blend != Blend::Opaque)
                    });
                let existing = groups
                    .get(&(model, surface.shader))
                    .copied()
                    .filter(|_| !separate)
                    .filter(|&i| {
                        batches[i].mesh.vertices.len() + vertices.len() < 60000
                            && batches[i].mesh.indices.len() + indices.len() < 180000
                    });
                let bi = if let Some(i) = existing {
                    i
                } else {
                    let mut layers = load_layers(
                        assets,
                        &shader.name,
                        spec,
                        &specs,
                        &mut cache,
                        &fallback,
                        &white,
                        &mut missing,
                    )?;
                    let sky_box = sky_pictures(assets, spec, &mut cache);
                    let box_alone = sky_box.is_some() && spec.is_some_and(|s| s.stages.is_empty());
                    if box_alone || (sky && portal && sky_origin.is_some()) {
                        layers = vec![Layer {
                            spec: Stage {
                                blend: Blend::Invisible,
                                ..Default::default()
                            },
                            textures: vec![white.clone()],
                            material: 7,
                            lit: false,
                        }];
                    }
                    let i = batches.len();
                    batches.push(Batch {
                        sky_box,
                        live: None,
                        name: String::new(),
                        overlay: false,
                normals_ready: false,
                        face_side: shown_side(spec, false),
                        motion: None,
                        full_indices: Vec::new(),
                        parts: Vec::new(),
                        bounds: (Vec3::ZERO, Vec3::ZERO),
                        detail: Vec::new(),
                        animation: None,
                        mesh: Mesh {
                            vertices: Vec::new(),
                            indices: Vec::new(),
                            texture: None,
                        },
                        base: Vec::new(),
                        normals: Vec::new(),
                        deforms: spec.map(|s| s.deforms.clone()).unwrap_or_default(),
                        sky,
                        portal,
                        layers,
                        center: Vec3::ZERO,
                        model: if model == 0 { None } else { Some(model) },
                    });
                    // Per-face sky overrides must never absorb later opaque
                    // faces that happen to use the same black material.
                    if !separate {
                        groups.insert((model, surface.shader), i);
                    }
                    i
                };
                let batch = &mut batches[bi];
                if model == 0 {
                    batch.parts.push(Part {
                        face: si,
                        indices: batch.mesh.indices.len()..batch.mesh.indices.len() + indices.len(),
                        min,
                        max,
                    });
                }
                let offset = batch.mesh.vertices.len() as u16;
                if let Some(i) = map.light_groups.vertices.iter().position(|v| v.surface == si) {
                    group_vertices.push((i, bi, offset as usize));
                }
                batch.normals.extend(vertices.iter().map(|v| v.normal));
                // Lightmaps are drawn at twice their stored value (the games' overbright). Baked
                // vertex lighting is stored the same way and needs the same doubling to match.
                let overbright = surface.lightmap < 0
                    && crate::games::active().id != crate::games::GameId::Alice;
                batch.mesh.vertices.extend(vertices.iter().map(|v| Vertex {
                    position: v.position,
                    uv: v.uv,
                    color: if overbright { doubled(v.color) } else { v.color },
                    normal: vec4(
                        v.light_uv.x,
                        v.light_uv.y,
                        (surface.lightmap + 1).max(0) as f32,
                        0.,
                    ),
                }));
                batch
                    .mesh
                    .indices
                    .extend(indices.iter().map(|i| i + offset));
            }
        }
        // The brush supplies the climbing bounds, never the rope's visible width.
        let rope_shapes: Vec<_> = world
            .traversal
            .ropes
            .iter()
            .map(crate::rope::Strand::new)
            .collect();
        for (rope, shape) in world.traversal.ropes.iter().zip(&rope_shapes) {
            let m = &map.models[rope.model];
            let skin = m
                .surfaces
                .clone()
                .next()
                .map(|i| map.shaders[map.surfaces[i].shader].name.as_str())
                .unwrap_or("models/vine/skin01.tga");
            let image = texture::resolve(assets, skin, &specs)
                .or_else(|| texture::resolve(assets, "models/vine/skin01.tga", &specs))
                .and_then(|path| texture::decode(assets, &path).ok())
                .map(upload)
                .unwrap_or_else(|| white.clone());
            let vertices = shape.vertices(rope.origin, Quat::IDENTITY);
            let count = vertices.len();
            batches.push(Batch {
                sky_box: None,
                live: None,
                name: String::new(),
                overlay: false,
                normals_ready: false,
                face_side: crate::materials::FaceSide::Both,
                motion: None,
                full_indices: Vec::new(),
                parts: Vec::new(),
                bounds: (Vec3::ZERO, Vec3::ZERO),
                detail: Vec::new(),
                animation: None,
                mesh: Mesh {
                    vertices,
                    indices: shape.indices(),
                    texture: None,
                },
                base: Vec::new(),
                normals: vec![Vec3::Z; count],
                deforms: Vec::new(),
                sky: false,
                portal: false,
                layers: vec![Layer {
                    spec: Stage::default(),
                    textures: vec![image],
                    material: 0,
                    lit: true,
                }],
                center: Vec3::ZERO,
                model: Some(rope.model),
            });
        }
        let mut sky_props = Vec::new();
        let mut clip_models = BTreeMap::new();
        let decoration_start = batches.len();
        let decorations = crate::decorations::Catalog::load(assets, &map, name)?;
        println!("Decorations {name}: {} placements, {} baked duplicates avoided, {} scripted props deferred", decorations.placements.len(), decorations.baked, decorations.deferred.len());
        for placement in decorations.placements.iter().filter(|p| !p.live) {
            if let Some(id) = placement.parent {
                clip_models.insert(id, placement.name.clone());
            }
            let motion = map.entities[placement.entity].get("targetname").and_then(|n| sky_motions.get(n)).cloned();
            for batch in placement_batches(assets, placement, motion, &specs, &mut cache, &fallback, &white, &mut missing)? {
                if placement.sky && sky_origin.is_some() {
                    sky_props.push(batch);
                } else {
                    batches.push(batch);
                }
            }
        }
        for batch in &mut batches {
            batch.full_indices = batch.mesh.indices.clone();
            if batch.animation.is_none() {
                batch.bounds = batch.mesh.vertices.iter().map(|v| v.position).fold(
                    (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                    |(a, b), p| (a.min(p), b.max(p)),
                );
            }
            batch.base = batch.mesh.vertices.clone();
            batch.center =
                batch.base.iter().map(|v| v.position).sum::<Vec3>() / batch.base.len() as f32;
        }
        missing.sort();
        missing.dedup();
        let triangles = batches.iter().map(|b| b.mesh.indices.len() / 3).sum();
        let animated = batches
            .iter()
            .filter(|b| {
                b.layers
                    .iter()
                    .any(|l| l.spec.images.len() > 1 || !l.spec.mods.is_empty())
            })
            .count();
        let mut materials = (0..BLEND_COUNT)
            .map(|i| {
                world_material(
                    if i < 9
                        || batches
                            .iter()
                            .chain(&sky_props)
                            .any(|b| b.layers.iter().any(|l| l.material % BLEND_COUNT == i))
                    {
                        i
                    } else {
                        0
                    },
                )
            })
            .collect::<Result<Vec<_>>>()?;
        for i in BLEND_COUNT..BLEND_COUNT * 2 {
            // Equal-depth variants only consume slots if an actual layer uses one.
            materials.push(
                if batches
                    .iter()
                    .chain(&sky_props)
                    .any(|b| b.layers.iter().any(|l| l.material == i))
                {
                    world_material(i)?
                } else {
                    materials[i % BLEND_COUNT].clone()
                },
            );
        }
        let mut bound_materials = Vec::new();
        for material in &materials {
            if !bound_materials.iter().any(|m| Rc::ptr_eq(m, material)) {
                bound_materials.push(material.clone());
            }
        }
        println!("Loaded {name}: {triangles} triangles, {} batches, {animated} animated batches, {} fog volumes, distance fog {}, {} fallback images",batches.len(),atmosphere.volumes.len(),atmosphere.distance.w,missing.len());
        Ok(Self {
            camera_portals,
            rope_shapes,
            optimize: true,
            stats: DrawStats::default(),
            map,
            world,
            atmosphere,
            batches,
            decoration_start,
            materials,
            bound_materials,
            atlas,
            atlas_grid: vec2(cols as f32, rows as f32),
            group_levels: vec![0.; light_groups],
            group_vertices,
            missing,
            triangles,
            sky_origin,
            sky_marker: None,
            sky_rotation: crate::sky::rotation(name),
            sky_motion: sky_motions.remove("skycamera01"),
            sky_props,
            sky_backdrop: (name == "fortress1")
                .then(|| Texture2D::from_rgba8(1, 1, &[0, 0, 0, 255])),
            bank: Some(Bank { specs, cache, fallback, white }),
            clip_models,
            fades: Vec::new(),
            beams: Vec::new(),
            beam_layers: BTreeMap::new(),
            effect_layers: BTreeMap::new(),
        })
    }
    /// A script told a prop with vertex animation to play a clip.
    pub fn play_vertex_clip(&mut self, assets: &mut Assets, id: usize, clip: &str, time: f32, looping: bool) -> bool {
        let batch_id = crate::arena::script::world::PLACED_BASE + id;
        let Some(path) = self.clip_models.get(&batch_id).cloned() else { return false };
        let Some(model) = crate::arena::models::vertex_clip(assets, &path, clip) else { return false };
        for surface in model.surfaces {
            let frames = Rc::new(surface.frames);
            for batch in self.batches.iter_mut().filter(|b| b.model == Some(batch_id)) {
                let Some(animation) = &mut batch.animation else {
                    continue;
                };
                if batch.name == surface.name && frames.first().is_some_and(|f| f.len() == animation.positions[0].len()) {
                    animation.positions = frames.clone();
                    animation.frame_time = model.frame_time;
                    animation.start = time;
                    animation.looping = looping;
                }
            }
        }
        true
    }
    /// Mark one entity's surfaces as drawn over everything.
    pub fn set_overlay(&mut self, id: usize) {
        let model = Some(crate::arena::script::world::PLACED_BASE + id);
        for batch in self.batches.iter_mut().filter(|b| b.model == model) {
            batch.overlay = true;
        }
    }
    /// What goes over the finished view, on a clean depth buffer.
    pub fn draw_overlay(&mut self, camera: Vec3, time: f32, fullbright: bool, transforms: &[(usize, Vec3, Quat)]) {
        if !self.batches.iter().any(|b| b.overlay) {
            return;
        }
        clear_view_depth();
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        let mut context = DrawContext {
            fade: 1.,
            enabled: false,
            required_pvs: false,
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        for pass in [false, true] {
            for batch in self.batches.iter_mut().filter(|b| b.overlay && b.transparent() == pass) {
                let t = batch.model.and_then(|i| find_transform(transforms, i));
                if t.is_some() {
                    draw_batch(batch, &self.materials, camera, time, t, Vec3::ZERO, false, &mut context);
                }
            }
        }
        gl_use_default_material();
    }
    /// Load a beam shader's layers, falling back to `transport`, before `beams` names it.
    pub fn prepare_beam(&mut self, assets: &mut Assets, shader: &str) {
        if self.beam_layers.contains_key(shader) {
            return;
        }
        let Some(bank) = &mut self.bank else { return };
        let name = if bank.specs.contains_key(shader) { shader } else { "transport" };
        let spec = bank.specs.get(name).cloned();
        let layers = spec.as_ref().and_then(|spec| {
            load_layers(assets, name, Some(spec), &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing).ok()
        });
        if let Some(layers) = &layers {
            let mut fresh = false;
            for layer in layers {
                let slot = layer.material;
                let base = slot % BLEND_COUNT;
                let stand_in = if slot >= BLEND_COUNT { base } else { 0 };
                if slot != stand_in && Rc::ptr_eq(&self.materials[slot], &self.materials[stand_in]) {
                    if let Ok(material) = world_material(slot) {
                        self.bound_materials.push(material.clone());
                        self.materials[slot] = material;
                        fresh = true;
                    }
                }
            }
            if fresh {
                self.bind_atlas();
            }
        }
        self.beam_layers.insert(shader.to_owned(), layers);
    }
    /// Whether the game's shaders define this one.
    pub fn has_shader(&self, name: &str) -> bool {
        self.bank.as_ref().is_some_and(|b| b.specs.contains_key(name))
    }
    /// Weapon effects: sprites and beams, each drawn in its own shader. They join the sorted
    /// transparent queue, where quads sharing a shader layer go out in one draw. A sprite is its
    /// image's size times its scale, facing the view unless it lies flat.
    pub fn draw_effects(&mut self, assets: &mut Assets, eye: Vec3, forward: Vec3, time: f32, draws: &[crate::arena::script::fx::Draw]) {
        use crate::arena::script::fx::Shape;
        if draws.is_empty() {
            return;
        }
        let right = forward.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::Y);
        let up = right.cross(forward).normalize_or_zero();
        let mut order = (0..draws.len()).filter(|&i| !draws[i].shader.is_empty()).collect::<Vec<_>>();
        order.sort_by(|a, b| draws[*a].shader.cmp(&draws[*b].shader));
        for group in order.chunk_by(|a, b| draws[*a].shader == draws[*b].shader) {
            let shader = draws[group[0]].shader.clone();
            if !self.effect_layers.contains_key(&shader) {
                let layers = self.bank.as_mut().and_then(|bank| {
                    let spec = bank.specs.get(&shader).cloned();
                    let layers = load_layers(assets, &shader, spec.as_ref(), &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing).ok()?;
                    // A shader with no image found at all draws nothing rather than a grey square.
                    (spec.is_some() || !self.missing.last().is_some_and(|m| *m == shader)).then_some(layers)
                });
                self.effect_layers.insert(shader.clone(), layers);
            }
            let Some(Some(layers)) = self.effect_layers.get(&shader) else { continue };
            let Some(first) = layers.first().and_then(|l| l.textures.first()) else { continue };
            let image = vec2(first.width(), first.height());
            // As many to a mesh as its 16-bit indices reach.
            let mut rest = group;
            while !rest.is_empty() {
                let mut size = 0;
                let count = rest.iter().take_while(|&&i| {
                    size += match &draws[i].shape {
                        Shape::Piece { piece, surface, .. } => piece.surfaces[*surface].vertices.len(),
                        _ => 4,
                    };
                    size <= 64000
                });
                let (chunk, later) = rest.split_at(count.count().max(1));
                rest = later;
                let solid = chunk.iter().all(|&i| matches!(draws[i].shape, Shape::Piece { .. }));
                let mut vertices = Vec::with_capacity(chunk.len() * 4);
                let mut indices = Vec::with_capacity(chunk.len() * 6);
                let mut tinted = false;
                for &i in chunk {
                    let d = &draws[i];
                    tinted |= d.color[0] < 255 || d.color[1] < 255 || d.color[2] < 255;
                    if let Shape::Piece { piece, surface, at, turn, scale } = &d.shape {
                        let (look, base) = (&piece.surfaces[*surface], vertices.len() as u16);
                        vertices.extend(look.vertices.iter().map(|(p, uv)| Vertex { position: *at + *turn * (*p * *scale), uv: *uv, normal: Vec4::ZERO, color: d.color }));
                        indices.extend(look.indices.iter().map(|i| base + i));
                        continue;
                    }
                    let corners = match d.shape {
                        Shape::Sprite { center, scale, absolute, roll, facing } => {
                            let (r, u) = match facing {
                                Some(n) => {
                                    let r = n.cross(Vec3::Z).try_normalize().unwrap_or(Vec3::X);
                                    (r, r.cross(n).normalize_or_zero())
                                }
                                None => (right, up),
                            };
                            let (sin, cos) = roll.to_radians().sin_cos();
                            let (r, u) = (r * cos + u * sin, u * cos - r * sin);
                            let half = if absolute { Vec2::splat(scale * 0.5) } else { image * scale * 0.5 };
                            let (r, u) = (r * half.x, u * half.y);
                            [center - r + u, center + r + u, center + r - u, center - r - u]
                        }
                        Shape::Beam { from, to, width } => {
                            let side = (to - from).cross(eye - (from + to) * 0.5).try_normalize().unwrap_or(up) * (width * 0.5);
                            [from + side, to + side, to - side, from - side]
                        }
                        Shape::Streak { tail, head, width } => {
                            let side = (head - tail).cross(eye - (tail + head) * 0.5).try_normalize().unwrap_or(up) * (width * 0.5);
                            [tail - side, tail + side, head + side, head - side]
                        }
                        Shape::Quad { corners } => corners,
                        Shape::Piece { .. } => unreachable!("drawn above"),
                    };
                    let base = vertices.len() as u16;
                    for (corner, uv) in corners.into_iter().zip([vec2(0., 0.), vec2(1., 0.), vec2(1., 1.), vec2(0., 1.)]) {
                        vertices.push(Vertex { position: corner, uv, normal: Vec4::ZERO, color: d.color });
                    }
                    indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
                }
                let mut passes = Vec::new();
                for layer in layers {
                    let mut stage = layer.spec.clone();
                    // Additive layers fade by their vertex alpha, as the effect's opacity.
                    if stage.blend == Blend::Add {
                        stage.blend = Blend::AlphaAdd;
                    }
                    stage.depth_write &= solid;
                    // A solid model's own light and colours aren't its owner's to change.
                    let own_colours = solid && (stage.diffuse || stage.identity || stage.rgb.is_some() || stage.constant_rgb.is_some());
                    // One that brightens what is behind it (`GL_DST_COLOR GL_ONE`) takes no notice of
                    // alpha, so it fades by its colour.
                    let brightens = stage.blend == Blend::ColorAdd;
                    let tinted = (tinted && !own_colours) || brightens;
                    let mut mesh = Mesh { vertices: vertices.clone(), indices: indices.clone(), texture: Some(layer.textures[layer.spec.frame(time)].clone()) };
                    for v in &mut mesh.vertices {
                        let view = (eye - v.position).normalize_or_zero();
                        v.uv = layer.spec.view_uv(v.uv, v.position, Vec3::Z, eye, time);
                        let own = layer.spec.opacity(Vec3::Z, view, v.color[3]);
                        let alpha = if layer.spec.vertex_alpha { own } else { own * v.color[3] as f32 / 255. };
                        v.color[3] = (alpha * 255.) as u8;
                        if brightens {
                            let base = if own_colours { [255; 4] } else { v.color };
                            for c in 0..3 {
                                v.color[c] = (base[c] as f32 * alpha.clamp(0., 1.)) as u8;
                            }
                        }
                    }
                    if let Ok(pass) = crate::render_fx::pass(mesh, &stage, false, tinted, Default::default()) {
                        passes.push(pass);
                    }
                }
                crate::render_fx::submit(passes, true);
            }
        }
    }
    /// Each blend takes a pipeline, and only so many are allowed, so a level builds just the ones
    /// it uses. A character or a model made in play can bring one the level had no use for.
    /// True when one was built.
    fn ready_materials(materials: &mut [Rc<Material>], bound: &mut Vec<Rc<Material>>, layers: &[Layer]) -> bool {
        let mut fresh = false;
        for layer in layers {
            let slot = layer.material;
            let base = slot % BLEND_COUNT;
            let stand_in = if slot >= BLEND_COUNT { base } else { 0 };
            if slot != stand_in && Rc::ptr_eq(&materials[slot], &materials[stand_in]) {
                match world_material(slot) {
                    Ok(material) => {
                        bound.push(material.clone());
                        materials[slot] = material;
                        fresh = true;
                    }
                    Err(error) => println!("Blend {slot}: {error:#}"),
                }
            }
        }
        fresh
    }
    /// Batches for a model with no skeleton made in play, drawn wherever the world says its
    /// entity stands.
    pub fn add_prop(&mut self, assets: &mut Assets, placement: &crate::decorations::Placement) {
        let Some(bank) = &mut self.bank else { return };
        let batches = match placement_batches(assets, placement, None, &bank.specs, &mut bank.cache, &bank.fallback, &bank.white, &mut self.missing) {
            Ok(batches) => batches,
            Err(error) => {
                println!("Model {}: {error:#}", placement.name);
                return;
            }
        };
        if let Some(id) = placement.parent {
            self.clip_models.insert(id, placement.name.clone());
        }
        let mut fresh = false;
        for batch in &batches {
            fresh |= Self::ready_materials(&mut self.materials, &mut self.bound_materials, &batch.layers);
        }
        self.batches.extend(batches);
        if fresh {
            self.bind_atlas();
        }
    }
    /// Batches for a character, drawn wherever the world says entity `id` stands. The handles
    /// are for its body to write its vertices into.
    pub fn add_live(
        &mut self,
        assets: &mut Assets,
        id: usize,
        rig: &crate::arena::actors::rig::Rig,
    ) -> Vec<crate::arena::actors::LiveHandle> {
        let mut handles = Vec::new();
        let mut fresh_material = false;
        // A change of model: the body it had would stay, still in its last pose, inside the new one.
        let model = crate::arena::script::world::PLACED_BASE + id;
        self.batches.retain(|b| b.live.is_none() || b.model != Some(model));
        let Some(bank) = &mut self.bank else { return handles };
        for &index in &rig.drawn {
            let surface = &rig.skeleton.surfaces[index];
            let handle = Rc::new(std::cell::RefCell::new(crate::arena::actors::LiveSurface {
                positions: Vec::new(),
                min: Vec3::ZERO,
                max: Vec3::ZERO,
            }));
            handles.push(handle.clone());
            let Some(skin) = rig.skins.get(&surface.name).or_else(|| rig.skins.get("all")) else { continue };
            let skin = skin.to_ascii_lowercase();
            let name = if bank.specs.contains_key(&skin) || skin.contains('/') {
                skin
            } else {
                format!("{}/{skin}", rig.dir)
            };
            let spec = bank
                .specs
                .get(&name)
                .or_else(|| bank.specs.get(name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s)))
                .cloned();
            let layers = match load_layers(
                assets,
                &name,
                spec.as_ref(),
                &bank.specs,
                &mut bank.cache,
                &bank.fallback,
                &bank.white,
                &mut self.missing,
            ) {
                Ok(layers) => layers,
                Err(error) => {
                    println!("Skin {name}: {error:#}");
                    continue;
                }
            };
            let vertices = surface
                .vertices
                .iter()
                .map(|v| Vertex { position: Vec3::ZERO, uv: v.uv, color: [255; 4], normal: Vec4::ZERO })
                .collect::<Vec<_>>();
            fresh_material |= Self::ready_materials(&mut self.materials, &mut self.bound_materials, &layers);
            self.batches.push(Batch {
                sky_box: None,
                name: surface.name.clone(),
                overlay: false,
                normals_ready: false,
                live: Some(handle),
                face_side: shown_side(spec.as_ref(), false),
                motion: None,
                full_indices: surface.indices.clone(),
                parts: Vec::new(),
                bounds: (Vec3::ZERO, Vec3::ZERO),
                detail: Vec::new(),
                animation: None,
                base: vertices.clone(),
                normals: vec![Vec3::Z; vertices.len()],
                mesh: Mesh { vertices, indices: surface.indices.clone(), texture: None },
                deforms: spec.map(|s| s.deforms).unwrap_or_default(),
                sky: false,
                portal: false,
                layers,
                center: Vec3::ZERO,
                model: Some(model),
            });
        }
        if fresh_material {
            self.bind_atlas();
        }
        handles
    }
    pub fn update_ropes(
        &mut self,
        dt: f32,
        hand: Option<(usize, Vec3)>,
        transforms: &[(usize, Vec3, Quat)],
    ) {
        for shape in &mut self.rope_shapes {
            shape.update(
                dt,
                hand.filter(|h| h.0 == shape.model).map(|h| h.1),
                &self.world,
            );
            let Some((_, origin, rotation)) = transforms.iter().find(|t| t.0 == shape.model) else {
                continue;
            };
            if let Some(batch) = self
                .batches
                .iter_mut()
                .find(|b| b.model == Some(shape.model))
            {
                batch.base = shape.vertices(*origin, *rotation);
                batch.bounds = batch.base.iter().fold(
                    (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                    |(lo, hi), v| (lo.min(v.position), hi.max(v.position)),
                );
                batch.center = (batch.bounds.0 + batch.bounds.1) * 0.5;
            }
        }
    }
    pub fn draw(
        &mut self,
        camera: Vec3,
        time: f32,
        fullbright: bool,
        transparent: bool,
        transforms: &[(usize, Vec3, Quat)],
    ) {
        let _profile = crate::frame_profile::span("world_draw");
        self.bind_atlas();
        let cluster = self.map.visibility.cluster(camera, &self.map.planes);
        if !transparent {
            self.stats = DrawStats { cluster, ..Default::default() };
        }
        let mut context = DrawContext {
            fade: 1.,
            enabled: self.optimize,
            // Fortress's expanded sky shell no longer occludes disconnected
            // rooms. Their authored PVS is required even in the uncapped
            // diagnostic baseline; only optional frustum/LOD work is toggled.
            required_pvs: self.sky_backdrop.is_some(),
            faces: self.map.visibility.faces(cluster),
            cluster,
            visibility: &self.map.visibility,
            stats: DrawStats::default(),
        };
        if !transparent {
            if let Some(origin) = self.sky_origin {
                // A portal must stay in its own visibility set, even in the
                // profiling baseline: otherwise unrelated offstage rooms leak
                // through the sky. The world pass remains independently toggled.
                context.enabled = true;
                let cluster = self.map.visibility.cluster(origin, &self.map.planes);
                context.cluster = cluster;
                context.faces = self.map.visibility.faces(cluster);
                // Portal scene uses the view rotation but its authored fixed origin.
                // Translating geometry is equivalent and preserves the caller's projection.
                let offset = camera - origin;
                let r = (self.sky_rotation
                    * self
                        .sky_motion
                        .as_ref()
                        .map_or(Quat::IDENTITY, |m| m.transform(time).1))
                .inverse();
                let sky_transform = (0, origin - r * origin, r);
                let plain = Atmosphere::default();
                for m in &self.bound_materials {
                    plain.apply(m, camera);
                    // Alice paints its skies; Elite Force II lights its sky rooms normally.
                    let unlit = fullbright || crate::games::active().id == crate::games::GameId::Alice;
                    m.set_uniform("Fullbright", unlit as i32 as f32);
                    m.set_uniform("SkyFade", 0_f32);
                }
                for b in self
                    .batches
                    .iter_mut()
                    .filter(|b| !b.sky && b.model.is_none() && !b.transparent())
                {
                    draw_batch(
                        b,
                        &self.materials,
                        camera,
                        time,
                        Some(&sky_transform),
                        offset,
                        true,
                        &mut context,
                    );
                }
                for b in self.sky_props.iter_mut().filter(|b| !b.transparent()) {
                    draw_batch(
                        b,
                        &self.materials,
                        camera,
                        time,
                        Some(&sky_transform),
                        offset,
                        true,
                        &mut context,
                    );
                }
                let entities = self.sky_entities(transforms, cluster, &sky_transform);
                let pvs = (context.enabled, context.required_pvs);
                // Already tested against the sky room's visibility where they really stand.
                (context.enabled, context.required_pvs) = (false, false);
                for (i, t) in &entities {
                    if self.batches[*i].transparent() {
                        continue;
                    }
                    draw_batch(&mut self.batches[*i], &self.materials, camera, time, Some(t), offset, true, &mut context);
                }
                (context.enabled, context.required_pvs) = pvs;
                depth_read_only(|| {
                    for b in self
                        .batches
                        .iter_mut()
                        .filter(|b| !b.sky && b.model.is_none() && b.transparent())
                    {
                        draw_batch(
                            b,
                            &self.materials,
                            camera,
                            time,
                            Some(&sky_transform),
                            offset,
                            true,
                            &mut context,
                        );
                    }
                    for b in self.sky_props.iter_mut().filter(|b| b.transparent()) {
                        draw_batch(
                            b,
                            &self.materials,
                            camera,
                            time,
                            Some(&sky_transform),
                            offset,
                            true,
                            &mut context,
                        );
                    }
                    (context.enabled, context.required_pvs) = (false, false);
                    for (i, t) in &entities {
                        if !self.batches[*i].transparent() {
                            continue;
                        }
                        draw_batch(&mut self.batches[*i], &self.materials, camera, time, Some(t), offset, true, &mut context);
                    }
                    (context.enabled, context.required_pvs) = pvs;
                });
                clear_view_depth();
                if let Some(texture) = &mut self.sky_backdrop {
                    let (width, height) = macroquad::miniquad::window::screen_size();
                    if texture.width() != width || texture.height() != height {
                        *texture = Texture2D::from_image(&Image::gen_image_color(
                            width as u16,
                            height as u16,
                            BLACK,
                        ));
                    }
                    // GPU-to-GPU copy of the flushed sky colour. No frame readback.
                    texture.grab_screen();
                    self.bind_atlas();
                }
            }
        }
        for m in &self.bound_materials {
            self.atmosphere.apply(m, camera);
            m.set_uniform("Fullbright", if fullbright { 1_f32 } else { 0. });
        }
        context.cluster = cluster;
        context.enabled = self.optimize;
        context.faces = self.map.visibility.faces(cluster);
        let transform = |b: &Batch| b.model.and_then(|i| find_transform(transforms, i));
        let center = |b: &Batch| transform(b).map_or(b.center, |(_, p, r)| *p + *r * b.center);
        let fades = &self.fades;
        // A fading model is drawn with the transparent things, blended by its opacity.
        let fade = |b: &Batch| {
            b.model
                .and_then(|id| fades.binary_search_by_key(&id, |f| f.0).ok())
                .map_or(1., |at| fades[at].1)
        };
        let mut order = (0..self.batches.len())
            .filter(|&i| {
                let b = &self.batches[i];
                (b.transparent() || fade(b) < 1.) == transparent && !b.overlay
            })
            .collect::<Vec<_>>();
        if transparent {
            order.sort_by(|&a, &b| {
                center(&self.batches[b])
                    .distance_squared(camera)
                    .total_cmp(&center(&self.batches[a]).distance_squared(camera))
            });
        }
        for i in order {
            context.fade = fade(&self.batches[i]);
            let batch = &mut self.batches[i];
            let t = transform(batch);
            if batch.model.is_some() && t.is_none() {
                continue;
            }
            draw_batch(
                batch,
                &self.materials,
                camera,
                time,
                t,
                Vec3::ZERO,
                false,
                &mut context,
            );
        }
        if transparent {
            // A transporter beam: the character's body drawn again in the beam's shader.
            for (id, origin, rotation, shader, strength) in &self.beams {
                let Some(Some(layers)) = self.beam_layers.get(shader) else { continue };
                context.fade = strength.clamp(0., 1.);
                let t = (*id, *origin, *rotation);
                for batch in self.batches.iter_mut().filter(|b| b.model == Some(*id) && b.live.is_some()) {
                    let own = std::mem::replace(&mut batch.layers, layers.iter().map(Layer::share).collect());
                    draw_batch(batch, &self.materials, camera, time, Some(&t), Vec3::ZERO, false, &mut context);
                    batch.layers = own;
                }
            }
        } else {
            for portal in &mut self.camera_portals {
                portal.draw(camera, transforms);
            }
        }
        gl_use_default_material();
        self.stats.batches += context.stats.batches;
        self.stats.culled += context.stats.culled;
        self.stats.triangles += context.stats.triangles;
        self.stats.detail_saved += context.stats.detail_saved;
        self.stats.draws += context.stats.draws;
    }
}

/// The entry for a batch's model. Games with hundreds of scripted models publish a sorted list.
fn find_transform(transforms: &[(usize, Vec3, Quat)], id: usize) -> Option<&(usize, Vec3, Quat)> {
    if crate::games::active().id == crate::games::GameId::Alice {
        transforms.iter().find(|t| t.0 == id)
    } else {
        transforms.binary_search_by_key(&id, |t| t.0).ok().map(|at| &transforms[at])
    }
}

/// Miniquad 0.4.8's GL backend conflates `depth_write` with GL_DEPTH_TEST and
/// never changes glDepthMask. Keep pipeline depth_write=true for all 3-D draws,
/// then bracket a flushed transparent pass with the actual write mask disabled.
/// This is specific to our OpenGL renderer; do not replace with a Metal backend
/// without supplying an equivalent read-only depth attachment.
pub fn depth_read_only(draw: impl FnOnce()) {
    unsafe {
        get_internal_gl().flush();
        macroquad::miniquad::gl::glDepthMask(0);
    }
    struct Restore;
    impl Drop for Restore {
        fn drop(&mut self) {
            unsafe {
                macroquad::miniquad::gl::glDepthMask(1);
            }
        }
    }
    let _restore = Restore;
    draw();
    unsafe {
        get_internal_gl().flush();
    }
}

pub fn depth_pipeline(color_blend: Option<BlendState>) -> PipelineParams {
    PipelineParams {
        depth_test: Comparison::LessOrEqual,
        depth_write: true,
        color_blend,
        ..Default::default()
    }
}

/// Run only after every world draw/effect has flushed. Keep colour, give the local
/// first-person toy its own depth layer, then draw only the 2-D HUD afterwards.
pub fn clear_view_depth() {
    unsafe {
        get_internal_gl().flush();
        macroquad::miniquad::gl::glDepthMask(1);
        macroquad::miniquad::gl::glClear(macroquad::miniquad::gl::GL_DEPTH_BUFFER_BIT);
    }
}

/// Use the actual world layer shader, not a substitute, for cutout/sky/fog regressions.
pub async fn check_layers(scene: &Scene) -> Result<()> {
    use anyhow::ensure;
    scene.bind_atlas();
    for m in &scene.materials {
        m.set_uniform("SkyFade", 0_f32);
    }
    let camera = Camera3D {
        position: vec3(0., 0., 10.),
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: Projection::Orthographics,
        fovy: 4.,
        z_near: 0.1,
        z_far: 50.,
        ..Default::default()
    };
    let draw = |rgba: [u8; 4], test: u8, blend_mode: Blend, z: f32, sky: bool| {
        let vertices = [
            vec3(-1., -1., z),
            vec3(1., -1., z),
            vec3(1., 1., z),
            vec3(-1., 1., z),
        ]
        .into_iter()
        .map(|position| Vertex {
            position,
            uv: Vec2::splat(0.5),
            normal: Vec4::ZERO,
            color: [255; 4],
        })
        .collect::<Vec<_>>();
        let mut b = Batch {
            sky_box: None,
            live: None,
            name: String::new(),
            overlay: false,
                normals_ready: false,
            face_side: crate::materials::FaceSide::Both,
            motion: None,
            full_indices: vec![0, 1, 2, 0, 2, 3],
            parts: vec![],
            bounds: (Vec3::ZERO, Vec3::ZERO),
            detail: vec![],
            animation: None,
            base: vertices.clone(),
            normals: vec![Vec3::Z; 4],
            deforms: Vec::new(),
            sky,
            portal: sky,
            center: Vec3::ZERO,
            model: None,
            mesh: Mesh {
                vertices,
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            },
            layers: vec![Layer {
                textures: vec![Texture2D::from_rgba8(1, 1, &rgba)],
                spec: Stage {
                    blend: blend_mode,
                    alpha_test: test,
                    ..Default::default()
                },
                lit: false,
                material: blend_index(blend_mode),
            }],
        };
        draw_batch(
            &mut b,
            &scene.materials,
            camera.position,
            0.,
            None,
            Vec3::ZERO,
            false,
            &mut DrawContext {
                fade: 1.,
                enabled: false,
                required_pvs: false,
                faces: None,
                cluster: None,
                visibility: &scene.map.visibility,
                stats: DrawStats::default(),
            },
        );
    };
    let center = || {
        let f = get_screen_data();
        f.get_pixel(f.width as u32 / 2, f.height as u32 / 2)
    };
    for (cutout, alpha, visible) in [
        (1, 0, false),
        (1, 1, true),
        (2, 127, false),
        (2, 128, true),
        (3, 127, true),
        (3, 128, false),
    ] {
        clear_background(Color::new(0., 0., 1., 1.));
        set_camera(&camera);
        for m in &scene.materials {
            Atmosphere::default().apply(m, camera.position);
            m.set_uniform("Fullbright", 1_f32);
        }
        draw([255, 0, 0, alpha], cutout, Blend::Opaque, 0., false);
        let c = center();
        ensure!(
            if visible {
                c.r > 0.98 && c.b < 0.02
            } else {
                c.b > 0.98 && c.r < 0.02
            },
            "World alpha test {cutout}/{alpha}: {c:?}"
        );
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    println!("PASS actual world shader GT0/GE128/LT128 cutout boundaries");
    // This exact two-stage operation is used by Pandemonium's green slime.
    for background in [Vec3::ZERO, vec3(0.2, 0.4, 0.6)] {
        for alpha in [0, 64, 255] {
            clear_background(Color::new(background.x, background.y, background.z, 1.));
            set_camera(&camera);
            for m in &scene.materials {
                Atmosphere::default().apply(m, camera.position);
            }
            depth_read_only(|| {
                draw([64, 128, 32, alpha], 0, Blend::AlphaColor, 0., false);
                draw([16, 64, 32, 255], 0, Blend::ColorAdd, 0., false);
            });
            let expected = vec3(64., 128., 32.) / 255.
                * (background + Vec3::splat(alpha as f32 / 255.))
                * (Vec3::ONE + vec3(16., 64., 32.) / 255.);
            let actual = center();
            ensure!(
                (vec3(actual.r, actual.g, actual.b) - expected)
                    .abs()
                    .max_element()
                    < 0.018,
                "Slime blend differs from authored factors: {actual:?} vs {expected:?}"
            );
            gl_use_default_material();
            set_default_camera();
            next_frame().await;
        }
    }
    println!("PASS two-stage slime blend on black/coloured backgrounds at three alpha levels");
    for b in [
        Blend::Filter,
        Blend::DoubleFilter,
        Blend::Add,
        Blend::AlphaColor,
    ] {
        clear_background(Color::new(0.2, 0.4, 0.6, 1.));
        set_camera(&camera);
        for m in &scene.materials {
            Atmosphere {
                distance: vec4(0.8, 0.1, 0.2, 5.),
                ..Default::default()
            }
            .apply(m, camera.position);
        }
        depth_read_only(|| draw([40, 80, 120, 255], 0, b, 0., false));
        let c = center();
        ensure!(
            (c.r - 0.2).abs() < 0.015 && (c.g - 0.4).abs() < 0.015 && (c.b - 0.6).abs() < 0.015,
            "Fogged {b:?} was not blend-neutral: {c:?}"
        );
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    println!("PASS additive/filter/double-filter layers fade to their neutral blend under fog");
    clear_background(Color::new(0., 0., 1., 1.));
    set_camera(&camera);
    for m in &scene.materials {
        Atmosphere::default().apply(m, camera.position);
    }
    draw([255; 4], 0, Blend::Invisible, 1., true);
    draw([255, 0, 0, 255], 0, Blend::Opaque, 0., false);
    let c = center();
    ensure!(
        c.b > 0.98 && c.r < 0.02,
        "Sky aperture did not occlude geometry beyond it: {c:?}"
    );
    draw([0, 255, 0, 255], 0, Blend::Opaque, 2., false);
    let c = center();
    ensure!(
        c.g > 0.98 && c.b < 0.02,
        "Sky aperture covered foreground geometry: {c:?}"
    );
    println!(
        "PASS sky aperture preserves sky colour, occludes far geometry and admits foreground walls"
    );
    // The ordinary fog regression above must stay unchanged in other maps.
    // Fortress alone substitutes the sky at the fully fogged end of the ramp.
    clear_background(BLACK);
    let sky = Texture2D::from_rgba8(1, 1, &[32, 96, 160, 255]);
    for m in &scene.materials {
        m.set_texture("SkyBackdrop", sky.clone());
        m.set_uniform("SkySize", Vec2::ONE);
        m.set_uniform("SkyFade", 1_f32);
        m.set_uniform("FogAMin", vec3(-100., -100., -100.));
        m.set_uniform("FogAMax", vec3(100., 100., 100.));
        m.set_uniform("FogA", vec4(0., 0., 0., 1.));
    }
    draw([255, 0, 0, 255], 0, Blend::Opaque, 0., false);
    let c = center();
    ensure!(
        (vec3(c.r, c.g, c.b) - vec3(32., 96., 160.) / 255.)
            .abs()
            .max_element()
            < 0.02,
        "Fortress fog failed to match sky: {c:?}"
    );
    println!("PASS Fortress fog fade matches the captured sky colour");
    scene.bind_atlas();
    gl_use_default_material();
    set_default_camera();
    next_frame().await;
    Ok(())
}

/// GPU/readback regression for the shared world/effect depth configuration.
/// Staged before/after comparisons through the same scene used by normal play.
pub async fn check_decorations(assets: &mut Assets) -> Result<()> {
    for (name, entity) in [
        ("skool1", 93),
        ("skool2", 98),
        ("garden1", 159),
        ("hatter1", 661),
        ("fortress1", 142),
    ] {
        let mut scene = Scene::load(assets, name)?;
        let catalog = crate::decorations::Catalog::load(assets, &scene.map, name)?;
        let prop = catalog
            .placements
            .iter()
            .find(|p| p.entity == entity)
            .context("Missing staged decoration")?;
        let mut interactions = crate::games::alice::interaction::Interactions::load(&scene.map)?;
        interactions.set_entry(assets, &scene.map, name, None)?;
        interactions.sync(&mut scene.world);
        let poses = interactions.transforms();
        let parent = prop
            .parent
            .map(|id| {
                poses
                    .iter()
                    .find(|p| p.0 == id)
                    .context("Missing decoration mover transform")
            })
            .transpose()?;
        let world_point = |p| {
            let p = prop.point(p);
            parent.map_or(p, |(_, o, r)| *o + *r * p)
        };
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for p in prop.model.surfaces.iter().flat_map(|s| &s.frames[0]) {
            let p = world_point(*p);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let target = (lo + hi) * 0.5;
        let distance = ((hi - lo).length() * 1.2).clamp(100., 800.);
        let eye = (0..16)
            .find_map(|i| {
                let a = i as f32 * std::f32::consts::TAU / 16.;
                let eye = target + vec3(a.cos(), a.sin(), 0.22) * distance;
                // Several missing furnishings already have authored clip brushes.
                // Inspect from outside them; their centre need not be walkable.
                let hit = scene.world.sweep(eye, target, Vec3::splat(2.));
                (!hit.start_solid && hit.fraction > 0.65).then_some(eye)
            })
            .with_context(|| format!("No clear decoration camera {name}/{entity}"))?;
        println!("Decoration camera {name}/{entity}: {eye:?} -> {target:?}");
        let mut props = scene.batches.split_off(scene.decoration_start);
        let mut sky_props = std::mem::take(&mut scene.sky_props);
        let mut before = Vec::new();
        for restored in [false, true] {
            if restored {
                scene.batches.append(&mut props);
                scene.sky_props.append(&mut sky_props);
            }
            clear_background(scene.atmosphere.background());
            set_camera(&Camera3D {
                position: eye,
                target,
                up: Vec3::Z,
                fovy: 65_f32.to_radians(),
                z_near: 2.,
                z_far: 30000.,
                ..Default::default()
            });
            scene.draw(eye, 1., false, false, &poses);
            depth_read_only(|| scene.draw(eye, 1., false, true, &poses));
            let pixels = get_screen_data().bytes;
            if restored {
                let changed = pixels
                    .chunks_exact(4)
                    .zip(before.chunks_exact(4))
                    .filter(|(a, b)| a != b)
                    .count();
                anyhow::ensure!(
                    changed > 1000,
                    "Decoration is not visible: {name}/{entity}, {changed} pixels"
                );
                println!(
                    "PASS visible restored decoration {name}/{entity}: {changed} changed pixels"
                );
            } else {
                before = pixels;
            }
            let suffix = if restored { "restored" } else { "without" };
            crate::render::save_capture(std::path::Path::new(&format!(
                "private/decorations-{name}-{suffix}.png"
            )))?;
            gl_use_default_material();
            set_default_camera();
            next_frame().await;
        }
    }
    println!(
        "PASS staged decorations through normal scene placement, layers and parent transforms"
    );
    Ok(())
}

pub async fn check_depth() -> Result<()> {
    use anyhow::ensure;
    let source = crate::environment::fragment("#version 100\nprecision mediump float;\nvarying lowp vec4 color;\n// FOG\nvoid main(){gl_FragColor=vec4(fogged(color.rgb,0.0),color.a);}");
    let mut materials = Vec::new();
    for i in 0..7 {
        materials.push(
            load_material(
                ShaderSource::Glsl {
                    vertex: crate::games::alice::character::VERTEX,
                    fragment: &source,
                },
                MaterialParams {
                    pipeline_params: depth_pipeline(blend(i)),
                    uniforms: crate::environment::uniforms(),
                    ..Default::default()
                },
            )
            .map_err(|e| anyhow::anyhow!("Depth test shader: {e:?}"))?,
        );
    }
    let camera = Camera3D {
        position: vec3(0., 0., 10.),
        target: Vec3::ZERO,
        up: Vec3::Y,
        projection: Projection::Orthographics,
        fovy: 4.,
        z_near: 0.1,
        z_far: 50.,
        ..Default::default()
    };
    let quad = |z: f32, color: Color| Mesh {
        vertices: [
            vec3(-1., -1., z),
            vec3(1., -1., z),
            vec3(1., 1., z),
            vec3(-1., 1., z),
        ]
        .into_iter()
        .map(|position| Vertex {
            position,
            uv: Vec2::ZERO,
            color: color.into(),
            normal: Vec4::ZERO,
        })
        .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    let plain = Atmosphere::default();
    let fog = Atmosphere {
        distance: vec4(0.7, 0.3, 0.4, 15.),
        ..Default::default()
    };
    for i in 1..7 {
        clear_background(BLACK);
        set_camera(&camera);
        plain.apply(&materials[0], camera.position);
        gl_use_material(&materials[0]);
        draw_mesh(&quad(2., Color::new(0.2, 0.2, 0.2, 1.)));
        depth_read_only(|| {
            fog.apply(&materials[i], camera.position);
            gl_use_material(&materials[i]);
            draw_mesh(&quad(0., Color::new(1., 0.8, 0.1, 0.8)));
        });
        let frame = get_screen_data();
        let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
        ensure!(
            (c.r - 0.2).abs() < 0.015 && (c.g - 0.2).abs() < 0.015 && (c.b - 0.2).abs() < 0.015,
            "Blend {i}: fogged effect leaked through wall: {c:?}"
        );
        println!("PASS blend {i}: wall occludes fogged effect");
        gl_use_default_material();
        set_default_camera();
        next_frame().await;
    }
    clear_background(BLACK);
    set_camera(&camera);
    plain.apply(&materials[0], camera.position);
    gl_use_material(&materials[0]);
    draw_mesh(&quad(0., Color::new(0.2, 0.2, 0.2, 1.)));
    depth_read_only(|| {
        plain.apply(&materials[1], camera.position);
        gl_use_material(&materials[1]);
        draw_mesh(&quad(4., Color::new(0., 1., 0., 0.5)));
        draw_mesh(&quad(3., Color::new(1., 0., 0., 0.5)));
    });
    let frame = get_screen_data();
    let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    ensure!(
        (c.r - 0.55).abs() < 0.02 && (c.g - 0.3).abs() < 0.02 && (c.b - 0.05).abs() < 0.02,
        "Transparent pass unexpectedly wrote depth: {c:?}"
    );
    println!("PASS transparent layers test depth without writing it; subsequent frames retain working opaque depth");
    clear_view_depth();
    // The local weapon may cover world colour, but still needs its own self-occlusion.
    let mut small = quad(-2., BLUE);
    for vertex in &mut small.vertices {
        vertex.position.x *= 0.25;
        vertex.position.y *= 0.25;
    }
    gl_use_material(&materials[0]);
    draw_mesh(&small);
    for vertex in &mut small.vertices {
        vertex.position.z = -3.;
        vertex.color = RED.into();
    }
    draw_mesh(&small);
    let frame = get_screen_data();
    let c = frame.get_pixel(frame.width as u32 / 2, frame.height as u32 / 2);
    let outside = frame.get_pixel(
        frame.width as u32 / 2,
        frame.height as u32 / 2 + frame.height as u32 / 8,
    );
    ensure!(
        (c.b - BLUE.b).abs() < 0.015 && (c.g - BLUE.g).abs() < 0.015 && c.r < 0.02,
        "Weapon depth layer did not clear or self-occlude: {c:?}"
    );
    ensure!(
        (outside.r - 0.55).abs() < 0.02 && (outside.g - 0.3).abs() < 0.02,
        "Weapon depth clear damaged world colour: {outside:?}"
    );
    println!("PASS first-person depth layer preserves world colour and weapon self-occlusion");
    gl_use_default_material();
    set_default_camera();
    next_frame().await;
    Ok(())
}

#[cfg(test)]
mod billboard_tests {
    use super::*;

    #[test]
    fn terrain_shows_the_side_its_normals_point_to() {
        let corner = |x: f32, y: f32, z: f32| crate::bsp::MapVertex { position: vec3(x, y, 0.), normal: vec3(0., 0., z), uv: Vec2::ZERO, light_uv: Vec2::ZERO, color: [255; 4] };
        for z in [1., -1.] {
            let tile = [corner(0., 0., z), corner(1., 0., z), corner(0., 1., z)];
            let mut indices = [0, 1, 2];
            wind_by_normals(&tile, &mut indices);
            let points = indices.map(|i| tile[i as usize].position);
            assert!(crate::materials::FaceSide::Front.visible(points, vec3(0., 0., z * 9.)));
            assert!(!crate::materials::FaceSide::Front.visible(points, vec3(0., 0., z * -9.)));
        }
    }

    #[test]
    fn leading_lightmap_keeps_opaque_destination_before_clock_detail_and_glow() {
        let specs = crate::materials::parse("clock\n{\nsurfaceparm nolightmap\n{\nmap $lightmap\nrgbGen identity\n}\n{\nmap detail\nblendfunc GL_DST_COLOR GL_SRC_COLOR\n}\n{\nmap face\nblendfunc filter\n}\n{\nmap face\nblendfunc add\n}\n}\nstone\n{\n{\nmap $lightmap\n}\n{\nmap stone\nblendfunc filter\n}\n}").unwrap();
        let clock = world_stages(Some(&specs["clock"]));
        assert_eq!(clock.iter().map(|s| s.blend).collect::<Vec<_>>(),
            [Blend::Opaque, Blend::DoubleFilter, Blend::Filter, Blend::Add]);
        assert_eq!(clock[0].images, ["$whiteimage"]);
        // Ordinary lightmapped walls retain their single-draw fast path.
        assert_eq!(world_stages(Some(&specs["stone"])).len(), 1);
    }

    #[test]
    fn flame_keeps_its_mount_height_width_and_uvs_while_camera_orbits() {
        let positions = [
            vec3(-6., 0., 14.),
            vec3(6., 0., 14.),
            vec3(6., 0., 46.),
            vec3(-6., 0., 46.),
        ];
        // Include a tilted authored axis, alternate vertex order, extreme UVs,
        // and a camera directly along the axis (degenerate facing direction).
        for rotation in [Quat::IDENTITY, Quat::from_rotation_x(0.7)] {
            for shift in 0..4 {
                for camera in [vec3(100., 100., 50.), vec3(-100., 2., 4.), Vec3::Z * 100.] {
                    let mut quad = (0..4)
                        .map(|i| Vertex {
                            position: rotation * positions[(i + shift) % 4],
                            uv: vec2(i as f32 + 17.3, -4.8),
                            color: [255; 4],
                            normal: Vec4::ZERO,
                        })
                        .collect::<Vec<_>>();
                    let uvs = quad.iter().map(|v| v.uv).collect::<Vec<_>>();
                    axial_billboard(&mut quad, rotation * camera);
                    let center = quad.iter().map(|v| v.position).sum::<Vec3>() * 0.25;
                    assert!(center.distance(rotation * Vec3::Z * 30.) < 0.001);
                    for (i, v) in quad.iter().enumerate() {
                        let local = rotation.conjugate() * v.position;
                        assert!(local.is_finite());
                        assert!((local.z - positions[(i + shift) % 4].z).abs() < 0.001);
                        assert!((local.truncate().length() - 6.).abs() < 0.001);
                        assert_eq!(v.uv, uvs[i]);
                    }
                }
            }
        }
    }
}

/// Write what is on the screen to a PNG.
pub(crate) fn save_capture(path: &std::path::Path) -> Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let frame = get_screen_data();
    // OpenGL reads rows from the bottom; PNG stores rows from the top.
    let mut pixels = frame.bytes;
    let stride = frame.width as usize * 4;
    // The window is opaque, but material stages write their texture alpha to the framebuffer.
    // Saved as-is, those pixels turn transparent and image viewers show the page behind them.
    for pixel in pixels.chunks_exact_mut(4) {
        pixel[3] = 255;
    }
    for y in 0..frame.height as usize / 2 {
        let opposite = frame.height as usize - 1 - y;
        let (top, bottom) = pixels.split_at_mut(opposite * stride);
        top[y * stride..(y + 1) * stride].swap_with_slice(&mut bottom[..stride]);
    }
    image::save_buffer(
        path,
        &pixels,
        frame.width as u32,
        frame.height as u32,
        image::ColorType::Rgba8,
    )?;
    println!("Capture: {}", path.display());
    Ok(())
}
