//! The zoom of the scope, which every weapon shares.
use super::display::DIGITS;
use crate::arena::script::arms::{Picture, ZoomStage};
use crate::arena::script::world::World;
use macroquad::prelude::Color;

/// The player's own view and the closest the scope goes, in degrees. The first is the program's
/// `cg_fov` default.
const WIDE: f32 = 80.;
const CLOSE: f32 = 5.;
/// It is this far of the way at once, and all the way after `1 - AT_ONCE` of `SPAN` seconds.
const AT_ONCE: f32 = 0.3;
const SPAN: f32 = 1.5;
/// How often the sound of its closing is played, and how long the scope takes to show.
const LOOP: f32 = 0.3;
const SHOWN: f32 = 0.1;

fn heard(world: &mut World, name: &str) {
    let eye = world.arsenal.eye;
    super::weapons::heard(world, &format!("sound/interface/{name}.wav"), eye);
}

/// Each frame that isn't paused. As the program has it: `+zoom` held closes in, letting go keeps
/// the view as close as it came, and pressing it again leaves.
pub fn tick(world: &mut World) {
    let now = world.time;
    let held = world.arms.zoom.held;
    let pressed = held && !world.arms.zoom.was_held;
    world.arms.zoom.was_held = held;
    if world.player_health <= 0. || world.cinematic || world.view().is_some() {
        (world.arms.zoom.stage, world.arsenal.sight) = (ZoomStage::Out, 0.);
        return;
    }
    match world.arms.zoom.stage {
        ZoomStage::Out if pressed => {
            (world.arms.zoom.stage, world.arms.zoom.since, world.arms.zoom.sounded) = (ZoomStage::Closing, now, now);
            heard(world, "zoomstart");
        }
        ZoomStage::Closing if !held => world.arms.zoom.stage = ZoomStage::Held,
        ZoomStage::Held if pressed => {
            (world.arms.zoom.stage, world.arms.zoom.since, world.arsenal.sight) = (ZoomStage::Out, now, 0.);
            heard(world, "zoomend");
        }
        _ => {}
    }
    if world.arms.zoom.stage == ZoomStage::Closing {
        let way = AT_ONCE + (now - world.arms.zoom.since) / SPAN;
        world.arsenal.sight = (WIDE - (WIDE - CLOSE) * way).max(CLOSE);
        if world.arsenal.sight > CLOSE && now - world.arms.zoom.sounded >= LOOP {
            world.arms.zoom.sounded = now;
            heard(world, "zoomloop");
        }
    }
}

/// The scope over the view, while zoomed: its dark rim, the gauges at its sides, a mark on each
/// that draws to the middle as it closes in, and the figure it reads.
pub fn pictures(world: &World, out: &mut Vec<Picture>) {
    let sight = world.arsenal.sight;
    if sight <= 0. {
        return;
    }
    // It fades in from the press that began it.
    let lit = if world.arms.zoom.stage == ZoomStage::Closing { ((world.time - world.arms.zoom.since) / SHOWN).clamp(0., 1.) } else { 1. };
    let white = Color::new(1., 1., 1., lit);
    let mut put = |image: &str, x: f32, y: f32, w: f32, h: f32, colour: Color| out.push(Picture { image: image.into(), x, y, w, h, colour });
    put("gfx/misc/zoom_mask2.tga", 0., 0., 640., 480., white);
    // Each gauge is one picture and its turnings: a negative size draws it mirrored.
    for (image, x, y, w, h) in [("ctrl2", 565., 241., -35., -170.), ("ctrl", 110., 241., -35., -170.), ("ctrl", 530., 239., 35., 170.), ("ctrl2", 75., 239., 35., 170.)] {
        put(&format!("gfx/2d/zoom_{image}"), x, y, w, h, white);
    }
    for (image, x, y, w, h) in [("", 542., 245., 10., 108.), ("2", 542., 127., 10., 108.), ("2", 98., 352., -10., -108.), ("", 98., 235., -10., -108.)] {
        put(&format!("gfx/misc/zoom_insert{image}"), x, y, w, h, white);
    }
    let tint = Color::new(0.85, 0.55, 0.75, lit);
    let step = 6. * (26. - (WIDE - sight) / (WIDE - CLOSE) * 26.).clamp(0., 17.).floor();
    for x in [540., 88.] {
        for y in [230. - step, 245. + step] {
            put("gfx/interface/weapon_box", x, y, 12., 5., tint);
        }
    }
    let figure = ((120. - sight) * 500.).round().clamp(0., 99999.) as u32;
    for (i, c) in format!("{figure:>5}").chars().enumerate() {
        if let Some(digit) = c.to_digit(10) {
            put(&format!("gfx/2d/numbers/t_{}", DIGITS[digit as usize]), 468. + 10. * i as f32, 100., 10., 18., tint);
        }
    }
}

#[cfg(test)]
mod tests;
