//! The GPU side: the world's shaders, its blend modes and pipelines, textures, and drawing over or
//! without depth.
use super::*;

pub(crate) const BLEND_COUNT: usize = 109;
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
pub(super) fn blend(i: usize) -> Option<BlendState> {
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
