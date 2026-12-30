//! Characters who go with somebody: they keep near them, stop while they stand about, hurry when
//! left behind, and stay where they are for as long as they see an enemy and the one they follow
//! isn't far. What a script sends them to do comes first. How near and how far is assumed, but for
//! one told how far (`State::keeps`): it sets out from there, comes a little nearer than that, and
//! runs from a third more (Elite Force's program does so).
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
/// Seconds from one look for a way to the next, when the first came to nothing: each takes long.
pub(super) const LOOKS_AGAIN: f32 = 0.5;
/// For one told how far to let them get, how near it comes and from where it runs, of that.
const COMES: f32 = 0.83;
const RUNS: f32 = 1.33;

/// Let those who follow somebody set out or stop. Before `figures::tick`, which moves them.
pub fn tick(world: &mut World) {
    if world.scripts_look() {
        return;
    }
    let (now, mut looked) = (world.time, false);
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && s.follows.is_some()) else { continue };
        if super::stepping_back::under_way(state) {
            continue;
        }
        let sent = state.walk.as_ref().is_some_and(|w| w.pursuit.is_none());
        let Some(leader) = state.follows.and_then(|l| world.ents.get(l)).filter(|l| !l.removed && !l.figure.as_ref().is_some_and(|f| f.state.dead) && !sent && !e.removed && !e.hidden && e.motion.is_none()) else { continue };
        // A character's place is over its feet, the player's at them.
        let goal = if state.follows == Some(world.player) { leader.origin + Vec3::Z * ABOVE_FEET } else { leader.origin };
        let far = goal.distance(e.origin);
        let (near, sets_out, hurries) = state.keeps.map_or((NEAR, SETS_OUT, HURRIES), |keeps| (keeps * COMES, keeps, keeps * RUNS));
        let fights = state.fight.as_ref().is_some_and(|f| f.mind.enemy.is_some() && f.mind.sees);
        let on = state.walk.as_ref().map(|w| w.goal);
        let next = if far <= near || (fights && far < LEAVES) {
            None
        } else if on.map_or(far < sets_out, |g| g.distance(goal) < GONE_ON) || looked || (on.is_none() && now < state.sets_out_from) {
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
                state.sets_out_from = now + LOOKS_AGAIN;
                if let Some(walk) = &mut state.walk {
                    walk.pursuit = Some(far > hurries);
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
            world.time += 0.05;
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
    /// TC-4 (C4): one that can't get to them looks for a way now and then, not all the time.
    #[test]
    fn it_looks_for_a_way_now_and_then() {
        // The slab as part of the world: a wall, and no points to go round it by.
        let mut walled = Bsp::two_boxes();
        walled.world_brushes = 0..2;
        let solid = crate::collision::World::from_bsp(&walled).unwrap();
        let (mut world, id) = stage(vec3(32., -100., 24.));
        let player = world.player;
        world.ents[player].origin = vec3(32., 200., 0.);
        let mut looks = 0;
        for _ in 0..40 {
            world.time += 0.05;
            tick(&mut world);
            looks += world.ents[id].figure.as_ref().unwrap().state.walk.is_some() as usize;
            figures::tick(&mut world, Some(&solid), 0.05);
        }
        assert!(world.ents[id].origin.y < 0. && (3..=5).contains(&looks), "{looks}");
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
