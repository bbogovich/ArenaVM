//! Down a ladder in front of a curved wall: many small faces, each at a hair's angle to the next.
use super::*;
use macroquad::prelude::vec2;

/// A wall to the south that curves out towards its foot, in faces under half a degree apart. As in
/// a level, each face is a piece of its own.
fn curved_wall() -> World {
    const RADIUS: f32 = 400.;
    const FACES: usize = 31;
    let mut world = World::fixture(&[(vec3(-500., -300., -500.), vec3(500., 300., 500.)); FACES]);
    for i in 0..FACES {
        let angle = (i as f32 * 0.46).to_radians();
        let face = crate::bsp::Plane { normal: vec3(0., angle.cos(), angle.sin()), distance: RADIUS * (angle.cos() - 1.) };
        world.fixture_planes(i, [face]);
    }
    world
}

/// TC-1 (R-EF2-009): whoever pushes against a ladder and looks down gets down it, wherever they
/// took hold, straight at it or aslant, and however long the frames are.
#[test]
fn a_climber_isnt_held_where_two_faces_nearly_agree() {
    let world = curved_wall();
    for hz in [30, 60, 90, 145] {
        for wish in [vec2(0., -1.), vec2(0.194, -0.981), vec2(-0.6, -0.8)] {
            for offset in 0..60 {
                let mut player = Player::new(vec3(0., 40., 10. + offset as f32 * 0.137));
                player.ladder = Some(-150.);
                let mut clock = FixedClock::default();
                while player.feet.z > -80. {
                    let before = player.feet;
                    // A fifth of a second at a time.
                    for _ in 0..hz / 5 {
                        clock.advance(1. / hz as f64, &world, &mut player, Controls { wish, run: true, ..Default::default() });
                    }
                    assert!(player.feet.z < before.z - 5., "held at {:?} at {hz} frames a second, pushing {wish:?}", player.feet);
                    assert!(world.body_clear(player.feet), "in the wall at {:?}", player.feet);
                }
            }
        }
    }
}
