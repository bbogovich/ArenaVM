//! A small glTF 2.0 binary writer: only what the extractor needs, with no extra dependencies.
use macroquad::prelude::{Mat4, Quat, Vec2, Vec3};
use serde_json::{json, Map, Value};

/// glTF is Y-up and metres; the Quake family is Z-up, in units of about an inch.
pub struct Space {
    pub scale: f32,
}
impl Space {
    pub fn point(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x, p.z, -p.y) * self.scale
    }
    pub fn direction(&self, p: Vec3) -> Vec3 {
        Vec3::new(p.x, p.z, -p.y)
    }
    pub fn rotation(&self, q: Quat) -> Quat {
        Quat::from_xyzw(q.x, q.z, -q.y, q.w)
    }
}

const ARRAY_BUFFER: u32 = 34962;
const ELEMENT_ARRAY: u32 = 34963;

#[derive(Default)]
pub struct Glb {
    pub bin: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
    pub images: Vec<Value>,
    pub textures: Vec<Value>,
    pub materials: Vec<Value>,
    pub meshes: Vec<Value>,
    pub nodes: Vec<Value>,
    pub skins: Vec<Value>,
    pub animations: Vec<Value>,
    pub lights: Vec<Value>,
    pub used: Vec<&'static str>,
}

impl Glb {
    fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        let mut view = json!({"buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len()});
        if let Some(target) = target {
            view["target"] = json!(target);
        }
        self.bin.extend_from_slice(bytes);
        self.views.push(view);
        self.views.len() - 1
    }
    fn accessor(&mut self, view: usize, kind: u32, count: usize, shape: &str, extra: Value) -> usize {
        let mut value = json!({"bufferView": view, "componentType": kind, "count": count, "type": shape});
        if let Value::Object(fields) = extra {
            value.as_object_mut().unwrap().extend(fields);
        }
        self.accessors.push(value);
        self.accessors.len() - 1
    }
    /// Positions need bounds; glTF readers rely on them.
    pub fn positions(&mut self, data: &[Vec3]) -> usize {
        let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for p in data {
            min = min.min(*p);
            max = max.max(*p);
        }
        let view = self.view(&floats(data.iter().flat_map(|v| v.to_array())), Some(ARRAY_BUFFER));
        self.accessor(view, 5126, data.len(), "VEC3", json!({"min": min.to_array(), "max": max.to_array()}))
    }
    pub fn vec3s(&mut self, data: &[Vec3]) -> usize {
        let view = self.view(&floats(data.iter().flat_map(|v| v.to_array())), Some(ARRAY_BUFFER));
        self.accessor(view, 5126, data.len(), "VEC3", json!({}))
    }
    pub fn vec2s(&mut self, data: &[Vec2]) -> usize {
        let view = self.view(&floats(data.iter().flat_map(|v| v.to_array())), Some(ARRAY_BUFFER));
        self.accessor(view, 5126, data.len(), "VEC2", json!({}))
    }
    pub fn indices(&mut self, data: &[u32]) -> usize {
        let bytes = data.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
        let view = self.view(&bytes, Some(ELEMENT_ARRAY));
        self.accessor(view, 5125, data.len(), "SCALAR", json!({}))
    }
    pub fn joints(&mut self, data: &[[u16; 4]]) -> usize {
        let bytes = data.iter().flatten().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
        let view = self.view(&bytes, Some(ARRAY_BUFFER));
        self.accessor(view, 5123, data.len(), "VEC4", json!({}))
    }
    pub fn weights(&mut self, data: &[[f32; 4]]) -> usize {
        let view = self.view(&floats(data.iter().flatten().copied()), Some(ARRAY_BUFFER));
        self.accessor(view, 5126, data.len(), "VEC4", json!({}))
    }
    pub fn matrices(&mut self, data: &[Mat4]) -> usize {
        let view = self.view(&floats(data.iter().flat_map(|m| m.to_cols_array())), None);
        self.accessor(view, 5126, data.len(), "MAT4", json!({}))
    }
    /// Animation key times; samplers require their bounds.
    pub fn times(&mut self, data: &[f32]) -> usize {
        let min = data.iter().copied().fold(f32::INFINITY, f32::min);
        let max = data.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let view = self.view(&floats(data.iter().copied()), None);
        self.accessor(view, 5126, data.len(), "SCALAR", json!({"min": [min], "max": [max]}))
    }
    pub fn scalars(&mut self, data: &[f32]) -> usize {
        let view = self.view(&floats(data.iter().copied()), None);
        self.accessor(view, 5126, data.len(), "SCALAR", json!({}))
    }
    pub fn animation_vec3(&mut self, data: &[Vec3]) -> usize {
        let view = self.view(&floats(data.iter().flat_map(|v| v.to_array())), None);
        self.accessor(view, 5126, data.len(), "VEC3", json!({}))
    }
    pub fn animation_quats(&mut self, data: &[Quat]) -> usize {
        let view = self.view(&floats(data.iter().flat_map(|q| q.to_array())), None);
        self.accessor(view, 5126, data.len(), "VEC4", json!({}))
    }
    /// Store an encoded image inside the file and return its texture index.
    pub fn texture(&mut self, name: &str, png: &[u8]) -> usize {
        let view = self.view(png, None);
        self.images.push(json!({"name": name, "bufferView": view, "mimeType": "image/png"}));
        self.textures.push(json!({"source": self.images.len() - 1, "sampler": 0}));
        self.textures.len() - 1
    }
    pub fn node(&mut self, node: Value) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }
    pub fn use_extension(&mut self, name: &'static str) {
        if !self.used.contains(&name) {
            self.used.push(name);
        }
    }

