//! Characters whose part is over: each is taken out of the world as soon as the player can't see
//! where it is, and what its `target3` names is set off (Elite Force's program does so, `0x20090a60`).
use super::figures;
use super::world::World;
use macroquad::prelude::Vec3;

/// Take away those who are to go. `camera` is what the player looks from, in a scene too (that a
/// scene counts is assumed).
pub fn tick(world: &mut World, camera: Vec3) {
    let eye = world.ents[world.player].origin + Vec3::Z * crate::games::active().eye;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        if e.removed || !e.figure.as_ref().is_some_and(|f| f.state.leaves && !f.state.dead) {
            continue;
        }
        let Some((low, high)) = figures::target(e) else { continue };
        let middle = (low + high) * 0.5;
        if world.areas.may_see(eye, middle) || world.areas.may_see(camera, middle) {
            continue;
        }
        if let Some(named) = e.key("target3").map(str::to_owned) {
            world.fire_named(&named, Some(id));
        }
        let e = &mut world.ents[id];
        (e.hidden, e.solid, e.removed) = (true, false, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::noise::Areas;
    use crate::arena::script::world::Ent;
    use macroquad::prelude::vec3;

    /// TC-2 (R-EF-008.C2): told to go, it stays while the player may see it, by themselves or in a
    /// scene, and then is gone.
    #[test]
    fn one_goes_once_nobody_sees_it() {
        let gone = |x: f32, camera: Vec3, leaves: bool| {
            let mut world = World::default();
            world.ents.push(Ent { origin: vec3(2., 0., -crate::games::active().eye), ..Ent::default() });
            let state = State { half_width: 1., height: 2., leaves, ..State::default() };
            world.ents.push(Ent { origin: vec3(x, 0., 0.), solid: true, figure: Some(Figure::new(state)), ..Ent::default() });
            // The box is measured from the feet, 24 below its place.
            world.ents[1].origin.z = 24.;
            world.areas = Areas::two_rooms();
            tick(&mut world, camera);
            world.ents[1].removed && !world.ents[1].solid
        };
        let (here, there) = (vec3(2., 0., 0.), vec3(-2., 0., 0.));
        assert!(!gone(2., here, true));
        assert!(!gone(-2., there, true), "a scene shows it");
        assert!(gone(-2., here, true));
        assert!(!gone(-2., here, false), "nobody told it to");
    }
}
