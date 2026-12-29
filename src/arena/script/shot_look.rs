//! A shot drawn from the images its game's data names for it: sprites on the shot, made anew
//! every frame, and a tail lying back along its flight. The game's rules say which.

use super::fx::{Draw, Shape};
use macroquad::math::Vec3;
use macroquad::rand::gen_range;

/// One part of a shot's look. Where a pair of numbers is given, each frame takes one between them.
#[derive(Debug, PartialEq)]
pub enum Part {
    /// An image facing the view, on the shot.
    Sprite { shader: &'static str, radius: (f32, f32), alpha: (f32, f32), tint: [f32; 3], rolls: bool },
    /// A streak from the shot back the way it came.
    Tail { shader: &'static str, length: f32, width: (f32, f32), alpha: f32 },
}

fn between((low, high): (f32, f32)) -> f32 {
    if high > low { gen_range(low, high) } else { low }
}

fn color(tint: [f32; 3], alpha: f32) -> [u8; 4] {
    [tint[0], tint[1], tint[2], alpha].map(|c| (c.clamp(0., 1.) * 255.) as u8)
}

/// What a shot at `at`, moving at `velocity`, is drawn as this frame.
pub fn draw(parts: &[Part], at: Vec3, velocity: Vec3, out: &mut Vec<Draw>) {
    for part in parts {
        out.push(match *part {
            Part::Sprite { shader, radius, alpha, tint, rolls } => Draw {
                shader: shader.to_owned(),
                shape: Shape::Sprite { center: at, scale: 2. * between(radius), absolute: true, roll: if rolls { between((0., 360.)) } else { 0. }, facing: None },
                color: color(tint, between(alpha)),
            },
            Part::Tail { shader, length, width, alpha } => Draw {
                shader: shader.to_owned(),
                shape: Shape::Streak { tail: at - velocity.normalize_or_zero() * length, head: at, width: between(width) },
                color: color([1.; 3], alpha),
            },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::vec3;

    #[test]
    fn a_shot_is_drawn_as_its_sprites_and_tail() {
        const LOOK: &[Part] = &[
            Part::Tail { shader: "tail", length: 64., width: (1.5, 1.5), alpha: 0.4 },
            Part::Sprite { shader: "glow", radius: (6., 6.), alpha: (1., 1.), tint: [1., 0.5, 0.], rolls: false },
        ];
        let mut out = Vec::new();
        draw(LOOK, vec3(100., 0., 0.), vec3(500., 0., 0.), &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!((out[0].shader.as_str(), out[0].color), ("tail", [255, 255, 255, 102]));
        let Shape::Streak { tail, head, width } = out[0].shape else { panic!("no tail") };
        assert_eq!((tail, head, width), (vec3(36., 0., 0.), vec3(100., 0., 0.), 1.5));
        assert_eq!((out[1].shader.as_str(), out[1].color), ("glow", [255, 127, 0, 255]));
        let Shape::Sprite { center, scale, absolute, roll, .. } = out[1].shape else { panic!("no sprite") };
        assert_eq!((center, scale, absolute, roll), (vec3(100., 0., 0.), 12., true, 0.));
    }
}