    /// The finished file: header, JSON chunk, binary chunk. `roots` are the scene's top nodes.
    pub fn finish(mut self, roots: &[usize], asset_extras: Value) -> Vec<u8> {
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        let mut root = Map::new();
        root.insert(
            "asset".into(),
            json!({
                "version": "2.0",
                "generator": format!("ArenaVM {}", env!("CARGO_PKG_VERSION")),
                "extras": asset_extras
            }),
        );
        root.insert("scene".into(), json!(0));
        root.insert("scenes".into(), json!([{"nodes": roots}]));
        root.insert("buffers".into(), json!([{"byteLength": self.bin.len()}]));
        root.insert("bufferViews".into(), Value::Array(self.views));
        root.insert("accessors".into(), Value::Array(self.accessors));
        root.insert("nodes".into(), Value::Array(self.nodes));
        // Repeat wrapping and trilinear filtering: what the game's own surfaces expect.
        root.insert("samplers".into(), json!([{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}]));
        for (key, list) in [
            ("images", self.images),
            ("textures", self.textures),
            ("materials", self.materials),
            ("meshes", self.meshes),
            ("skins", self.skins),
            ("animations", self.animations),
        ] {
            if !list.is_empty() {
                root.insert(key.into(), Value::Array(list));
            }
        }
        if !self.lights.is_empty() {
            root.insert(
                "extensions".into(),
                json!({"KHR_lights_punctual": {"lights": self.lights}}),
            );
        }
        if !self.used.is_empty() {
            root.insert("extensionsUsed".into(), json!(self.used));
        }
        let mut text = serde_json::to_vec(&Value::Object(root)).expect("JSON of plain values");
        while text.len() % 4 != 0 {
            text.push(b' ');
        }
        let total = 12 + 8 + text.len() + 8 + self.bin.len();
        let mut out = Vec::with_capacity(total);
        out.extend_from_slice(b"glTF");
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&(total as u32).to_le_bytes());
        out.extend_from_slice(&(text.len() as u32).to_le_bytes());
        out.extend_from_slice(b"JSON");
        out.extend_from_slice(&text);
        out.extend_from_slice(&(self.bin.len() as u32).to_le_bytes());
        out.extend_from_slice(b"BIN\0");
        out.extend_from_slice(&self.bin);
        out
    }
}

fn floats(values: impl Iterator<Item = f32>) -> Vec<u8> {
    values.flat_map(|v| v.to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_container_is_well_formed_and_chunks_are_aligned() {
        let mut glb = Glb::default();
        let position = glb.positions(&[Vec3::ZERO, Vec3::X, Vec3::Y]);
        let index = glb.indices(&[0, 1, 2]);
        glb.meshes.push(json!({"primitives": [{"attributes": {"POSITION": position}, "indices": index}]}));
        let node = glb.node(json!({"mesh": 0}));
        let out = glb.finish(&[node], json!({"source": "test"}));
        assert_eq!(&out[..4], b"glTF");
        assert_eq!(u32::from_le_bytes(out[8..12].try_into().unwrap()) as usize, out.len());
        let json_len = u32::from_le_bytes(out[12..16].try_into().unwrap()) as usize;
        assert_eq!(json_len % 4, 0);
        let parsed: Value = serde_json::from_slice(&out[20..20 + json_len]).unwrap();
        assert_eq!(parsed["accessors"][0]["max"][0], json!(1.0));
        assert_eq!(parsed["asset"]["extras"]["source"], json!("test"));
    }
    #[test]
    fn z_up_inches_become_y_up_metres() {
        let space = Space { scale: 0.5 };
        assert_eq!(space.point(Vec3::new(2., 4., 6.)), Vec3::new(1., 3., -2.));
    }
    #[test]
    fn a_rotation_about_up_stays_a_rotation_about_up() {
        let space = Space { scale: 1. };
        let q = space.rotation(Quat::from_rotation_z(1.));
        assert!((q.to_axis_angle().1 - 1.).abs() < 1e-5);
        assert!((q * Vec3::X - space.direction(Quat::from_rotation_z(1.) * Vec3::X)).length() < 1e-5);
    }
}
