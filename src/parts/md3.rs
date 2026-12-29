//! MD3: every vertex stored at every frame, in 64ths of a unit.
use super::{turn, Body, Model, Pose, Shape, Surface};
use crate::skeletal::{Bytes, Transform};
use anyhow::{ensure, Result};
use macroquad::prelude::*;

pub(super) struct Frames {
    /// For each surface, every frame's vertices one after another: a point and a packed normal.
    surfaces: Vec<(usize, Vec<([i16; 3], [u8; 2])>)>,
    /// Every frame's tags one after another.
    tags: Vec<Transform>,
    tag_count: usize,
}

/// A direction packed into two bytes: the angle from straight up, then the angle round.
pub(crate) fn direction([down, round]: [u8; 2]) -> Vec3 {
    let [down, round] = [down, round].map(|a| a as f32 * std::f32::consts::TAU / 256.);
    vec3(round.cos() * down.sin(), round.sin() * down.sin(), down.cos())
}

pub(super) fn parse(data: &[u8], name: &str) -> Result<Model> {
    let b = Bytes(data);
    ensure!(b.int(4)? == 15, "MD3 version {} instead of 15", b.int(4)?);
    let frames = b.count(76, 4096)?;
    let tag_count = b.count(80, 256)?;
    let surface_count = b.count(84, 256)?;
    let [frames_at, tags_at, surfaces_at] = [b.count(92, data.len())?, b.count(96, data.len())?, b.count(100, data.len())?];
    ensure!(frames > 0, "No frames");
    let bounds = (0..frames).map(|i| Ok((b.vec3(frames_at + i * 56)?, b.vec3(frames_at + i * 56 + 12)?))).collect::<Result<Vec<_>>>()?;
    let mut tags = Vec::new();
    let mut names = Vec::new();
    for i in 0..frames * tag_count {
        let at = tags_at + i * 112;
        if i < tag_count {
            names.push(b.name(at, 64)?.to_ascii_lowercase());
        }
        let axes = Mat3::from_cols(b.vec3(at + 76)?, b.vec3(at + 88)?, b.vec3(at + 100)?);
        // A tag nobody turned has no axes at all in a few files.
        tags.push(Transform { translation: b.vec3(at + 64)?, rotation: turn(axes).unwrap_or(Quat::IDENTITY) });
    }
    let (mut surfaces, mut points) = (Vec::new(), Vec::new());
    let mut at = surfaces_at;
    for _ in 0..surface_count {
        let [own_frames, shader_count, vertices, triangles] = [72, 76, 80, 84].map(|o| b.count(at + o, 1 << 20));
        let (shader_count, vertices, triangles) = (shader_count?, vertices?, triangles?);
        let end = b.count(at + 104, data.len())?;
        // One file ends in the stub of a surface: a name, and nothing else.
        if triangles > 0 {
            ensure!(own_frames? == frames, "A surface has its own number of frames");
            ensure!(vertices <= u16::MAX as usize, "Too many vertices");
            let [triangles_at, shaders_at, uv_at, points_at] = [88, 92, 96, 100].map(|o| b.count(at + o, data.len()));
            let (triangles_at, shaders_at, uv_at, points_at) = (at + triangles_at?, at + shaders_at?, at + uv_at?, at + points_at?);
            let shaders = (0..shader_count).map(|i| Ok(b.name(shaders_at + i * 68, 64)?.replace('\\', "/").to_ascii_lowercase())).collect::<Result<Vec<_>>>()?;
            let uv = (0..vertices).map(|i| Ok(vec2(b.float(uv_at + i * 8)?, b.float(uv_at + i * 8 + 4)?))).collect::<Result<Vec<_>>>()?;
            let indices = (0..triangles * 3)
                .map(|i| {
                    let v = b.count(triangles_at + i * 4, vertices)?;
                    ensure!(v < vertices, "A triangle without its vertex");
                    Ok(v as u16)
                })
                .collect::<Result<Vec<_>>>()?;
            let packed = b.span(points_at, frames * vertices * 8)?;
            let packed = packed.chunks_exact(8).map(|v| ([0, 2, 4].map(|i| i16::from_le_bytes([v[i], v[i + 1]])), [v[6], v[7]])).collect();
            surfaces.push(Surface { name: b.name(at + 4, 64)?.to_ascii_lowercase(), shaders, uv, indices });
            points.push((vertices, packed));
        }
        if end == 0 {
            break;
        }
        at += end;
    }
    Ok(Model { name: name.to_owned(), surfaces, bounds, tags: names, body: Body::Vertices(Frames { surfaces: points, tags, tag_count }) })
}

impl Frames {
    pub(super) fn shapes(&self, pose: Pose) -> Vec<Shape> {
        self.surfaces
            .iter()
            .map(|(count, points)| {
                let [a, b] = [pose.from, pose.to].map(|f| &points[f * count..(f + 1) * count]);
                let place = |p: [i16; 3]| vec3(p[0] as f32, p[1] as f32, p[2] as f32) / 64.;
                Shape {
                    positions: a.iter().zip(b).map(|(a, b)| place(a.0).lerp(place(b.0), pose.blend)).collect(),
                    normals: a.iter().zip(b).map(|(a, b)| direction(a.1).lerp(direction(b.1), pose.blend).normalize_or_zero()).collect(),
                }
            })
            .collect()
    }
    pub(super) fn tag(&self, index: usize, pose: Pose) -> Transform {
        let at = |frame: usize| self.tags[frame * self.tag_count + index];
        at(pose.from).blend(at(pose.to), pose.blend)
    }
}
