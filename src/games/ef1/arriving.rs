//! What shows a character coming and going, and a Borg's eye (`efgamex86.dll`, read without running
//! it: arrivals `0x2009b940` and `0x2009ba30`, scripts' events `0x200a7f00`, the glow `0x2001d4c0`, the
//! motes `0x2004bc50`, the Borg's way `0x20039cf0`, the eye `0x20030a07`, only for the Borg's side).
//!
//! The side a character plays for says how it arrives; one with spawn flag 32 just stands there.
//! In the Federation's transporter it glows for four seconds, and is itself seen for the last two
//! of them arriving and the first two leaving.
//!
//! Assumed: how the stasis creatures' and species 8472's lights look, that a scavenger is seen all through its
//! glow, that those who come by a tint fade in instead, and that the spot at the beam's end is on this side
//! of what it falls on.
use crate::arena::script::figures;
use crate::arena::script::fx::{self, beaming::{self, EyeBeam, Puff}};
use crate::arena::script::world::World;
use macroquad::prelude::{vec3, Vec3};
use macroquad::rand::gen_range;

/// The Borg's eye.
pub const EYE: EyeBeam = EyeBeam {
    side: "borg",
    // Every Borg head has this tag at its eye.
    tag: "tag_ear",
    reach: 1024.,
    shader: "gfx/effects/whitelaser",
    width: (0.35, 0.1),
    flicker: 0.5,
    tint: [255, 0, 0],
    spot: "gfx/misc/borgeyeflare",
    at_eye: (1., 3., 1.),
    at_end: (1., 3., 0.9),
};

/// What is heard as the stasis creatures come and go.
pub(super) const STASIS: &str = "sound/movers/stasistransporter.mp3";

/// How long the transporter takes, in seconds, and for how much of it the body is not seen.
const BEAM: f32 = 4.;
const UNSEEN: f32 = 2.;
/// How long those who fade take to.
const FADE: f32 = 0.5;
const MOTES: usize = 60;

/// One arrives, its origin (24 above its feet) where it stands, in the way of its side.
pub fn arrive(world: &mut World, id: usize, team: &str) {
    match team {
        "starfleet" => transport(world, id, true),
        "borg" => borg(world, id),
        "scavengers" | "klingon" | "malon" | "hirogen" | "imperial" => scavenge(world, id),
        "stasis" => lights(world, id, STASIS),
        "species8472" => {
            lights(world, id, "sound/enemies/species8472/8472in.wav");
            beaming::appear(world, id, true, 0., FADE);
        }
        "forge" => beaming::appear(world, id, true, 0., FADE),
        _ => {}
    }
}

/// The short names the original's table (`0x200d8c08`) has beside the `EV_` ones.
const SHORT: [(&str, &str); 8] = [
    ("BEAMDOWN", "BEAM_DOWN"),
    ("BEAMUP", "BEAM_UP"),
    ("SCAVTELEPORT", "SCAV_TELEPORT"),
    ("STASISBEAMIN", "STASIS_BEAM_IN"),
    ("STASISBEAMOUT", "STASIS_BEAM_OUT"),
    ("DISINTEGRATE", "DISINTEGRATE"),
    ("BORGTELEPORT", "BORG_TELEPORT_FX"),
    ("8472BEAMOUT", "8472_BEAM_OUT"),
];

/// What a script's `SET_EVENT` shows on something. Says after how many seconds the thing is gone
/// for good, if it goes; nothing at all for a name that isn't known.
pub fn event(world: &mut World, id: usize, name: &str) -> Option<Option<f32>> {
    let name = name.trim().to_ascii_uppercase();
    let person = world.ents[id].figure.is_some();
    let known = SHORT.iter().find(|(short, _)| *short == name).map(|(_, long)| *long);
    match known.or(name.strip_prefix("EV_"))? {
        "BEAM_DOWN" => {
            transport(world, id, false);
            return Some((id != world.player).then_some(BEAM));
        }
        "BEAM_UP" => transport(world, id, true),
        "SCAV_TELEPORT" => scavenge(world, id),
        "DISINTEGRATE" => glow(world, id, "powerups/disrupt", 2.),
        // The rest are for characters only.
        "STASIS_BEAM_IN" | "STASIS_BEAM_OUT" if person => lights(world, id, STASIS),
        "BORG_TELEPORT_FX" if person => borg(world, id),
        "8472_BEAM_OUT" if person => beaming::appear(world, id, false, 0., FADE),
        "STASIS_BEAM_IN" | "STASIS_BEAM_OUT" | "BORG_TELEPORT_FX" | "8472_BEAM_OUT" => {}
        _ => return None,
    }
    Some(None)
}

