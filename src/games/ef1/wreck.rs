//! What a broken model throws and shows (efgamex86.dll, read and never run): chunks by its
//! `material` key, or its own `_c1` piece, and unless it is quiet an explosion, sparks and smoke.
use super::fixtures::{key, number};
use crate::arena::script::fx::wreck::{Scatter, Wreck};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::collections::BTreeMap;
use std::rc::Rc;

type Keys = BTreeMap<String, String>;

const METAL: &str = "sound/weapons/explosions/metalexplode.wav";

fn numbered(folder: &str, name: &str, n: u32) -> Vec<String> {
    (1..=n).map(|i| format!("models/chunks/{folder}/{name}_{i}.md3")).collect()
}

/// The models a material breaks into, and how they sound. None for one that gives only sparks.
fn material(m: u32) -> (Vec<String>, Option<&'static str>) {
    let glass = || numbered("glass", "glchunks", 6);
    let plain = || numbered("generic", "chunks", 6);
    match m {
        1 => (glass(), Some("sound/weapons/explosions/glassbreak1.wav")),
        2 => (Vec::new(), Some("sound/ambience/spark1.wav")),
        3 => (plain(), None),
        4 => (numbered("borg", "borg", 3), Some(METAL)),
        5 => (numbered("stasis", "stasis", 4), None),
        6 => ([glass(), plain()].concat(), Some("sound/weapons/explosions/glasslcar.wav")),
        _ => (plain(), Some(METAL)),
    }
}

/// The piece the thing's own model may have: the same name ending in `_c1`.
fn own_piece(e: &Keys) -> Option<String> {
    let model = key(e, "model")?.replace('\\', "/").to_ascii_lowercase();
    Some(format!("{}_c1.md3", model.strip_suffix(".md3")?))
}

/// Chunks thrown up and about, to fall and bounce for two seconds. `size` is half the thing's box,
/// which sets how big they are (assumed: the game's rule wasn't worked out).
fn chunks(e: &Keys, models: Vec<String>, size: f32, speed: f32, count: (u32, u32)) -> Scatter {
    let base = (size / 50.).clamp(0.25, 1.0);
    Scatter {
        own: own_piece(e),
        models,
        count,
        jitter: 12.,
        toward: Vec3::Z,
        spread: 0.8,
        speed,
        swing: (0.25, 1.75),
        gravity: 800.,
        bounce: Some((0.2, 0.4)),
        life: (2., 2.),
        size: (0.7 * base, 1.3 * base),
        tumble: 360.,
        ..Default::default()
    }
}

fn sprites(shader: &str, count: (u32, u32), speed: f32, gravity: f32, life: (f32, f32), size: (f32, f32), growth: f32) -> Scatter {
    Scatter {
        shader: shader.into(),
        count,
        jitter: 4.,
        toward: Vec3::Z * 0.5,
        spread: 1.,
        speed,
        swing: (0.5, 1.),
        gravity,
        life,
        size,
        growth,
        fade: true,
        ..Default::default()
    }
}

/// The flash, a ball of two half balls, then sparks and smoke.
fn explosion() -> Vec<Scatter> {
    let half = |pitch: f32| Scatter {
        models: vec!["models/weaphits/explosion.md3".into()],
        shader: "surfaceexplosion".into(),
        count: (1, 1),
        jitter: 6.,
        life: (0.5, 0.5),
        size: (1., 1.),
        // Its frames take it from 32 across to 56.
        growth: 1.5,
        fade: true,
        angles: vec3(pitch, 0., 0.),
        ..Default::default()
    };
    vec![
        half(-90.),
        half(90.),
        sprites("gfx/misc/spark2", (8, 16), 300., 800., (0.3, 0.6), (2., 4.), 0.),
        sprites("gfx/misc/smoke", (3, 4), 30., -20., (0.75, 1.), (16., 24.), 1.5),
    ]
}

/// What a model or station that breaks gives off.
pub(super) fn broken(e: &Keys, half: f32, quiet: bool) -> Rc<Wreck> {
    let (models, sound) = material(number(e, "material").max(0.) as u32);
    let mut scatter = Vec::new();
    if !models.is_empty() {
        scatter.push(chunks(e, models, half, 300., (8, 16)));
    }
    if !quiet {
        scatter.extend(explosion());
    }
    Rc::new(Wreck { sound, scatter })
}

/// A `func_breakable` throws, away from who broke it, chunks of its `material` whose size and number
/// go by the length from corner to corner of its brushes. One that does harm round it explodes too.
/// Material 2 gives only sparks.
pub(super) fn brush(material_of_it: u32, diagonal: f32, away: Vec3, blast: bool) -> Rc<Wreck> {
    let (models, _) = material(material_of_it);
    let size = diagonal / 64.;
    let mut scatter = Vec::new();
    if models.is_empty() {
        scatter.push(sprites("gfx/misc/spark2", (8, 16), 300., 800., (0.3, 0.6), (2., 4.), 0.));
    } else {
        let least = (2. * size).ceil() as u32;
        let scale = size.clamp(0.2, 1.);
        let chunk = chunks(&Keys::new(), models, 0., gen_range(400., 600.), (least, least + 3));
        scatter.push(Scatter { toward: away, size: (0.7 * scale, 1.3 * scale), ..chunk });
    }
    if blast {
        scatter.extend(explosion());
    }
    // Its breaking is heard already (`breakable`).
    Rc::new(Wreck { sound: None, scatter })
}

/// A turret throws the usual chunks and eight faster ones, and explodes.
pub(super) fn turret(e: &Keys, half: f32) -> Rc<Wreck> {
    let mut wreck = (*broken(e, half, false)).clone();
    let (models, _) = material(number(e, "material").max(0.) as u32);
    if !models.is_empty() {
        wreck.scatter.push(chunks(e, models, half, 400., (8, 8)));
    }
    Rc::new(wreck)
}

/// A barrel only explodes (assumed).
pub(super) fn barrel() -> Rc<Wreck> {
    Rc::new(Wreck { sound: None, scatter: explosion() })
}

#[cfg(test)]
#[path = "wreck_tests.rs"]
mod tests;
