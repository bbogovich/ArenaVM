//! Followers who make room: one that stands while the one it follows comes so near that their
//! bodies all but touch walks off to its usual distance. Elite Force's followers in formation do so
//! (`0x20097750`, `0x20095c20`, read without running it); that they go straight away from them, or
//! as near to that as there is room, is assumed. A script's errand comes first.
use super::figures::{self, State};
use super::following::LOOKS_AGAIN;
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

/// Nearer than this is too near, and this is how far off it goes.
const TOO_NEAR: f32 = 42.;
const OFF: f32 = 128.;
/// With less room than that it goes so far (assumed); with none, or held up, it looks again later.
const AT_LEAST: f32 = 72.;
/// The ways it tries, in degrees from straight away: none that first brings it nearer still, which
/// nobody walks (`crowds`).
const WAYS: [f32; 7] = [0., 30., -30., 55., -55., 80., -80.];

/// Whether one makes room for the one it follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Room {
    #[default]
    Never,
    /// It does; it found none before this time.
    Makes { again: f32 },
    /// It is walking off just now.
    Making,
}
impl Room {
    pub fn makes(yes: bool) -> Self {
        if yes { Self::Makes { again: 0. } } else { Self::Never }
    }
}

/// Whether one is on its way off, which following doesn't stop.
pub(super) fn under_way(state: &State) -> bool {
    state.room == Room::Making && state.walk.as_ref().is_some_and(|w| w.pursuit.is_some())
}

/// Let those stood too near walk off. After `following::tick`, before `figures::tick`.
pub fn tick(world: &mut World, solid: Option<&Solid>) {
    if world.scripts_look() {
        return;
    }
    let now = world.time;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && s.room != Room::Never) else { continue };
        let next = match state.room {
            Room::Making if !under_way(state) => Some((Room::Makes { again: now + LOOKS_AGAIN }, None)),
            Room::Makes { again } if now >= again && state.walk.is_none() && !e.removed && !e.hidden && e.motion.is_none() => {
                let leader = state.follows.and_then(|l| world.ents.get(l)).filter(|l| !l.removed && !l.figure.as_ref().is_some_and(|f| f.state.dead));
                let near = leader.map(|l| l.origin).filter(|at| (e.origin - *at).truncate().length() < TOO_NEAR && (e.origin.z - at.z).abs() < state.height);
                near.map(|from| match spot(world, solid, state, e.origin, from) {
                    Some(to) => (Room::Making, Some(to)),
                    None => (Room::Makes { again: now + LOOKS_AGAIN }, None),
                })
            }
            _ => None,
        };
        let Some((room, to)) = next else { continue };
        let ways = to.map(|_| figures::ways(world));
        let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { continue };
        state.room = room;
        if let Some((to, ways)) = to.zip(ways) {
            state.go(to, ways);
            if let Some(walk) = &mut state.walk {
                walk.pursuit = Some(false);
            }
            state.legs = None;
        }
    }
}

/// Where there is room to go to from `here`, off the one at `leader`.
fn spot(world: &World, solid: Option<&Solid>, state: &State, here: Vec3, leader: Vec3) -> Option<Vec3> {
    // Not so far that it would set out after them again.
    let off = state.keeps.map_or(OFF, |keeps| OFF.min(keeps * 0.9));
    let away = (here - leader).truncate();
    let straight = away.try_normalize().unwrap_or(Vec2::X);
    [off, off.min(AT_LEAST)].into_iter().find_map(|off| {
        WAYS.iter().find_map(|way| {
            let way = Vec2::from_angle(way.to_radians()).rotate(straight);
            // So far that way that it is `off` from them.
            let along = away.dot(way);
            let far = (along * along + off * off - away.length_squared()).max(0.).sqrt() - along;
            let to = here + (way * far).extend(0.);
            let free = !figures::taken(world, to, state.half_width, state.height) && !barred(world, state, here, to) && solid.is_none_or(|s| figures::passes(s, state, here, to));
            free.then_some(to)
        })
    })
}

/// Whether somebody else stands between two places, whom a walker would come up against.
fn barred(world: &World, state: &State, from: Vec3, to: Vec3) -> bool {
    let along = (to - from).truncate();
    world.ents.iter().filter(|e| e.solid && !e.removed && !e.hidden).any(|e| {
        let Some(other) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead) else { return false };
        let off = (e.origin - from).truncate();
        let ahead = off.dot(along);
        let nearest = along * (ahead / along.length_squared().max(1.)).min(1.);
        ahead > 0. && (e.origin.z - from.z).abs() < state.height && off.distance(nearest) < state.half_width + other.half_width
    })
}

