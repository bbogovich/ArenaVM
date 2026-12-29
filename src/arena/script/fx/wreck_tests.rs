use super::*;
use crate::collision::World as Solid;

fn piece() -> Rc<Piece> {
    let look = Look { shader: "chunk".into(), vertices: vec![(Vec3::ZERO, Vec2::ZERO); 3], indices: vec![0, 1, 2] };
    Rc::new(Piece { surfaces: vec![look], ..Default::default() })
}
fn chunks() -> Scatter {
    Scatter { models: vec!["a.md3".into()], count: (8, 16), jitter: 12., toward: Vec3::Z, spread: 0.8, speed: 300., swing: (0.25, 1.75), gravity: 800., bounce: Some((0.2, 0.4)), life: (2., 2.), size: (0.2, 0.3), tumble: 360., ..Default::default() }
}

#[test]
fn pieces_fly_up_fall_and_are_gone_after_their_time() {
    let solid = Solid::fixture(&[(vec3(-900., -900., -10.), vec3(900., 900., 0.))]);
    let mut world = World::default();
    throw(&mut world, Vec3::Z * 40., &Wreck { sound: None, scatter: vec![chunks()] }, |_, _, _| Some(piece()));
    let thrown = world.fx.particles.len();
    assert!((8..=16).contains(&thrown));
    for step in 0..90 {
        world.time += 0.02;
        super::super::tick(&mut world, Some(&solid), 0.02);
        assert!(world.fx.particles.iter().all(|p| p.at.z >= -0.5), "through the floor at {step}");
    }
    assert_eq!(world.fx.particles.len(), thrown, "still there before 2 s");
    world.time = 2.01;
    super::super::tick(&mut world, Some(&solid), 0.02);
    assert!(world.fx.particles.is_empty());
}

#[test]
fn a_piece_of_its_own_is_used_where_there_is_one_and_the_usual_ones_where_not() {
    let scatter = Scatter { own: Some("own_c1.md3".into()), ..chunks() };
    let wreck = Wreck { sound: None, scatter: vec![scatter] };
    for has_own in [true, false] {
        let mut world = World::default();
        let mut asked = Vec::new();
        throw(&mut world, Vec3::ZERO, &wreck, |_, path, _| {
            asked.push(path.to_owned());
            (has_own || path != "own_c1.md3").then(piece)
        });
        assert_eq!(asked.iter().any(|p| p == "a.md3"), !has_own);
        assert!(!world.fx.particles.is_empty());
    }
}

#[test]
fn a_room_of_things_breaking_at_once_is_held_to_the_limit() {
    let mut world = World::default();
    for _ in 0..1000 {
        throw(&mut world, Vec3::ZERO, &Wreck { sound: None, scatter: vec![chunks()] }, |_, _, _| Some(piece()));
    }
    assert_eq!(world.fx.particles.len(), MAX_PARTICLES);
}
