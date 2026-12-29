//! What a `func_explodeobject` throws as it breaks: `amount` pieces, each a model out of its
//! `debrismodel` list, from somewhere inside its brushes (gamex86.dll `0x101fa9ac`, `0x101fa728`,
//! `0x1026893c`; static reading). Gravity, the bounce and the fading are assumed.
use crate::arena::script::fx::debris::Debris;
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// Spawn flags: pieces of any size, and the metal or else the rock pieces of the game's own.
const SIZED_AT_RANDOM: u32 = 0x8;
const METAL: u32 = 0x20;
const ROCK: u32 = 0x40;
const PIECES: f32 = 2.;
const SIDEWAYS: f32 = 100.;
const MOST_SIDEWAYS: f32 = 400.;
const UP: (f32, f32) = (200., 300.);
const MOST_UP: f32 = 600.;
const SPIN: f32 = 600.;
const STAYS: f32 = 8.;
const FADES: f32 = 1.;
const GRAVITY: f32 = 800.;
const BOUNCE: f32 = 0.4;
/// The most one break may throw, whatever a map says.
const MOST_PIECES: f32 = 64.;

pub fn thrown(keys: &BTreeMap<String, String>, bounds: (Vec3, Vec3)) -> Option<Debris> {
    let number = |name: &str, or: f32| keys.get(name).and_then(|v| v.trim().parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(or);
    let flags = number("spawnflags", 0.) as u32;
    let own = match () {
        _ if flags & METAL != 0 => Some("metal"),
        _ if flags & ROCK != 0 => Some("rock"),
        _ => None,
    };
    let mut models: Vec<String> = own.into_iter().flat_map(|kind| (1..=3).map(move |i| format!("fx/fx_debris_{kind}{i}.tik"))).collect();
    let listed = keys.get("debrismodel").map_or("", String::as_str);
    models.extend(listed.split_whitespace().map(|m| m.replace('\\', "/")));
    if models.is_empty() {
        return None;
    }
    let severity = number("severity", 1.).max(0.);
    let sideways = (SIDEWAYS * severity).min(MOST_SIDEWAYS);
    let up = |speed: f32| (speed * severity).clamp(UP.0, MOST_UP);
    let scale = if flags & SIZED_AT_RANDOM != 0 { (0., 0.75 * number("scale", 1.)) } else { (1., 1.) };
    Some(Debris {
        models,
        count: number("amount", PIECES).clamp(0., MOST_PIECES) as u32,
        bounds,
        velocity: (vec3(-sideways, -sideways, up(UP.0)), vec3(sideways, sideways, up(UP.1))),
        spin: (0., SPIN),
        scale,
        gravity: GRAVITY,
        bounce: BOUNCE,
        stays: STAYS,
        fades: FADES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// Issue #102: the map's list, amount and severity; the DLL's figures where it says nothing.
    #[test]
    fn a_brush_throws_what_its_map_lists() {
        let bounds = (Vec3::ZERO, Vec3::splat(64.));
        let d = thrown(&keys(&[("debrismodel", "efx/a.tik efx/b.tik")]), bounds).unwrap();
        assert_eq!((d.models.as_slice(), d.count, d.scale), (["efx/a.tik".to_owned(), "efx/b.tik".to_owned()].as_slice(), 2, (1., 1.)));
        assert_eq!(d.velocity, (vec3(-100., -100., 200.), vec3(100., 100., 300.)));
        let d = thrown(&keys(&[("debrismodel", "efx/a.tik"), ("amount", "8"), ("severity", "5"), ("spawnflags", "8")]), bounds).unwrap();
        assert_eq!((d.count, d.velocity, d.scale), (8, (vec3(-400., -400., 600.), vec3(400., 400., 600.)), (0., 0.75)));
        let d = thrown(&keys(&[("spawnflags", "164"), ("severity", "0.5")]), bounds).unwrap();
        assert_eq!(d.models, ["fx/fx_debris_metal1.tik", "fx/fx_debris_metal2.tik", "fx/fx_debris_metal3.tik"]);
        assert_eq!(d.velocity, (vec3(-50., -50., 200.), vec3(50., 50., 200.)));
        assert_eq!(thrown(&keys(&[("doexplosion", "fx_x.tik")]), bounds), None);
    }
}
