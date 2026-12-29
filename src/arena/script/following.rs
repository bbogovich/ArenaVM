//! Characters who go with somebody: they keep near them, stop while they stand about, hurry when
//! left behind, and stay where they are for as long as they see an enemy and the one they follow
//! isn't far. What a script sends them to do comes first. How near and how far is assumed.
use super::figures::{self, ABOVE_FEET};
use super::world::World;
use macroquad::prelude::Vec3;

/// It sets out when it is this far off, and has come up when it is this near.
const SETS_OUT: f32 = 160.;
const NEAR: f32 = 96.;
/// It runs from this far.
const HURRIES: f32 = 260.;
/// It leaves a fight for the one it follows from this far.
const LEAVES: f32 = 640.;
/// How far they must have gone on for it to look for the way again.
const GONE_ON: f32 = 64.;

/// Let those who follow somebody set out or stop. Before `figures::tick`, which moves them.
pub fn tick(world: &mut World) {
    if world.scripts_look() {
        return;
    }
    let mut looked = false;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && s.follows.is_some()) else { continue };
        let sent = state.walk.as_ref().is_some_and(|w| w.pursuit.is_none());
        let Some(leader) = state.follows.and_then(|l| world.ents.get(l)).filter(|l| !l.removed && !sent && !e.removed && !e.hidden && e.motion.is_none()) else { continue };
        // A character's place is over its feet, the player's at them.
        let goal = if state.follows == Some(world.player) { leader.origin + Vec3::Z * ABOVE_FEET } else { leader.origin };
        let far = goal.distance(e.origin);
        let fights = state.fight.as_ref().is_some_and(|f| f.mind.enemy.is_some() && f.mind.sees);
        let on = state.walk.as_ref().map(|w| w.goal);
        let next = if far <= NEAR || (fights && far < LEAVES) {
            None
        } else if on.map_or(far < SETS_OUT, |g| g.distance(goal) < GONE_ON) || looked {
            continue;
        } else {
            Some(goal)
        };
        if on.is_none() && next.is_none() {
            continue;
        }
        let ways = next.map(|_| figures::ways(world));
        looked |= next.is_some();
        let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { continue };
        match next.zip(ways) {
            Some((goal, ways)) => {
                state.go(goal, ways);
                if let Some(walk) = &mut state.walk {
                    walk.pursuit = Some(far > HURRIES);
                }
            }
            None => state.walk = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;
    use macroquad::prelude::vec3;

    fn stage(at: Vec3) -> (World, usize) {
        let mut world = World::new(&Bsp::two_boxes());
        world.ents[world.player].origin = vec3(0., 0., 0.);
        let follows = Some(world.player);
        let state = State { half_width: 16., height: 56., health: 100., scale: 1., walk_speed: 100., run_speed: 300., yaw_speed: 45., follows, ..State::default() };
        let id = world.add_named(Ent { origin: at, solid: true, figure: Some(Figure::new(state)), ..Ent::default() });
        (world, id)
    }
    fn go(world: &mut World, seconds: f32) {
        for _ in 0..(seconds * 20.) as usize {
            tick(world);
            figures::tick(world, None, 0.05);
        }
    }

    /// TC-4 (R-EF-009.C4, C8): it comes up to the one it follows, stands there, and goes on when they do.
    #[test]
    fn it_keeps_near_the_one_it_follows() {
        let (mut world, id) = stage(vec3(600., 0., 24.));
        go(&mut world, 5.);
        let near = |world: &World| world.ents[id].origin.distance(world.ents[world.player].origin);
        assert!((20.0..120.).contains(&near(&world)), "{}", near(&world));
        let stood = world.ents[id].origin;
        go(&mut world, 1.);
        assert_eq!(world.ents[id].origin, stood);
        let player = world.player;
        world.ents[player].origin.y = 900.;
        go(&mut world, 8.);
        assert!(near(&world) < 120., "{}", near(&world));
    }
    /// TC-4 (C4): what a script sends it to do comes first, and nobody follows once told not to.
    #[test]
    fn what_a_script_says_comes_first() {
        let (mut world, id) = stage(vec3(300., 0., 24.));
        let goal = vec3(300., 400., 24.);
        world.ents[id].figure.as_mut().unwrap().state.go(goal, Default::default());
        go(&mut world, 3.);
        assert!(world.ents[id].origin.y > 200.);
        let (mut world, id) = stage(vec3(300., 0., 24.));
        world.ents[id].figure.as_mut().unwrap().state.follows = None;
        go(&mut world, 3.);
        assert_eq!(world.ents[id].origin.x, 300.);
    }
}
