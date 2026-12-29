//! Characters ride what they stand on: a lift or a door that moves takes them along, living or
//! dead. One the world won't let go along stays where it was. The viewer asks who is aboard before
//! the thing moves, and carries them once the solid world shows where it has got to.
use super::figures::{self, ABOVE_FEET};
use super::world::World;
use crate::collision::{Collider, World as Solid};
use macroquad::prelude::*;

/// One aboard something about to move.
#[derive(Clone, Copy, Debug)]
pub struct Rider {
    id: usize,
    /// How far what it stands on has gone.
    pub by: Vec3,
    /// It was in something solid before anything moved, so being there now stops nothing.
    was_held: bool,
}

impl Rider {
    /// The entity it is.
    pub fn id(&self) -> usize {
        self.id
    }
}

/// Whether the one at `id` would be in something solid with its place at `at`. Other characters
/// don't count.
fn held(world: &World, solid: &Solid, id: usize, at: Vec3) -> bool {
    let Some(f) = world.ents[id].figure.as_ref() else { return false };
    let (off, passes) = (solid.bodies_off.replace(true), solid.passes_characters());
    solid.for_characters(true);
    // Off the floor it rests on by a hair.
    let from = at + Vec3::Z * 0.1;
    let held = figures::sweep(solid, &f.state, from, from + Vec3::Z * 0.01, 0.).start_solid;
    solid.bodies_off.set(off);
    solid.for_characters(passes);
    held
}

/// Those `under` says stand on something, told where their feet are and half their width. Asked
/// before it moves.
pub fn aboard(world: &World, solid: &Solid, under: impl Fn(Vec3, f32) -> bool) -> Vec<Rider> {
    let mut riders = Vec::new();
    for (id, e) in world.ents.iter().enumerate() {
        // A script that moves one has it whole.
        let Some(f) = e.figure.as_ref().filter(|_| !e.removed && !e.hidden && e.motion.is_none()) else { continue };
        if under(e.origin - Vec3::Z * ABOVE_FEET, f.state.half_width) {
            riders.push(Rider { id, by: Vec3::ZERO, was_held: held(world, solid, id, e.origin) });
        }
    }
    riders
}

/// Those on the things scripts have moved since `before`, each with how far it is to go.
pub fn on_movers(world: &World, solid: &Solid, before: &[(usize, Vec3, Quat)]) -> Vec<Rider> {
    if before.iter().all(|&(id, was, faced)| world.ents.get(id).is_none_or(|e| e.origin == was && e.rotation == faced)) {
        return Vec::new();
    }
    let mut riders = Vec::new();
    for (id, e) in world.ents.iter().enumerate() {
        let Some(f) = e.figure.as_ref().filter(|_| !e.removed && !e.hidden && e.motion.is_none()) else { continue };
        let by = world.carried_as(before, e.origin - Vec3::Z * ABOVE_FEET, f.state.half_width - 3.);
        if by != Vec3::ZERO {
            riders.push(Rider { id, by, was_held: held(world, solid, id, e.origin) });
        }
    }
    riders
}

/// Take them along, `solid` showing everything where it now is. One the way is shut to goes only up
/// or down, or stays. Says whether something rose into a living one that had to stay.
pub fn carry(world: &mut World, solid: &Solid, riders: &[Rider]) -> bool {
    let mut caught = false;
    for rider in riders {
        let from = world.ents[rider.id].origin;
        let to = [rider.by, Vec3::Z * rider.by.z].into_iter().map(|by| from + by).find(|&to| rider.was_held || !held(world, solid, rider.id, to));
        match to {
            Some(to) => world.ents[rider.id].origin = to,
            None => {
                let alive = world.ents[rider.id].figure.as_ref().is_some_and(|f| !f.state.dead);
                caught |= alive && rider.by.z > 0. && held(world, solid, rider.id, from);
            }
        }
    }
    caught
}

