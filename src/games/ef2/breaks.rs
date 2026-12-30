//! What a `func_explodeobject` and a `func_explodingwall` do as they break (gamex86.dll `0x101fbe0c`,
//! `0x101fa9ac`; `0x10261700`, `0x10261bc0`, `0x102628c4`; static reading). What no map asks for is
//! left out: the `earthquake_` figures, sounds and tag-spawned parts of the one; and the walls that
//! come to rest, land at given angles, or set their own spread and spin.
use super::debris;
use crate::arena::script::breaking::{Blast, Breaks, Flight};
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// Spawn flags of the first: waits of any length, there to be seen, explosions of any size, and
/// none but those `doexplosion` names.
const UNEVEN: u32 = 0x2;
const SHOWN: u32 = 0x4;
const SIZED_AT_RANDOM: u32 = 0x8;
const QUIET: u32 = 0x10;
/// Spawn flag of the second.
const SPINS: u32 = 0x1;

const EFFECT: &str = "fx_explosion.tik";
const HARM: f32 = 120.;
const WAIT: f32 = 0.25;
const JITTER: f32 = 0.25;
const LASTS: f32 = 1.;
/// The most any may go on for, whatever a map says.
const LONGEST: f32 = 60.;
const QUAKE: (f32, f32, f32) = (1., 1., 500.);
const WALL_HEALTH: f32 = 60.;
const WALL_HARM: f32 = 10.;
const WALL_VELOCITY: Vec3 = vec3(0., 0., 280.);
const WALL_SPREAD: f32 = 140.;
const WALL_SPIN: f32 = 600.;
const GRAVITY: f32 = 800.;

pub fn breaks(keys: &BTreeMap<String, String>, bounds: (Vec3, Vec3)) -> Breaks {
    let number = |name: &str, or: f32| keys.get(name).and_then(|v| v.trim().parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(or);
    let flags = number("spawnflags", 0.) as u32;
    if keys.get("classname").is_some_and(|c| c == "func_explodingwall") {
        let way = keys.get("base_velocity").and_then(|v| crate::bsp::vector(v)).unwrap_or(WALL_VELOCITY);
        let harm = number("dmg", WALL_HARM);
        return Breaks {
            blast: Some(Blast { effect: EFFECT.into(), damage: harm, radius: 0., size: (1., 1.) }),
            flight: Some(Flight {
                needs: number("health", WALL_HEALTH),
                velocity: (way - WALL_SPREAD, way + WALL_SPREAD),
                spin: if flags & SPINS != 0 { (0., WALL_SPIN) } else { (0., 0.) },
                gravity: GRAVITY,
                harm,
            }),
            ..Default::default()
        };
    }
    let named = keys.get("doexplosion").filter(|f| !f.is_empty()).map(|f| f.replace('\\', "/"));
    let effect = named.or_else(|| (flags & QUIET == 0).then(|| EFFECT.to_owned()));
    Breaks {
        // One with health has to be shot, and what isn't drawn takes no shots here.
        unseen: flags & SHOWN == 0 && number("health", 0.) == 0.,
        blast: effect.map(|effect| Blast { effect, damage: number("dmg", HARM), radius: number("radius", 0.), size: size(keys, flags) }),
        debris: debris::thrown(keys, bounds),
        wait: number("wait", WAIT),
        jitter: if flags & UNEVEN != 0 { number("random", JITTER) } else { 0. },
        lasts: number("duration", LASTS).min(LONGEST),
        quake: (number("explodeobject_useearthquake", 0.) != 0.).then_some(QUAKE),
        flight: None,
    }
}

/// How big its explosions and pieces are: as they come, unless it has them of any size.
pub fn size(keys: &BTreeMap<String, String>, flags: u32) -> (f32, f32) {
    let scale = keys.get("scale").and_then(|v| v.trim().parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(1.);
    if flags & SIZED_AT_RANDOM != 0 { (0.25 * scale, scale) } else { (1., 1.) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(pairs: &[(&str, &str)]) -> Breaks {
        breaks(&pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), (Vec3::ZERO, Vec3::splat(64.)))
    }

    /// Issue #110: the program's own figures, and the map's in their place.
    #[test]
    fn an_exploding_object_does_what_its_map_says() {
        let b = of(&[("classname", "func_explodeobject")]);
        let blast = Blast { effect: "fx_explosion.tik".into(), damage: 120., radius: 0., size: (1., 1.) };
        assert_eq!(b, Breaks { unseen: true, blast: Some(blast), wait: 0.25, lasts: 1., ..Default::default() });
        let b = of(&[("spawnflags", "142"), ("doexplosion", "fx\\a.tik"), ("scale", "2"), ("random", ".75"), ("duration", ".5"), ("dmg", "0"), ("explodeobject_useearthquake", "1")]);
        assert_eq!(b.blast, Some(Blast { effect: "fx/a.tik".into(), damage: 0., radius: 0., size: (0.5, 2.) }));
        assert_eq!((b.unseen, b.jitter, b.lasts, b.quake), (false, 0.75, 0.5, Some((1., 1., 500.))));
        assert_eq!(of(&[("spawnflags", "20")]).blast, None);
        assert!(of(&[("spawnflags", "20"), ("doexplosion", "a.tik")]).blast.is_some());
        assert!(!of(&[("health", "5")]).unseen, "one to be shot at is there");
    }
    #[test]
    fn an_exploding_wall_flies_the_way_its_map_says() {
        let f = of(&[("classname", "func_explodingwall"), ("spawnflags", "7"), ("base_velocity", "-400 0 0")]);
        assert!(!f.unseen && f.lasts == 0.);
        assert_eq!(f.blast.unwrap().damage, 10.);
        let f = f.flight.unwrap();
        assert_eq!((f.needs, f.velocity, f.spin, f.harm), (60., (vec3(-540., -140., -140.), vec3(-260., 140., 140.)), (0., 600.), 10.));
        let f = of(&[("classname", "func_explodingwall")]).flight.unwrap();
        assert_eq!((f.velocity, f.spin), ((vec3(-140., -140., 140.), vec3(140., 140., 420.)), (0., 0.)));
    }
}
