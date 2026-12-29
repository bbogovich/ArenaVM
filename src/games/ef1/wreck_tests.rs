//! TC (R-EF-003): what a broken model throws and shows.
use crate::arena::script::fx::wreck::{Scatter, Wreck};
use crate::games::ef1::fixtures::fixture;
use std::collections::BTreeMap;

fn wreck(class: &str, more: &[(&str, &str)]) -> Option<std::rc::Rc<Wreck>> {
    let keys: BTreeMap<String, String> = more.iter().chain(&[("classname", class), ("spawnflags", "1"), ("health", "20")]).map(|(k, v)| (k.to_string(), v.to_string())).rev().collect();
    fixture(&keys).unwrap().wreck
}
fn chunks(w: &Wreck) -> Option<&Scatter> {
    w.scatter.iter().find(|s| s.models.iter().any(|m| m.contains("/chunks/")))
}
fn flashes(w: &Wreck) -> usize {
    w.scatter.iter().filter(|s| s.shader == "surfaceexplosion").count()
}

#[test]
fn its_material_says_what_it_breaks_into_and_how_it_sounds() {
    let of = |material: &str| wreck("misc_model_breakable", &[("material", material)]).unwrap();
    for (material, model, sound) in [
        ("0", "generic/chunks_1", Some("metalexplode")),
        ("1", "glass/glchunks_1", Some("glassbreak1")),
        ("3", "generic/chunks_1", None),
        ("4", "borg/borg_1", Some("metalexplode")),
        ("5", "stasis/stasis_1", None),
        ("6", "glass/glchunks_1", Some("glasslcar")),
    ] {
        let w = of(material);
        let c = chunks(&w).unwrap();
        assert!(c.models.iter().any(|m| m.contains(model)), "{material}");
        assert_eq!((c.count, c.life, c.gravity), ((8, 16), (2., 2.), 800.));
        assert_eq!(w.sound.map(|s| sound.is_some_and(|n| s.contains(n))), sound.map(|_| true), "{material}");
    }
    // Its sparks only.
    let w = of("2");
    assert!(chunks(&w).is_none() && flashes(&w) > 0 && w.sound.is_some_and(|s| s.contains("spark")));
}

#[test]
fn a_piece_named_for_its_own_model_comes_first() {
    let w = wreck("misc_model_breakable", &[("model", "models/mapobjects/dn/sleep_chamber.md3")]).unwrap();
    assert_eq!(chunks(&w).unwrap().own.as_deref(), Some("models/mapobjects/dn/sleep_chamber_c1.md3"));
}

#[test]
fn it_shows_an_explosion_unless_it_is_quiet() {
    for class in ["misc_model_breakable", "misc_model_borg_disnode", "misc_model_plasma_filter"] {
        let w = wreck(class, &[]).unwrap();
        assert!(flashes(&w) > 0 && chunks(&w).is_some(), "{class}");
        let w = wreck(class, &[("spawnflags", "2049")]).unwrap();
        assert!(flashes(&w) == 0 && chunks(&w).is_some(), "quiet {class}");
    }
    assert!(wreck("object_cargo_barrel1", &[]).is_some_and(|w| flashes(&w) > 0));
}

#[test]
fn a_turret_throws_more_and_faster_and_shows_an_explosion() {
    let w = wreck("misc_turret", &[]).unwrap();
    let thrown: u32 = w.scatter.iter().filter(|s| !s.models.is_empty() && s.shader.is_empty()).map(|s| s.count.0).sum();
    assert!(thrown >= 16, "{thrown}");
    assert!(w.scatter.iter().any(|s| s.speed == 400.) && flashes(&w) > 0);
}

/// TC-11 (R-EF-003.C9): a brush throws its material's chunks away from whoever broke it, more and
/// bigger ones the longer it is from corner to corner, and explodes only if it does harm.
#[test]
fn a_brush_throws_by_its_material_and_size() {
    use macroquad::prelude::{vec3, Vec3};
    let away = vec3(1., 0., 0.);
    let of = |material, diagonal, blast| super::brush(material, diagonal, away, blast);
    let w = of(1, 192., false);
    let c = chunks(&w).unwrap();
    assert!(c.models[0].contains("glchunks") && w.sound.unwrap().contains("glassbreak"));
    assert_eq!((c.count, c.size, c.toward), ((6, 9), (0.7, 1.3), away));
    assert!((400. ..=600.).contains(&c.speed) && flashes(&w) == 0);
    let small = of(0, 6.4, true);
    let c = chunks(&small).unwrap();
    assert_eq!((c.count, c.size), ((1, 4), (0.7 * 0.2, 1.3 * 0.2)));
    assert!(flashes(&small) > 0);
    let sparks = of(2, 64., false);
    assert!(chunks(&sparks).is_none() && sparks.scatter.iter().any(|s| s.shader.contains("spark")));
    assert_eq!(super::brush(5, 64., Vec3::Z, false).sound, None);
}
