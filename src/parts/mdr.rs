//! MDR, Raven's skeletal relative of MD3: each frame has a place and a turn for every bone, packed
//! into twelve 16-bit figures, and each vertex an offset from every bone that pulls it. Of its
//! levels of detail the first, the finest, is drawn; all of them are checked.
use super::{turn, Body, Model, Pose, Shape, Surface};
use crate::skeletal::{Bytes, Transform};
use anyhow::{ensure, Result};
use macroquad::prelude::*;

struct Pull {
    bone: u16,
    amount: f32,
    offset: Vec3,
}
struct Vertex {
    normal: Vec3,
    pulls: std::ops::Range<usize>,
}
#[derive(Default)]
struct Skinned {
    vertices: Vec<Vertex>,
    pulls: Vec<Pull>,
}
pub(super) struct Bones {
    /// Every frame's bones one after another, as they are packed.
    packed: Vec<[u16; 12]>,
    count: usize,
    surfaces: Vec<Skinned>,
    /// The bone each tag is.
    tags: Vec<usize>,
}

/// The place comes first, in 64ths of a unit, then the turn, row by row.
fn unpack(b: &[u16; 12]) -> Affine3A {
    let place = |i: usize| (b[i] as f32 - 32768.) / 64.;
    let turn = |row: usize, column: usize| (b[3 + row * 3 + column] as f32 - 32768.) / 32766.;
    let axis = |column: usize| vec3(turn(0, column), turn(1, column), turn(2, column));
    Affine3A::from_mat3_translation(Mat3::from_cols(axis(0), axis(1), axis(2)), vec3(place(0), place(1), place(2)))
}

pub(super) fn parse(data: &[u8], name: &str) -> Result<Model> {
    let b = Bytes(data);
    ensure!(b.int(4)? == 2, "MDR version {} instead of 2", b.int(4)?);
    let frames = b.count(72, 1 << 16)?;
    let count = b.count(76, 256)?;
    ensure!(frames > 0 && count > 0, "No frames or no bones");
    // Below zero says the frames are packed, which they are in every file seen.
    let frames_at = b.int(80)?;
    ensure!(frames_at < 0, "Bones that aren't packed");
    let frames_at = frames_at.unsigned_abs() as usize;
    let levels = b.count(84, 16)?;
    let levels_at = b.count(88, data.len())?;
    let tag_count = b.count(92, 256)?;
    let tags_at = b.count(96, data.len())?;
    let (mut bounds, mut packed) = (Vec::with_capacity(frames), Vec::with_capacity(frames * count));
    for frame in 0..frames {
        let at = frames_at + frame * (40 + count * 24);
        bounds.push((b.vec3(at)?, b.vec3(at + 12)?));
        packed.extend(b.span(at + 40, count * 24)?.chunks_exact(24).map(|c| std::array::from_fn(|i| u16::from_le_bytes([c[i * 2], c[i * 2 + 1]]))));
    }
    let (mut tags, mut names) = (Vec::new(), Vec::new());
    for i in 0..tag_count {
        let bone = b.count(tags_at + i * 36, count)?;
        ensure!(bone < count, "A tag without its bone");
        tags.push(bone);
        names.push(b.name(tags_at + i * 36 + 4, 32)?.to_ascii_lowercase());
    }
    let (mut surfaces, mut skinned) = (Vec::new(), Vec::new());
    let mut level_at = levels_at;
    for level in 0..levels {
        let mut at = level_at + b.count(level_at + 4, data.len())?;
        for _ in 0..b.count(level_at, 256)? {
            let (surface, skin) = read_surface(&b, at, count)?;
            if level == 0 {
                surfaces.push(surface);
                skinned.push(skin);
            }
            at += b.count(at + 164, data.len())?;
        }
        level_at += b.count(level_at + 8, data.len())?;
    }
    Ok(Model { name: name.to_owned(), surfaces, bounds, tags: names, body: Body::Bones(Bones { packed, count, surfaces: skinned, tags }) })
}

