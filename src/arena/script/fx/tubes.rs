//! An open tube of light, wider at one end than at the other: a ring of flat pieces, the image once
//! on each.
use super::{Draw, Shape};
use macroquad::prelude::*;

/// How many pieces make one round.
const SIDES: usize = 12;

#[derive(Clone, Debug)]
pub struct Tube {
    pub shader: &'static str,
    /// The middle of its low end; it stands straight up from there.
    pub at: Vec3,
    pub height: f32,
    /// How far from the middle it is, below and above.
    pub radii: (f32, f32),
    /// Its colour and strength.
    pub tint: [f32; 4],
    pub dies: f32,
}
impl Tube {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        let on = |nth: usize, radius: f32, up: f32| {
            let (sin, cos) = (nth as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            self.at + vec3(cos * radius, sin * radius, up)
        };
        let color = self.tint.map(|c| (c.clamp(0., 1.) * 255.) as u8);
        for n in 0..SIDES {
            let corners = [on(n, self.radii.1, self.height), on(n + 1, self.radii.1, self.height), on(n + 1, self.radii.0, 0.), on(n, self.radii.0, 0.)];
            out.push(Draw { shader: self.shader.to_owned(), shape: Shape::Quad { corners }, color });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tube_goes_all_round_and_widens() {
        let tube = Tube { shader: "glow", at: vec3(10., 0., 5.), height: 40., radii: (36., 52.), tint: [0.5, 0.4, 1., 0.3], dies: 1. };
        let mut out = Vec::new();
        tube.draw(&mut out);
        assert_eq!((out.len(), out[0].color), (SIDES, [127, 102, 255, 76]));
        let quads: Vec<[Vec3; 4]> = out.iter().map(|d| if let Shape::Quad { corners } = d.shape { corners } else { panic!("not flat") }).collect();
        for (n, quad) in quads.iter().enumerate() {
            assert!(quad[1].distance(quads[(n + 1) % SIDES][0]) < 0.01, "each meets the next");
            assert!((quad[0].distance(vec3(10., 0., 45.)) - 52.).abs() < 0.01 && (quad[3].distance(vec3(10., 0., 5.)) - 36.).abs() < 0.01);
        }
    }
}
