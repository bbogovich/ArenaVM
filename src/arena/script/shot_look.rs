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

/// A handful of lights that keep near one place, each going its own round there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lights {
    pub each: &'static [Part],
    pub count: usize,
    /// How far they stray, and how many seconds a round of the slowest takes.
    pub stray: f32,
    pub round: f32,
}
impl Lights {
    /// Where one of them is, from the middle, at a time.
    pub fn at(&self, nth: usize, time: f32) -> Vec3 {
        let turn = |often: f32| ((time / self.round.max(0.01)) * often + nth as f32 / self.count.max(1) as f32) * std::f32::consts::TAU;
        Vec3::new(turn(1.).cos(), (turn(1.3) + nth as f32).sin(), (turn(1.7) + 2. * nth as f32).cos() * 0.7) * self.stray
    }
    pub fn draw(&self, middle: Vec3, time: f32, out: &mut Vec<Draw>) {
        for nth in 0..self.count {
            draw(self.each, middle + self.at(nth, time), Vec3::ZERO, out);
        }
    }
}

/// Everything in the level that is seen as lights.
pub fn lights(world: &super::world::World, out: &mut Vec<Draw>) {
    for e in world.ents.iter().filter(|e| !e.removed && !e.hidden) {
        if let Some(lights) = e.fixture.as_ref().and_then(|f| f.lights) {
            lights.draw(e.origin, world.time, out);
        }
    }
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

    /// TC-4 (R-EF-003.C4): lights stay near their middle, apart from each other, and move.
    #[test]
    fn lights_go_round_near_their_middle() {
        const EACH: &[Part] = &[Part::Sprite { shader: "glow", radius: (4., 4.), alpha: (1., 1.), tint: [1.; 3], rolls: false }];
        let lights = Lights { each: EACH, count: 6, stray: 20., round: 3. };
        let mut out = Vec::new();
        lights.draw(vec3(100., 0., 0.), 1., &mut out);
        assert_eq!(out.len(), 6);
        for n in 0..6 {
            assert!(lights.at(n, 1.).abs().max_element() <= 20.);
            assert!(lights.at(n, 1.).distance(lights.at(n, 1.2)) > 1.);
            assert!((0..n).all(|m| lights.at(n, 1.).distance(lights.at(m, 1.)) > 1.));
        }
    }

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