/// Whether something that went from `before` to `after` has come down into a living character
/// who was clear of it and isn't aboard.
pub fn comes_down_on(world: &World, before: &Collider, after: &Collider, riders: &[Rider]) -> bool {
    world.ents.iter().enumerate().filter(|(id, e)| !e.hidden && !riders.iter().any(|r| r.id == *id)).any(|(_, e)| {
        let Some((low, high)) = figures::target(e) else { return false };
        let (middle, half) = ((low + high) * 0.5, (high - low) * 0.5 - Vec3::ONE);
        after.touches(middle, middle, half) && !before.touches(middle, middle, half)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::movers::{Door, Movers, State as Move};
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;

    const FLOOR: (Vec3, Vec3) = (vec3(-600., -600., -116.), vec3(600., 600., -100.));

    /// A lift of 200 by 200 whose top is at 0, going up 100 units at 100 a second.
    fn lift() -> Door {
        let mut map = Bsp::two_boxes();
        map.entities = vec![[("classname", "func_door"), ("model", "*0"), ("angle", "-1")].map(|(k, v)| (k.to_owned(), v.to_owned())).into()];
        let mut door = Movers::load(&map).unwrap().doors.remove(0);
        door.collider = Collider::fixture(vec3(-100., -100., -16.), vec3(100., 100., 0.));
        (door.direction, door.travel, door.speed, door.wait, door.carries) = (Vec3::Z, 100., 100., -1., true);
        door
    }
    fn stage(places: &[Vec3]) -> (World, Vec<usize>) {
        let mut world = World::new(&Bsp::two_boxes());
        world.ents[world.player].origin = vec3(500., 500., -100.);
        let state = State { half_width: 16., height: 56., health: 100., scale: 1., falls: true, ..State::default() };
        let ids = places.iter().map(|&at| world.add_named(Ent { origin: at + Vec3::Z * ABOVE_FEET, solid: true, figure: Some(Figure::new(state.clone())), ..Ent::default() })).collect();
        (world, ids)
    }
    /// A step as the game takes it: characters, then the lift and whoever is on it.
    fn step(world: &mut World, solid: &mut Solid, door: &mut Door) {
        figures::tick(world, Some(solid), 0.05);
        let mut riders = aboard(world, solid, |feet, half| door.under(feet, half));
        let (was, shape) = (door.position, door.shape());
        door.tick(0.05, false, false);
        let by = door.direction * (door.position - was);
        riders.iter_mut().for_each(|r| r.by = by);
        solid.set_dynamic(vec![door.shape()]);
        let mut stop = carry(world, solid, &riders);
        stop |= by.z < 0. && door.state == Move::Opening && comes_down_on(world, &shape, &door.shape(), &riders);
        if stop {
            door.back_off(was);
            solid.set_dynamic(vec![door.shape()]);
        }
    }
    fn run(world: &mut World, solid: &mut Solid, door: &mut Door, steps: usize) {
        (0..steps).for_each(|_| step(world, solid, door));
    }
    fn feet(world: &World, id: usize) -> f32 {
        world.ents[id].origin.z - ABOVE_FEET
    }
    fn solid(door: &Door, more: &[(Vec3, Vec3)]) -> Solid {
        let mut boxes = vec![FLOOR];
        boxes.extend_from_slice(more);
        let mut solid = Solid::fixture(&boxes);
        solid.set_dynamic(vec![door.shape()]);
        solid
    }

    /// TC-14 (R-EF-004.C20): several on a lift, a dead one among them and one that doesn't fall,
    /// go up with it and down with it.
    #[test]
    fn characters_on_a_lift_go_up_and_down_with_it() {
        let mut door = lift();
        let mut solid = solid(&door, &[]);
        let (mut world, ids) = stage(&[vec3(-50., 0., 0.), vec3(40., 0., 0.), vec3(0., 60., 0.)]);
        world.ents[ids[1]].figure.as_mut().unwrap().state.falls = false;
        figures::hurt(&mut world, ids[2], 200.);
        door.state = Move::Opening;
        for _ in 0..20 {
            step(&mut world, &mut solid, &mut door);
            for &id in &ids {
                assert!((feet(&world, id) - door.position).abs() < 0.5, "{id}: {} on {}", feet(&world, id), door.position);
            }
        }
        assert_eq!(door.position, 100.);
        door.state = Move::Closing;
        run(&mut world, &mut solid, &mut door, 20);
        assert_eq!(door.position, 0.);
        for &id in &ids {
            assert!(feet(&world, id).abs() < 0.5, "{}", feet(&world, id));
        }
    }

    /// TC-14: what is carried is what the save keeps, and it rides on from there.
    #[test]
    fn a_ride_goes_on_from_what_a_save_keeps() {
        let mut door = lift();
        let mut solid = solid(&door, &[]);
        let (mut world, ids) = stage(&[vec3(0., 0., 0.)]);
        world.ents[ids[0]].figure.as_mut().unwrap().state.falls = false;
        door.state = Move::Opening;
        run(&mut world, &mut solid, &mut door, 10);
        let kept: State = serde_json::from_str(&serde_json::to_string(&world.ents[ids[0]].figure.as_ref().unwrap().state).unwrap()).unwrap();
        let (mut fresh, again) = stage(&[vec3(0., 0., 0.)]);
        fresh.ents[again[0]].origin = world.ents[ids[0]].origin;
        fresh.ents[again[0]].figure = Some(Figure::new(kept));
        run(&mut fresh, &mut solid, &mut door, 10);
        assert!((feet(&fresh, again[0]) - 100.).abs() < 0.5, "{}", feet(&fresh, again[0]));
    }

    /// TC-14: one who walks off is left, and one who walks on is taken.
    #[test]
    fn walking_off_and_on_a_moving_lift() {
        let mut door = lift();
        let mut solid = solid(&door, &[]);
        let (mut world, ids) = stage(&[vec3(0., 0., 0.), vec3(200., 0., -100.)]);
        door.state = Move::Opening;
        run(&mut world, &mut solid, &mut door, 4);
        world.ents[ids[0]].origin.x = 300.;
        world.ents[ids[1]].origin = vec3(50., 0., door.position + ABOVE_FEET);
        run(&mut world, &mut solid, &mut door, 40);
        assert!((feet(&world, ids[0]) + 100.).abs() < 0.5, "fallen to the floor: {}", feet(&world, ids[0]));
        assert!((feet(&world, ids[1]) - 100.).abs() < 0.5, "{}", feet(&world, ids[1]));
    }

    /// TC-14: a ledge over one of them: it is not put into it, and the lift doesn't come up
    /// through someone living. Under a dead one it goes on.
    #[test]
    fn one_the_world_keeps_back_is_not_put_into_it_or_into_the_lift() {
        for dead in [false, true] {
            let mut door = lift();
            let mut solid = solid(&door, &[(vec3(-110., -20., 90.), vec3(-60., 20., 120.))]);
            let (mut world, ids) = stage(&[vec3(-60., 0., 0.), vec3(40., 0., 0.)]);
            if dead {
                figures::hurt(&mut world, ids[0], 200.);
            }
            door.state = Move::Opening;
            run(&mut world, &mut solid, &mut door, 16);
            let stayed = feet(&world, ids[0]);
            assert!(stayed + 56. <= 90.5, "out of the ledge: {stayed}");
            if dead {
                assert!((feet(&world, ids[1]) - 80.).abs() < 0.5);
            } else {
                assert!((feet(&world, ids[1]) - feet(&world, ids[0])).abs() < 1.5 && stayed >= door.position - 0.5, "{stayed} {}", door.position);
            }
        }
    }

    /// TC-14: a lift that goes down onto someone goes back rather than through them.
    #[test]
    fn a_lift_coming_down_on_a_character_goes_back() {
        let mut door = lift();
        door.collider = Collider::fixture(vec3(-100., -100., 84.), vec3(100., 100., 100.));
        door.direction = -Vec3::Z;
        door.travel = 180.;
        let mut solid = solid(&door, &[]);
        let (mut world, ids) = stage(&[vec3(0., 0., -100.)]);
        door.state = Move::Opening;
        for _ in 0..80 {
            step(&mut world, &mut solid, &mut door);
            let (low, _) = door.shape().extent().unwrap();
            assert!(low.z >= feet(&world, ids[0]) + 55., "into them at {}", low.z);
        }
        assert!((feet(&world, ids[0]) + 100.).abs() < 0.5);
    }
}
