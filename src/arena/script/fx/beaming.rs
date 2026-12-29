//! Coming and going in a beam: a glow laid over the body, the sprites and shafts round it, and a
//! body that is there from one moment to the next; and the beam some eyes give off. A game says
//! what each looks like.
use super::*;
use crate::arena::script::figures::{self, Figure};
use crate::arena::script::world::Ent;

/// A sprite in the world.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub shader: &'static str,
    /// Seconds from now until it shows, and how long it lasts then.
    pub after: f32,
    pub life: f32,
    pub velocity: Vec3,
    pub accel: Vec3,
    /// Half its width at first, and what that gains a second.
    pub radius: f32,
    pub growth: f32,
    pub roll: f32,
}

/// Give one off at a place. It fades all its life.
pub fn puff(world: &mut World, at: Vec3, puff: Puff) {
    let born = world.time + puff.after;
    world.fx.particles.push(Particle {
        shader: puff.shader.to_owned(),
        at,
        velocity: puff.velocity,
        accel: puff.accel,
        born,
        dies: born + puff.life,
        scale: puff.radius * 2.,
        scale_rate: puff.growth / puff.radius.max(0.01),
        scale_updown: false,
        alpha: 1.,
        color: Vec3::ONE,
        fade_after: Some(0.),
        fade_in: 0.,
        roll: puff.roll,
        roll_rate: 0.,
        piece: None,
        align: false,
        angles: Vec3::ZERO,
        spin: Vec3::ZERO,
        scale_delay: 0.,
        due: Vec::new(),
        facing: None,
        link: None,
        bounce: None,
        marks: 0,
        mark: None,
        absolute: true,
        overlay: false,
    });
}

/// A shaft of light between two places that fades away in `life` seconds.
pub fn shaft(world: &mut World, shader: &str, from: Vec3, to: Vec3, width: f32, life: f32) {
    let born = world.time;
    world.fx.beams.push(Beam { shader: shader.to_owned(), from, to, width, born, dies: born + life, fade: true });
}

/// Lay a shader over a body at its full strength for some seconds.
pub fn glow(world: &mut World, id: usize, shader: &str, seconds: f32) {
    world.ents[id].beam = Some(TransportBeam { shader: shader.to_owned(), begun: world.time, gathers: seconds, clears: 0., steady: true });
}

/// The body comes into sight, or goes out of it, `after` seconds from now, over `over` seconds.
pub fn appear(world: &mut World, id: usize, there: bool, after: f32, over: f32) {
    let (from, to) = if there { (0., 1.) } else { (1., 0.) };
    let e = &mut world.ents[id];
    e.alpha = Some(from);
    // No time at all would have it over before it is due.
    e.alpha_fade = Some((from, to, world.time + after, over.max(0.001)));
}

/// The beam from the eye of a character that a script gave one.
#[derive(Clone, Copy, Debug)]
pub struct EyeBeam {
    /// Only those of this side give one off.
    pub side: &'static str,
    /// The place on the head it comes from; a head without it gives it off from its own place.
    pub tag: &'static str,
    pub reach: f32,
    /// The line, how wide it is and by how much that changes from moment to moment, either way.
    pub shader: &'static str,
    pub width: (f32, f32),
    /// How much of its strength it may lack.
    pub flicker: f32,
    pub tint: [u8; 3],
    /// The spots at the eye and where it ends.
    pub spot: &'static str,
    /// The least and the most of half their widths, and how strong they are.
    pub at_eye: (f32, f32, f32),
    pub at_end: (f32, f32, f32),
}

/// Where someone's beam begins and the way it goes.
fn eye(e: &Ent, f: &Figure, tag: &str) -> Option<(Vec3, Vec3)> {
    let body = f.body.as_ref()?;
    let head = body.head?;
    let place = body.assembly.places().get(head).copied().flatten()?;
    let part = &body.assembly.parts[head];
    let (at, turn) = part.model.tag(tag, part.pose).map_or((place.translation, place.rotation), |t| (place.point(t.translation * part.scale), place.rotation * t.rotation));
    Some((figures::drawn_at(e, f) + e.rotation * at, (e.rotation * turn * Vec3::X).normalize_or_zero()))
}

/// A number from 0 to 1 that changes with the moment, drawn from nothing the level's own chances
/// come from.
fn unsteady(time: f32, id: usize, which: u32) -> f32 {
    let mut n = time.to_bits() ^ (id as u32).wrapping_mul(0x9e37_79b9) ^ which.wrapping_mul(0x85eb_ca6b);
    for _ in 0..2 {
        n ^= n >> 15;
        n = n.wrapping_mul(0x2c1b_3c6d);
        n ^= n >> 12;
    }
    n as f32 / u32::MAX as f32
}

/// Every eye's beam as it is now: to the first solid thing in its way, by what `sight` answers of
/// the way between two places (1 for all of it).
pub fn eyes(world: &World, sight: impl Fn(Vec3, Vec3) -> f32, out: &mut Vec<Draw>) {
    let Some(look) = world.rules.eye_beam else { return };
    for (id, e) in world.ents.iter().enumerate() {
        let Some(figure) = e.figure.as_ref().filter(|f| f.state.beam && f.state.team == look.side && !f.state.dead && !e.hidden && !e.removed) else { continue };
        let Some((from, way)) = eye(e, figure, look.tag) else { continue };
        let to = from + way * look.reach * sight(from, from + way * look.reach);
        let some = |which| unsteady(world.time, id, which);
        let tint = |strength: f32| [look.tint[0], look.tint[1], look.tint[2], (strength.clamp(0., 1.) * 255.) as u8];
        let width = look.width.0 + look.width.1 * (some(0) * 2. - 1.);
        out.push(Draw { shader: look.shader.into(), shape: Shape::Beam { from, to, width }, color: tint(1. - some(1) * look.flicker) });
        for (which, (low, high, strength), center) in [(2, look.at_eye, from), (3, look.at_end, to - way * 0.5)] {
            let scale = (low + (high - low) * some(which)) * 2.;
            out.push(Draw { shader: look.spot.into(), shape: Shape::Sprite { center, scale, absolute: true, roll: 0., facing: None }, color: tint(strength) });
        }
    }
}

#[cfg(test)]
#[path = "beaming_tests.rs"]
mod tests;
