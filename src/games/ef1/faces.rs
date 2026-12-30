//! The faces of the characters: which skins of a head are its other looks, and what a script's
//! `SET_FACE…` keys do with them (`efgamex86.dll`, `0x200a90f0`, read without running it).
use crate::arena::script::faces::{Face, Move, LOOKS};
use crate::arena::script::figures::State;
use crate::assets::Assets;
use crate::parts::{Assembly, Model, Part, Skin};
use std::rc::Rc;

/// The looks a key is about: `SET_FACENORMAL` ends them all.
fn moves(key: &str) -> Option<&'static [Move]> {
    Some(match key {
        "SET_FACEAUX" => &[Move::Other],
        "SET_FACEBLINK" => &[Move::Blink],
        "SET_FACEFROWN" => &[Move::Frown],
        "SET_FACEBLINKFROWN" => &[Move::Blink, Move::Frown],
        "SET_FACENORMAL" => &[],
        _ => return None,
    })
}
pub(super) fn takes(key: &str) -> bool {
    moves(key).is_some()
}

/// Hold the looks of a key for so many seconds.
pub(super) fn told(face: &mut Face, key: &str, seconds: f32, now: f32) {
    let Some(which) = moves(key) else { return };
    if which.is_empty() {
        face.hold(&Move::ALL, 0., now);
    }
    face.hold(which, seconds, now);
}

/// Give a body the looks of its head that differ from the plain one: `head_<skin>-1.skin` to `-4`,
/// each drawn by a part with nothing but what differs, of which one shows at a time.
pub(super) fn fit(assets: &mut Assets, assembly: &mut Assembly, head: usize, on: usize, model: &Rc<Model>, stem: &str, state: &State) -> Vec<Option<usize>> {
    let plain = assembly.parts[head].skin.clone();
    let looks = (1..LOOKS)
        .map(|n| {
            let name = format!("{stem}-{n}.skin");
            assets.contains(&name).then(|| Skin::load(assets, &name).ok()).flatten().filter(|s| *s != plain)
        })
        .collect::<Vec<_>>();
    let differs = |surface: &crate::parts::Surface| looks.iter().flatten().any(|s| s.material(surface) != plain.material(surface));
    let (moving, still): (Vec<_>, Vec<_>) = model.surfaces.iter().partition(|s| differs(s));
    if moving.is_empty() {
        return Vec::new();
    }
    let without = |mut skin: Skin, those: &[&crate::parts::Surface]| {
        skin.0.extend(those.iter().map(|s| (s.name.clone(), String::new())));
        skin
    };
    assembly.parts[head].skin = without(plain.clone(), &moving);
    let mut out = Vec::new();
    for look in std::iter::once(Some(plain)).chain(looks) {
        out.push(look.and_then(|skin| {
            let mut part = Part::new(model.clone(), without(skin, &still));
            part.scale = state.scale;
            part.shown = out.is_empty();
            assembly.attach(on, "tag_head", part).ok()
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_hold_their_looks() {
        let mut face = Face::default();
        told(&mut face, "SET_FACEFROWN", 2000., 1.);
        assert_eq!(face.shows(1900., false), 2);
        told(&mut face, "SET_FACEBLINK", 1000000., 2.);
        assert_eq!(face.shows(3., false), 3, "one doesn't end another");
        told(&mut face, "SET_FACENORMAL", 1., 3.);
        assert_eq!(face.shows(3.5, false), 0);
        told(&mut face, "SET_FACEBLINKFROWN", 999999., 4.);
        assert_eq!(face.shows(5., false), 3);
        told(&mut face, "SET_FACEBLINKFROWN", 0., 6.);
        assert_eq!(face.shows(6., false), 0);
        assert!(!takes("SET_FACEBLINKING") && takes("SET_FACEAUX"));
    }
}