/// Where it is, as the original counts it: the player's place is 24 above the feet.
fn middle(world: &World, id: usize) -> Vec3 {
    world.ents[id].origin + if id == world.player { Vec3::Z * 24. } else { Vec3::ZERO }
}

fn glow(world: &mut World, id: usize, shader: &str, seconds: f32) {
    if world.ents[id].figure.is_some() {
        beaming::glow(world, id, shader, seconds);
    }
}

/// The transporter: a sound, two pairs of flares half a second apart that part above and below, and
/// the glow over whoever comes or goes.
pub(super) fn transport(world: &mut World, id: usize, arriving: bool) {
    let at = middle(world, id);
    world.say_sound("sound/world/transporter.wav".into(), at, false);
    for (after, shader, radius, growth) in [(0., "gfx/misc/trans1", 3., 6.), (0.5, "gfx/misc/trans2", 5., 26.)] {
        for way in [1., -1.] {
            beaming::puff(world, at + Vec3::Z * 8., Puff { shader, after, life: 2.4, velocity: Vec3::Z * 26. * way, accel: Vec3::Z * -11. * way, radius, growth, roll: 0. });
        }
    }
    glow(world, id, "powerups/beameffect", BEAM);
    if world.ents[id].figure.is_some() {
        beaming::appear(world, id, arriving, if arriving { UNSEEN } else { BEAM - UNSEEN }, 0.);
    }
}

fn scavenge(world: &mut World, id: usize) {
    let at = middle(world, id);
    world.say_sound("sound/enemies/scav/transout.wav".into(), at, false);
    glow(world, id, "powerups/scavbeameffect", 1.);
}

/// For a second flares rush up from below and down from above, round a shaft that fades.
pub(super) fn borg(world: &mut World, id: usize) {
    const FLARE: &str = "gfx/misc/borgflare";
    let at = middle(world, id);
    world.say_sound("sound/enemies/borg/borgbeam.wav".into(), at, false);
    beaming::shaft(world, FLARE, at - Vec3::Z * 32., at + Vec3::Z * 64., 32., 1.5);
    for round in 0..20 {
        for way in [1., -1.] {
            for _ in 0..8 {
                let from = at + vec3(gen_range(-16., 16.), gen_range(-16., 16.), -32. * way + gen_range(-4., 4.));
                let velocity = Vec3::Z * way * gen_range(128., 384.);
                // It comes to rest as it ends.
                beaming::puff(world, from, Puff { shader: FLARE, after: round as f32 * 0.05, life: 0.5, velocity, accel: velocity * -2., radius: gen_range(0.1, 2.), growth: 0., roll: gen_range(0., 360.) });
            }
        }
    }
}

/// Lights that hang about the body for a while.
pub(super) fn lights(world: &mut World, id: usize, sound: &str) {
    let at = middle(world, id);
    world.say_sound(sound.to_owned(), at, false);
    let half = world.ents[id].figure.as_ref().map_or(vec3(14., 14., 28.), |f| f.state.half());
    let feet = world.ents[id].figure.as_ref().map_or(at - Vec3::Z * 24., |f| figures::drawn_at(&world.ents[id], f) - Vec3::Z * 24.);
    for _ in 0..MOTES {
        let from = feet + vec3(gen_range(-half.x, half.x), gen_range(-half.y, half.y), gen_range(0., half.z * 2.));
        fx::mote(world, "gfx/effects/portal_flare", from, Vec3::Z * gen_range(2., 14.), gen_range(1., 2.5), gen_range(BEAM * 0.35, BEAM));
    }
}
