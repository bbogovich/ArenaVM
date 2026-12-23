//! Quake 3's sky box: six pictures around the camera, seen through the surfaces a `skyparms`
//! material covers. Alice and Elite Force II have sky rooms instead.
use macroquad::models::Vertex;
use macroquad::prelude::*;

/// The pictures' name endings, each with the ways its picture's right, top and middle lie.
pub const FACES: [(&str, Vec3, Vec3, Vec3); 6] = [
    ("rt", Vec3::NEG_Y, Vec3::Z, Vec3::X),
    ("lf", Vec3::Y, Vec3::Z, Vec3::NEG_X),
    ("bk", Vec3::X, Vec3::Z, Vec3::Y),
    ("ft", Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
    ("up", Vec3::NEG_Y, Vec3::NEG_X, Vec3::Z),
    ("dn", Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
];
/// Half the box's width: beyond every map, and its corners inside the view's far plane.
const REACH: f32 = 30_000.;

/// The parts of the box's `face` seen from `camera` through these triangles.
pub fn seen(face: usize, triangles: impl Iterator<Item = [Vec3; 3]>, camera: Vec3) -> (Vec<Vertex>, Vec<u16>) {
    let (_, right, top, middle) = FACES[face];
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    for triangle in triangles {
        let mut shape = triangle.map(|p| p - camera).to_vec();
        for side in [middle - right, middle + right, middle - top, middle + top] {
            shape = clip(&shape, side);
        }
        // Edge on, or right at the eye.
        if shape.len() < 3 || shape.iter().any(|p| p.dot(middle) < 1e-3) || vertices.len() + shape.len() > u16::MAX as usize {
            continue;
        }
        let first = vertices.len() as u16;
        vertices.extend(shape.iter().map(|p| {
            let p = *p / p.dot(middle);
            Vertex {
                position: camera + p * REACH,
                uv: vec2(0.5 + p.dot(right) * 0.5, 0.5 - p.dot(top) * 0.5),
                color: [255; 4],
                normal: Vec4::ZERO,
            }
        }));
        for i in 1..shape.len() as u16 - 1 {
            indices.extend([first, first + i, first + i + 1]);
        }
    }
    (vertices, indices)
}

/// What of a convex shape is on the side of the plane through the origin that `normal` points to.
fn clip(shape: &[Vec3], normal: Vec3) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        let (da, db) = (a.dot(normal), b.dot(normal));
        if da >= 0. {
            out.push(a);
        }
        if (da >= 0.) != (db >= 0.) {
            out.push(a + (b - a) * (da / (da - db)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_ahead_shows_the_face_ahead_the_right_way_round() {
        let eye = vec3(10., 20., 30.);
        // A small triangle ahead (east), up and to the left (north).
        let wall = [vec3(100., 10., 10.), vec3(100., 20., 10.), vec3(100., 10., 20.)].map(|p| p + eye);
        let (v, i) = seen(0, [wall].into_iter(), eye);
        assert_eq!((v.len(), i.len()), (3, 3));
        assert!(v.iter().all(|v| v.uv.x < 0.5 && v.uv.y < 0.5), "left of the middle and above it");
        for (from, to) in wall.iter().zip(&v) {
            let (a, b) = ((*from - eye).normalize(), (to.position - eye).normalize());
            assert!(a.distance(b) < 1e-5, "on the same line of sight");
        }
        assert!((1..6).all(|face| seen(face, [wall].into_iter(), eye).1.is_empty()));
    }

    #[test]
    fn a_wide_ceiling_is_shared_between_faces() {
        let roof = [vec3(-900., -900., 100.), vec3(900., -900., 100.), vec3(0., 900., 100.)];
        let shown = (0..6).filter(|&f| !seen(f, [roof].into_iter(), Vec3::ZERO).1.is_empty()).collect::<Vec<_>>();
        assert_eq!(shown, [0, 1, 2, 3, 4], "all but the floor");
        for f in shown {
            let (v, _) = seen(f, [roof].into_iter(), Vec3::ZERO);
            assert!(v.iter().all(|v| (-1e-4..=1.0001).contains(&v.uv.x) && (-1e-4..=1.0001).contains(&v.uv.y)));
        }
    }
}
