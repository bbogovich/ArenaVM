//! The weapon in the hand. A weapon's model goes by the tags of a second one, `<name>_hand`, that
//! has nothing to draw and carries the movements: at rest, the kick of a shot, and one weapon put
//! away for another. Its barrels are on tags there too, the flash of a shot on the weapon's own.
use super::weapons::{tables, CHANGE};
use crate::arena::script::world::World;
use crate::assets::Assets;
use crate::parts::{Assembly, Model, Part, Pose, Skin};

/// Frames of a hand's movements, as the models have them: at rest at 0, a shot from there to 6
/// where the hand is at rest again, lowest about 11 and up again at the last.
const SHOT_ENDS: f32 = 6.;
const LOWEST: f32 = 11.;
/// Frames a second (assumed).
const SPEED: f32 = 20.;
/// How long a shot's flash shows (assumed).
const FLASH: f32 = 0.05;
const BARRELS: [&str; 4] = ["barrel", "barrel2", "barrel3", "barrel4"];
const FLASHES: [&str; 2] = ["flash", "flash2"];

pub fn assemble(world: &World, assets: &mut Assets) -> Option<Assembly> {
    let held = &world.arsenal.weapon()?.name;
    let tables = tables(world)?;
    let main = &tables.weapons.iter().find(|d| d.name == *held)?.model;
    let mut part = |name: &str| Model::load(assets, name).map(|m| Part::new(m, Skin::default()));
    let stem = main.strip_suffix(".md3")?;
    let built = part(&format!("{stem}_hand.md3")).and_then(|hand| {
        let mut whole = Assembly::single(hand);
        whole.attach(0, "tag_weapon", part(main)?)?;
        Ok(whole)
    });
    let mut whole = built.map_err(|error| println!("Weapon in hand {main}: {error:#}")).ok()?;
    // Not every weapon has these. Where a second way of firing has no flash of its own the first's
    // is shown (assumed).
    for name in BARRELS {
        if let Ok(barrel) = part(&format!("{stem}_{name}.md3")) {
            let _ = whole.attach(0, &format!("tag_{name}"), barrel);
        }
    }
    for name in FLASHES {
        if let Ok(mut flash) = part(&format!("{stem}_{name}.md3")) {
            flash.shown = false;
            let _ = whole.attach(1, "tag_flash", flash);
        }
    }
    Some(whole)
}

/// How far through the hand's frames it is, `out` seconds after the weapon was taken out and
/// `shot` after it last fired.
fn frame(last: usize, out: f32, shot: Option<f32>) -> f32 {
    let last = last as f32;
    if out < CHANGE && last > LOWEST {
        LOWEST + (last - LOWEST) * (out / CHANGE).max(0.)
    } else {
        shot.map(|s| s * SPEED).filter(|f| (0. ..SHOT_ENDS.min(last)).contains(f)).unwrap_or(0.)
    }
}

pub fn hold(world: &World, whole: &mut Assembly) {
    let now = world.time;
    let since = world.arms.shot.map(|(way, at)| (way, now - at));
    let out = if world.arms.out_at > 0. { now - world.arms.out_at } else { CHANGE };
    let last = whole.parts[0].model.frames().saturating_sub(1);
    let at = frame(last, out, since.map(|s| s.1));
    whole.parts[0].pose = Pose { from: at as usize, to: (at as usize + 1).min(last), blend: at.fract() };
    let going = world.clip_loops.contains_key(&world.player);
    let way = since.filter(|(_, ago)| (0. ..FLASH).contains(ago) || going).map(|(way, _)| way);
    let is = |p: &Part, end: &str| p.model.name.ends_with(&format!("_{end}.md3"));
    let own = whole.parts.iter().any(|p| is(p, FLASHES[1]));
    for part in &mut whole.parts {
        for (i, name) in FLASHES.iter().enumerate() {
            if is(part, name) {
                part.shown = way.is_some_and(|way| if own { way == i } else { true });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hand_rises_kicks_and_rests() {
        assert_eq!(frame(14, 0., None), 11.);
        assert_eq!(frame(14, 10., None), 0.);
        assert_eq!(frame(14, 10., Some(0.1)), 2.);
        assert_eq!(frame(14, 10., Some(0.5)), 0.);
        assert_eq!(frame(1, 0., Some(0.03125)), 0.625, "a hand with no such movement");
    }
}