#[cfg(test)]
mod tests {
    use super::super::fighters::tests::{fight, place, put, someone};
    use super::super::following;
    use super::*;

    /// One in formation at `at`, with the player at the origin.
    fn stage(at: Vec3, room: bool) -> (World, Solid, usize) {
        let (mut world, solid) = place(vec3(200., -150., 0.));
        let state = State { follows: Some(world.player), room: Room::makes(room), ..someone("blue", "red", fight()) };
        let id = put(&mut world, at, state);
        (world, solid, id)
    }
    fn go(world: &mut World, solid: &Solid, seconds: f32) {
        for _ in 0..(seconds * 20.) as usize {
            world.time += 0.05;
            following::tick(world);
            tick(world, Some(solid));
            figures::tick(world, Some(solid), 0.05);
        }
    }
    fn off(world: &World, id: usize) -> f32 {
        (world.ents[id].origin - world.ents[world.player].origin).truncate().length()
    }

    /// TC-5 (R-EF-008.C10): too near its leader it walks off and stays there; at arm's length it
    /// stands, as does one that isn't in formation.
    #[test]
    fn one_too_near_its_leader_steps_back() {
        let (mut world, solid, id) = stage(vec3(235., -150., 24.), true);
        go(&mut world, &solid, 4.);
        assert!((100.0..=130.).contains(&off(&world, id)), "{}", off(&world, id));
        let stood = world.ents[id].origin;
        go(&mut world, &solid, 1.);
        assert_eq!(world.ents[id].origin, stood);
        for (at, room) in [(vec3(260., -150., 24.), true), (vec3(235., -150., 24.), false)] {
            let (mut world, solid, id) = stage(at, room);
            go(&mut world, &solid, 2.);
            assert_eq!(world.ents[id].origin.truncate(), at.truncate());
        }
    }

    /// TC-5 (C10): not farther than it lets them get, and what a script sends it to do comes first.
    #[test]
    fn stepping_back_heeds_what_a_script_says() {
        let (mut world, solid, id) = stage(vec3(235., -150., 24.), true);
        world.ents[id].figure.as_mut().unwrap().state.keeps = Some(96.);
        go(&mut world, &solid, 4.);
        assert!((60.0..96.).contains(&off(&world, id)), "{}", off(&world, id));
        let (mut world, solid, id) = stage(vec3(235., -150., 24.), true);
        let goal = vec3(235., -300., 24.);
        world.ents[id].figure.as_mut().unwrap().state.go(goal, Default::default());
        go(&mut world, &solid, 4.);
        assert!(world.ents[id].origin.distance(goal) < 40., "{}", world.ents[id].origin);
    }

    /// TC-5 (C10): with somebody right behind it, it doesn't try to push through them but goes aside.
    #[test]
    fn stepping_back_goes_past_a_friend() {
        let (mut world, solid, id) = stage(vec3(235., -150., 24.), true);
        let friend = put(&mut world, vec3(272., -150., 24.), someone("blue", "red", fight()));
        go(&mut world, &solid, 2.);
        assert!(off(&world, id) > 60., "{}", world.ents[id].origin);
        assert_eq!(world.ents[friend].origin.x, 272.);
    }

    /// TC-5 (C10): with its leader on its head it walks out from under them.
    #[test]
    fn stepping_back_from_under_its_leader() {
        let (mut world, solid, id) = stage(vec3(205., -146., 24.), true);
        let player = world.player;
        world.ents[player].origin.z = 58.;
        go(&mut world, &solid, 3.);
        assert!(off(&world, id) > 60., "{}", world.ents[id].origin);
    }

    /// TC-5 (C10): it goes round what is behind it, not into it, and not onto a friend.
    #[test]
    fn stepping_back_finds_room() {
        let (mut world, solid, id) = stage(vec3(235., -150., 24.), true);
        let friend = put(&mut world, vec3(328., -150., 24.), someone("blue", "red", fight()));
        go(&mut world, &solid, 4.);
        assert!(off(&world, id) > 60.);
        assert!(world.ents[id].origin.distance(world.ents[friend].origin) > 32., "{}", world.ents[id].origin);
    }
}