fn read_surface(b: &Bytes, at: usize, bones: usize) -> Result<(Surface, Skinned)> {
    let size = b.0.len();
    let vertices = b.count(at + 140, u16::MAX as usize)?;
    let triangles = b.count(at + 148, 1 << 20)?;
    let triangles_at = at + b.count(at + 152, size)?;
    let mut skin = Skinned::default();
    let mut uv = Vec::with_capacity(vertices);
    let mut v = at + b.count(at + 144, size)?;
    for _ in 0..vertices {
        uv.push(vec2(b.float(v + 12)?, b.float(v + 16)?));
        let first = skin.pulls.len();
        let count = b.count(v + 20, bones)?;
        for i in 0..count {
            let p = v + 24 + i * 20;
            let bone = b.count(p, bones)?;
            ensure!(bone < bones, "A vertex without its bone");
            skin.pulls.push(Pull { bone: bone as u16, amount: b.float(p + 4)?, offset: b.vec3(p + 8)? });
        }
        // In 18 of the game's files some normals are no number: those vertices get the light that has no side.
        let normal = b.span(v, 12)?.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect::<Vec<_>>();
        let normal = Some(Vec3::from_slice(&normal)).filter(|n| n.is_finite()).unwrap_or(Vec3::ZERO);
        skin.vertices.push(Vertex { normal, pulls: first..skin.pulls.len() });
        v += 24 + count * 20;
    }
    let indices = (0..triangles * 3)
        .map(|i| {
            let v = b.count(triangles_at + i * 4, vertices)?;
            ensure!(v < vertices, "A triangle without its vertex");
            Ok(v as u16)
        })
        .collect::<Result<Vec<_>>>()?;
    let shader = b.name(at + 68, 64)?.replace('\\', "/").to_ascii_lowercase();
    let shaders = if shader.is_empty() { Vec::new() } else { vec![shader] };
    Ok((Surface { name: b.name(at + 4, 64)?.to_ascii_lowercase(), shaders, uv, indices }, skin))
}

impl Bones {
    fn bone(&self, bone: usize, pose: Pose) -> Affine3A {
        let at = |frame: usize| unpack(&self.packed[frame * self.count + bone]);
        let from = at(pose.from);
        if pose.blend == 0. || pose.from == pose.to {
            return from;
        }
        let to = at(pose.to);
        let mix = |a: Vec3A, b: Vec3A| a + (b - a) * pose.blend;
        Affine3A {
            matrix3: Mat3A::from_cols(mix(from.matrix3.x_axis, to.matrix3.x_axis), mix(from.matrix3.y_axis, to.matrix3.y_axis), mix(from.matrix3.z_axis, to.matrix3.z_axis)),
            translation: mix(from.translation, to.translation),
        }
    }
    pub(super) fn shapes(&self, pose: Pose) -> Vec<Shape> {
        let bones = (0..self.count).map(|i| self.bone(i, pose)).collect::<Vec<_>>();
        self.surfaces
            .iter()
            .map(|surface| {
                let mut shape = Shape::default();
                for vertex in &surface.vertices {
                    let (mut position, mut normal) = (Vec3::ZERO, Vec3::ZERO);
                    for pull in &surface.pulls[vertex.pulls.clone()] {
                        let bone = &bones[pull.bone as usize];
                        position += bone.transform_point3(pull.offset) * pull.amount;
                        normal += bone.transform_vector3(vertex.normal) * pull.amount;
                    }
                    shape.positions.push(position);
                    shape.normals.push(normal.normalize_or_zero());
                }
                shape
            })
            .collect()
    }
    pub(super) fn tag(&self, index: usize, pose: Pose) -> Transform {
        let at = |frame: usize| {
            let bone = self.bone(self.tags[index], Pose::still(frame));
            Transform { translation: bone.translation.into(), rotation: turn(bone.matrix3.into()).unwrap_or(Quat::IDENTITY) }
        };
        at(pose.from).blend(at(pose.to), pose.blend)
    }
}
