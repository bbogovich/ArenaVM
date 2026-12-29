//! What shows a character arriving (`efgamex86.dll` `0x2009b940`, read without running it): the
//! side it plays for says which beam, with its sound. One with spawn flag 32 has none.
//!
//! The motes are an approximation: the original also lays a glow over the model and fades some
//! sides in, which is not done, and their size and number are assumed.
use crate::arena::script::fx;
use crate::arena::script::world::World;
use macroquad::prelude::{vec3, Vec3};
use macroquad::rand::gen_range;

/// The sound and the look of each side's arrival; the sides not named make none.
fn beam(team: &str) -> Option<(Option<&'static str>, &'static str)> {
    match team {
        "starfleet" => Some((Some("sound/world/transporter.wav"), "gfx/misc/spark2")),
        "borg" => Some((Some("sound/enemies/borg/borgbeam.wav"), "gfx/misc/borgflare")),
        "scavengers" | "klingon" | "malon" | "hirogen" | "imperial" => Some((Some("sound/enemies/scav/transout.wav"), "gfx/misc/spark")),
        "stasis" => Some((Some("sound/movers/stasistransporter.mp3"), "gfx/effects/portal_flare")),
        "species8472" => Some((Some("sound/enemies/species8472/8472in.wav"), "gfx/effects/portal_flare")),
        _ => None,
    }
}

const MOTES: usize = 60;
/// How long it lasts, in seconds: the original's.
const LASTS: f32 = 4.;

/// One of `team` arrives, its origin (24 above its feet) at `at`.
pub fn arrive(world: &mut World, team: &str, at: Vec3) {
    let Some((sound, look)) = beam(team) else { return };
    if let Some(sound) = sound {
        world.say_sound(sound.to_owned(), at, false);
    }
    for _ in 0..MOTES {
        let from = at + vec3(gen_range(-14., 14.), gen_range(-14., 14.), gen_range(-24., 32.));
        fx::mote(world, look, from, Vec3::Z * gen_range(2., 14.), gen_range(1., 2.5), gen_range(LASTS * 0.35, LASTS));
    }
}
