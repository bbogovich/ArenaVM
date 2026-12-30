//! TC (R-EF-006): what shows someone coming, going or giving off a beam from the eye.
use super::*;
use crate::games::Rules;
use crate::parts::{Assembly, Model, Part, Skin};
use std::rc::Rc;

const PUFF: Puff = Puff { shader: "flare", after: 0.5, life: 1., velocity: Vec3::new(0., 0., 10.), accel: Vec3::ZERO, radius: 3., growth: 6., roll: 0. };

fn someone() -> Box<Figure> {
    Figure::new(figures::State { scale: 1., ..Default::default() })
}

/// A sprite that is to come later neither shows nor moves until then.
#[test]
fn a_sprite_waits_for_its_moment() {
    let mut world = World::default();
    puff(&mut world, Vec3::ZERO, PUFF);
    let sprite = |world: &World| match draws(world).0.first().map(|d| (&d.shape, d.color[3])) {
        Some((Shape::Sprite { center, scale, .. }, alpha)) => Some((center.z, *scale, alpha)),
        _ => None,
    };
    for _ in 0..4 {
        world.time += 0.1;
        tick(&mut world, None, 0.1);
        assert!(sprite(&world).is_none(), "{}", world.time);
    }
    for _ in 0..6 {
        world.time += 0.1;
        tick(&mut world, None, 0.1);
    }
    // Half a second on: up by five, three wider each way, half faded.
    let (z, scale, alpha) = sprite(&world).unwrap();
    assert!((z - 5.).abs() < 1.1 && (scale - 12.).abs() < 0.2 && (120..=135).contains(&alpha), "{z} {scale} {alpha}");
    world.time += 0.6;
    tick(&mut world, None, 0.6);
    assert!(sprite(&world).is_none());
}

/// The glow is at its full strength from first to last.
#[test]
fn a_glow_is_steady() {
    let mut world = World::default();
    let id = world.add_named(Ent { figure: Some(someone()), ..Default::default() });
    glow(&mut world, id, "sheen", 4.);
    let shown = |world: &World| world.beams().first().map(|(_, _, _, shader, strength)| (shader.clone(), *strength));
    for time in [0., 0.1, 2., 3.9] {
        world.time = time;
        assert_eq!(shown(&world), Some(("sheen".into(), 1.)), "{time}");
    }
    world.time = 4.1;
    assert_eq!(shown(&world), None);
    // Nobody hidden has one.
    world.time = 1.;
    world.ents[id].hidden = true;
    assert_eq!(shown(&world), None);
}

/// Out of sight until its moment, and then there at once or by and by.
#[test]
fn a_body_comes_and_goes_when_it_should() {
    for (there, after, over, before, during) in [(true, 2., 0., 0., 1.), (false, 2., 0., 1., 0.), (true, 0., 1., 0.5, 1.)] {
        let mut world = World::default();
        let id = world.add_named(Ent { figure: Some(someone()), ..Default::default() });
        appear(&mut world, id, there, after, over);
        let mut seen = Vec::new();
        for _ in 0..5 {
            for _ in 0..5 {
                world.tick(0.1, Vec3::ZERO, false);
            }
            seen.push(world.ents[id].alpha.unwrap_or(1.));
        }
        assert!((seen[0] - before).abs() < 0.11 && (seen[4] - during).abs() < 0.01, "{there} {after} {over}: {seen:?}");
    }
}

/// The same moment always gives the same beam, and nothing of it is drawn from the level's chances.
#[test]
fn an_eyes_flicker_stays_within_bounds() {
    let some = (0..500).map(|n| unsteady(n as f32 * 0.016, 7, 1)).collect::<Vec<_>>();
    assert!(some.iter().all(|n| (0. ..=1.).contains(n)));
    let mean = some.iter().sum::<f32>() / 500.;
    assert!((mean - 0.5).abs() < 0.08, "{mean}");
    assert_eq!(unsteady(1.5, 7, 1), unsteady(1.5, 7, 1));
}

/// A game that has no such beam draws none.
#[test]
fn only_a_game_with_the_beam_draws_it() {
    let mut world = World::default();
    let mut figure = someone();
    figure.state.beam = true;
    world.add_named(Ent { figure: Some(figure), ..Default::default() });
    let mut out = Vec::new();
    assert!(Rules::NONE.eye_beam.is_none());
    eyes(&world, |_, _| 1., &mut out);
    assert!(out.is_empty());
}

const EYES: Rules = Rules { eye_beam: Some(&EyeBeam { side: "red", tag: "tag_eye", reach: 100., shader: "line", width: (1., 0.), flicker: 0., tint: [1, 2, 3], spot: "spot", at_eye: (1., 1., 1.), at_end: (1., 1., 1.) }), ..Rules::NONE };

/// The beam comes from the tag of the head and goes where the tag looks, up to what is in its way;
/// only of one of that side who is alive and in sight.
#[test]
fn an_eyes_beam_starts_at_the_heads_tag() {
    let head = |tag: &str| {
        let model = Rc::new(Model::parse(&crate::parts::tests::small_md3(tag, "a"), "head").unwrap());
        figures::Body { assembly: Assembly::single(Part::new(model, Skin::default())), legs: vec![], torso: vec![], head: Some(0), faces: vec![], held: None, clips: Default::default(), made: Rc::new(()) }
    };
    let beam = |tag: &str, change: fn(&mut Figure)| {
        let mut world = World { rules: &EYES, ..Default::default() };
        let mut figure = someone();
        (figure.state.beam, figure.state.team, figure.body) = (true, "red".into(), Some(head(tag)));
        change(&mut figure);
        world.add_named(Ent { origin: vec3(10., 0., 50.), figure: Some(figure), ..Default::default() });
        let mut out = Vec::new();
        eyes(&world, |_, _| 0.5, &mut out);
        out.iter().find_map(|d| match d.shape { Shape::Beam { from, to, .. } => Some((from, to)), _ => None })
    };
    // The tag of the made-up head is at 1, 0, 10 of it.
    assert_eq!(beam("tag_eye", |_| {}), Some((vec3(11., 0., 60.), vec3(61., 0., 60.))));
    assert_eq!(beam("tag_other", |_| {}), Some((vec3(10., 0., 50.), vec3(60., 0., 50.))));
    assert_eq!(beam("tag_eye", |f| f.state.dead = true), None);
    assert_eq!(beam("tag_eye", |f| f.state.beam = false), None);
    assert_eq!(beam("tag_eye", |f| f.state.team = "blue".into()), None);
}
