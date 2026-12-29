//! TC-4 (R-EF-007): the scope.
use super::*;
use crate::arena::script::arms::ZoomStage;
use crate::arena::script::world::{Ent, Event};
use crate::games::ef1::RULES;

fn world() -> World {
    let mut w = World::default();
    (w.rules, w.player_health, w.time) = (&RULES, 100., 10.);
    let mut player = Ent::default();
    (player.name, player.class) = ("player".into(), "player".into());
    w.player = w.add_named(player);
    w
}
/// Ticks for `seconds` with `+zoom` down or not.
fn hold(w: &mut World, down: bool, seconds: f32) {
    for _ in 0..(seconds * 100.).round() as usize {
        w.time += 0.01;
        w.arms.zoom.held = down;
        tick(w);
    }
}
fn heard(w: &World, name: &str) -> usize {
    w.events.iter().filter(|e| matches!(e, Event::Sound(s, _) if s.ends_with(name))).count()
}

#[test]
fn held_it_closes_in_released_it_stays_pressed_again_it_leaves() {
    let mut w = world();
    hold(&mut w, false, 0.1);
    assert_eq!(w.arsenal.sight, 0.);
    hold(&mut w, true, 0.01);
    // At once three tenths of the way from 80 degrees to 5.
    assert!((w.arsenal.sight - 57.5).abs() < 0.6, "{}", w.arsenal.sight);
    assert_eq!((heard(&w, "zoomstart.wav"), w.arsenal.zoom_fov()), (1, w.arsenal.sight));
    hold(&mut w, true, 0.5);
    let part = w.arsenal.sight;
    assert!((part - (80. - 75. * (0.3 + 0.5 / 1.5))).abs() < 0.6, "{part}");
    hold(&mut w, false, 1.);
    assert_eq!((w.arsenal.sight, w.arms.zoom.stage), (part, ZoomStage::Held));
    hold(&mut w, true, 0.01);
    assert_eq!((w.arsenal.sight, w.arms.zoom.stage, heard(&w, "zoomend.wav")), (0., ZoomStage::Out, 1));
    // Still down, it does not start again.
    hold(&mut w, true, 0.5);
    hold(&mut w, false, 0.1);
    assert_eq!(w.arsenal.sight, 0.);
}

#[test]
fn it_goes_no_closer_than_five_degrees() {
    let mut w = world();
    hold(&mut w, true, 3.);
    assert_eq!(w.arsenal.sight, 5.);
    assert!(heard(&w, "zoomloop.wav") >= 3, "heard while it closes");
    let heard_then = heard(&w, "zoomloop.wav");
    hold(&mut w, true, 1.);
    assert_eq!(heard(&w, "zoomloop.wav"), heard_then, "and not once it is in");
}

#[test]
fn death_and_scenes_leave_it() {
    for how in 0..2 {
        let mut w = world();
        hold(&mut w, true, 0.2);
        hold(&mut w, false, 0.1);
        if how == 0 {
            w.player_health = 0.;
        } else {
            w.cinematic = true;
        }
        hold(&mut w, false, 0.1);
        assert_eq!((w.arsenal.sight, w.arms.zoom.stage), (0., ZoomStage::Out), "{how}");
    }
}

#[test]
fn the_scope_is_drawn_only_while_zoomed() {
    let mut w = world();
    let mut out = Vec::new();
    pictures(&w, &mut out);
    assert!(out.is_empty());
    hold(&mut w, true, 0.3);
    pictures(&w, &mut out);
    let mask = &out[0];
    assert_eq!((mask.image.as_str(), mask.x, mask.y, mask.w, mask.h), ("gfx/misc/zoom_mask2.tga", 0., 0., 640., 480.));
    assert!(out.iter().filter(|p| p.image.contains("zoom_ctrl")).count() == 4);
    // The display's own bars leave the mirrored pieces in.
    let whole = crate::games::ef1::display::pictures(&w);
    assert_eq!(whole.iter().filter(|p| p.image.contains("zoom_")).count(), 9);
    // The marks draw together as it closes in.
    let high = |out: &[Picture]| out.iter().filter(|p| p.image.ends_with("weapon_box")).map(|p| p.y).fold(480., f32::min);
    let before = high(&out);
    hold(&mut w, true, 1.);
    let mut after = Vec::new();
    pictures(&w, &mut after);
    assert!(high(&after) > before, "{} {before}", high(&after));
}
