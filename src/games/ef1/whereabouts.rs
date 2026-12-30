//! Where a character is, by the map's named places, and a target chosen by chance.
//!
//! Read from efgamex86.dll: a `trigger_location` (`0x2007ee30`) touches nothing; asked for
//! `SET_LOCATION`, a script gets the `message` of the first one the character's box is in
//! (`0x2007ed60`). A `target_random` (`0x2007d840`) uses one of those that bear its target's name,
//! each as likely as the next; with flag 1 it does so once.
use crate::arena::script::world::World;
use crate::games::Profile;
use macroquad::prelude::{vec3, Vec3};

pub const PLACE: &str = "trigger_location";
pub const RANDOM: &str = "target_random";

/// The name of the place someone is in, empty when the map names none there. `feet` is where the
/// player's body stands; anyone else's origin is taken as `middle` above theirs.
pub fn place(world: &World, id: usize, profile: &Profile, middle: f32) -> String {
    let e = &world.ents[id];
    let up = if id == world.player { 0. } else { middle };
    let (feet, half) = (e.origin - Vec3::Z * up, profile.half_width);
    let (low, high) = (feet - vec3(half, half, 0.), feet + vec3(half, half, profile.body));
    let inside = |e: &&crate::arena::script::world::Ent| {
        let shift = e.origin - e.start_origin;
        e.class.eq_ignore_ascii_case(PLACE) && !e.removed && e.volume.is_some_and(|(min, max)| (min + shift).cmple(high).all() && (max + shift).cmpge(low).all())
    };
    world.ents.iter().find(inside).and_then(|e| e.key("message")).unwrap_or_default().to_owned()
}

/// Which entity a `target_random` sets off, by a throw from 0 to 1.
pub fn chosen(world: &World, id: usize, thrown: f32) -> Option<usize> {
    let mut named = world.named(world.ents[id].target());
    named.retain(|&other| other != id);
    let last = named.len().checked_sub(1)?;
    Some(named[((thrown * named.len() as f32) as usize).min(last)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsp::Bsp;

    fn world(entities: &[&[(&str, &str)]]) -> World {
        let entities = entities.iter().map(|keys| keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()).collect();
        World::new_by(&Bsp { entities, ..Bsp::two_boxes() }, &super::super::RULES)
    }

    /// TC-2 (R-EF-009.C1): a script learns the name of the place the player is in, and that it is in none.
    #[test]
    fn a_place_goes_by_its_name() {
        let mut world = world(&[&[("classname", PLACE), ("message", "hall"), ("model", "*1")]]);
        let at = world.ents.iter().position(|e| e.class == PLACE).unwrap();
        world.ents[at].volume = Some((vec3(0., 0., 0.), vec3(100., 100., 100.)));
        let player = world.player;
        for (at, name) in [(vec3(50., 50., 0.), "hall"), (vec3(-10., 50., 0.), "hall"), (vec3(-20., 50., 0.), ""), (vec3(50., 50., -60.), "")] {
            world.ents[player].origin = at;
            assert_eq!(place(&world, player, &super::super::PROFILE, 24.), name, "{at}");
        }
    }

    /// TC-2 (R-EF-009.C1): one of those a random target names goes off, and any of them may.
    #[test]
    fn chance_picks_one_of_its_targets() {
        let relay: &[(&str, &str)] = &[("classname", "target_relay"), ("targetname", "wave")];
        let world = world(&[&[("classname", RANDOM), ("targetname", "pick"), ("target", "wave")], relay, relay]);
        let pick = world.named("pick")[0];
        let waves = world.named("wave").to_vec();
        assert_eq!([0., 0.49, 0.5, 1.].map(|t| chosen(&world, pick, t).unwrap()), [waves[0], waves[0], waves[1], waves[1]]);
        assert_eq!(chosen(&world, waves[0], 0.5), None);
    }
}
