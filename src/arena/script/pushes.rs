//! Who acts on a level's push triggers: the scripted world (`World::push_at`), which knows where
//! each one stands, which are on and whom they answer to. The collision world also builds pads of
//! its own, for a game with no scripted world, from models stored about their `origin`; a level
//! here must not keep them, or one trigger acts twice.

/// Take the collision world's own pads out of a level that the scripted world runs.
pub fn take_push_triggers(collision: &mut crate::collision::World) {
    collision.traversal.pushes.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{arena::script::world::{Push, World, PLAYERS}, bsp::Bsp};
    use macroquad::prelude::*;

    /// A map that stores brush models about their origin and has them put in place as it is read,
    /// with one push trigger whose slab is drawn at x 1000 to 1064.
    fn placed_map() -> Bsp {
        let mut map = Bsp::two_boxes();
        map.entities = vec![[("classname", "trigger_push"), ("model", "*1"), ("origin", "1000 0 0"), ("angle", "0")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into()];
        map.place_by_format(b"EF2!");
        map
    }

    /// What the collision world's pads do to someone standing at `x`.
    fn pad_velocity(collision: &crate::collision::World, x: f32) -> Vec3 {
        let mut velocity = Vec3::ZERO;
        collision.traversal.push(vec3(x, 0., 0.), &mut velocity);
        velocity
    }

    /// Issue #64: a push trigger with an origin acts once, where it is drawn.
    #[test]
    fn a_push_trigger_with_an_origin_acts_once_where_it_is_drawn() {
        let map = placed_map();
        let world = World::new(&map);
        let mut collision = crate::collision::World::from_bsp(&map).unwrap();
        take_push_triggers(&mut collision);
        let (drawn, twice) = (1032., 2032.);
        assert!(matches!(world.push_at(vec3(drawn, 0., 0.), 92., PLAYERS), Some(Push::Blow(_))), "where it is drawn");
        assert!(world.push_at(vec3(twice, 0., 0.), 92., PLAYERS).is_none(), "not at twice the origin");
        assert_eq!(pad_velocity(&collision, drawn), Vec3::ZERO, "no second push");
        assert_eq!(pad_velocity(&collision, twice), Vec3::ZERO, "no push where nothing is");
    }
}
