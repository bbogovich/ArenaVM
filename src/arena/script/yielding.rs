//! Characters who go with the player get out of their way. They come up behind and stop near, in
//! a corridor or a doorway too, where the player must still get past when they turn round. That
//! they step aside, and how, is assumed; what a script sends one to do comes first.
use super::figures::{self, ABOVE_FEET};
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// How near the player's body comes to theirs for them to step aside.
const ROOM: f32 = 7.;

/// Move those the player walks into off their line, at the player's speed: to the side they are on,
/// else round, straight on or to the other side, and not into somebody else if it can be helped.
pub fn tick(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let push = world.player_push;
    if push.length_squared() < 0.01 || dt <= 0. {
        return;
    }
    let (player, feet) = (world.player, world.ents[world.player].origin);
    let step = crate::games::active().run_speed * push.length() * dt;
    let ahead = push.normalize();
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && s.follows == Some(player)) else { continue };
        let sent = state.walk.as_ref().is_some_and(|w| w.pursuit.is_none());
        if sent || e.removed || e.hidden || !e.solid || e.motion.is_some() {
            continue;
        }
        let from = e.origin;
        let off = (from - feet).truncate();
        let reach = crate::games::active().half_width + state.half_width + ROOM;
        if off.x.abs() > reach || off.y.abs() > reach || (from.z - ABOVE_FEET - feet.z).abs() > state.height || off.normalize_or_zero().dot(ahead) < 0.3 {
            continue;
        }
        let side = vec2(-ahead.y, ahead.x) * if ahead.perp_dot(off) >= 0. { 1. } else { -1. };
        let ways = [side, (side + ahead).normalize(), ahead, -side].map(|way| from + (way * step).extend(0.));
        let clear = |to: &Vec3| {
            solid.is_none_or(|s| {
                let trace = figures::sweep(s, state, from, *to, figures::STEP);
                trace.start_solid || trace.fraction >= 1.
            })
        };
        let meets = |to: &Vec3| {
            world.ents.iter().enumerate().any(|(other, e)| {
                let Some(f) = e.figure.as_ref().filter(|f| other != id && !f.state.dead && e.solid && !e.hidden && !e.removed) else { return false };
                let (near, was) = ((*to - e.origin).abs(), (from - e.origin).abs());
                let room = f.state.half_width + state.half_width;
                near.z < state.height && near.x.max(near.y) < room && near.x.max(near.y) < was.x.max(was.y)
            })
        };
        let to = ways.iter().find(|&to| clear(to) && !meets(to)).or_else(|| ways.iter().find(|&to| clear(to))).copied();
        if let Some(to) = to {
            world.ents[id].origin = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::figures::{Figure, State};
    use crate::arena::script::world::Ent;
    use crate::bsp::Bsp;

    /// The player walks along x with somebody in front: how far that one gets aside in half a second.
    fn aside(follows: bool, sent: bool, push: Vec2) -> Vec3 {
        let mut world = World::new(&Bsp::two_boxes());
        let player = world.player;
        world.ents[player].origin = Vec3::ZERO;
        let state = State { half_width: 16., height: 56., health: 100., scale: 1., follows: follows.then_some(player), ..State::default() };
        let id = world.add_named(Ent { origin: vec3(32., 3., 24.), solid: true, figure: Some(Figure::new(state)), ..Ent::default() });
        if sent {
            world.ents[id].figure.as_mut().unwrap().state.go(vec3(500., 3., 24.), Default::default());
        }
        world.player_push = push;
        for _ in 0..10 {
            tick(&mut world, None, 0.05);
        }
        world.ents[id].origin
    }

    /// TC-4 (R-EF-009.C4): who goes with the player steps out of their way, and nobody else does.
    #[test]
    fn who_goes_with_the_player_steps_aside() {
        let gone = aside(true, false, Vec2::X);
        assert!(gone.y > 30. && gone.y < 80. && gone.x < 60., "{gone}");
        let stood = vec3(32., 3., 24.);
        assert_eq!(aside(true, false, Vec2::ZERO), stood);
        assert_eq!(aside(true, false, -Vec2::X), stood);
        assert_eq!(aside(false, false, Vec2::X), stood);
        assert_eq!(aside(true, true, Vec2::X), stood);
    }

    /// TC-4 (C4): against a wall it goes another way, and never into it.
    #[test]
    fn it_does_not_step_into_a_wall() {
        let mut walled = Bsp::two_boxes();
        walled.world_brushes = 0..2;
        let solid = Solid::from_bsp(&walled).unwrap();
        for y in [-60., -30., 0., 30., 60.] {
            for push in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
                let mut world = World::new(&walled);
                let player = world.player;
                let at = vec3(-60., y, 24.);
                world.ents[player].origin = at - (push * 32.).extend(24.);
                let state = State { half_width: 16., height: 56., health: 100., scale: 1., follows: Some(player), ..State::default() };
                let id = world.add_named(Ent { origin: at, solid: true, figure: Some(Figure::new(state)), ..Ent::default() });
                let started = figures::sweep(&solid, &world.ents[id].figure.as_ref().unwrap().state, at, at, figures::STEP).start_solid;
                world.player_push = push;
                for _ in 0..20 {
                    tick(&mut world, Some(&solid), 0.02);
                }
                let e = &world.ents[id];
                let inside = figures::sweep(&solid, &e.figure.as_ref().unwrap().state, e.origin, e.origin, figures::STEP).start_solid;
                assert!(started || !inside, "from {at} pushed {push}: {}", e.origin);
            }
        }
    }
}
