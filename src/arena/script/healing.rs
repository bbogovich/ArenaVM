//! Characters who heal: the player, when hurt and of their side, by walking up to them, and
//! otherwise themselves. Elite Force's medics are the ones who do; whom they look after, when, and
//! how near they come were read from its program (`0x2008e9d0`, `0x2008eb20`, `0x2008ee10`,
//! `0x2008efd0`, `0x2008f350`) without running it. It never makes a patient of anybody else.
use super::fighters::{clear, PLAYER_TEAM};
use super::following::LOOKS_AGAIN;
use super::figures::{self, Hold, Playing, ABOVE_FEET};
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

/// How near one has to be to heal, seconds from one bit of health to the next, and with how much
/// of its own left, or less, one looks after itself first.
const REACH: f32 = 96.;
const BEAT: f32 = 0.1;
const TOO_WEAK: f32 = 25.;
/// How far a patient goes before the way to them is looked for again (assumed).
const GONE_ON: f32 = 64.;

/// How one heals.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Healing {
    /// Health given at a time.
    pub gives: f32,
    /// The most the player may have.
    pub most: f32,
    /// It looks after a player worse off than itself, seen or not; else any that is hurt and in sight.
    pub worse_off: bool,
    /// What its arms show while it heals another, and itself.
    pub treats: String,
    pub own: String,
    /// It has a patient, and heals next at this time.
    patient: bool,
    next: f32,
    /// It found no way to them: it looks again from this time.
    #[serde(default)]
    looks: f32,
}
impl Healing {
    pub fn new((gives, most): (f32, f32), worse_off: bool, [treats, own]: [&str; 2]) -> Self {
        Self { gives, most, worse_off, treats: treats.into(), own: own.into(), ..Self::default() }
    }
}

/// Let those who heal do so. After `fighters::tick`, before `figures::tick`.
pub fn tick(world: &mut World, solid: Option<&Solid>) {
    if world.scripts_look() {
        return;
    }
    let (now, player) = (world.time, world.player);
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead) else { continue };
        let Some(mut healing) = state.heals.clone().filter(|h| now >= h.next && !e.removed && !e.hidden && e.motion.is_none()) else { continue };
        healing.next = now + BEAT;
        let feet = world.ents[player].origin;
        let to = feet + Vec3::Z * ABOVE_FEET;
        let eye = e.origin + Vec3::Z * (state.tall() * 0.88 - ABOVE_FEET);
        let theirs = world.player_health;
        let ours = !state.team.is_empty() && world.ents[player].key(PLAYER_TEAM).is_some_and(|team| team.eq_ignore_ascii_case(&state.team));
        let sees = || clear(solid, eye, to);
        healing.patient = ours && theirs > 0. && state.health > TOO_WEAK && if healing.patient {
            theirs < healing.most - 1.
        } else if healing.worse_off {
            theirs < state.health && theirs < healing.most - 1.
        } else {
            theirs < healing.most - 1. && sees()
        };
        let sent = state.walk.as_ref().is_some_and(|w| w.pursuit.is_none());
        let on = state.walk.as_ref().filter(|w| w.pursuit.is_some()).map(|w| w.goal);
        let fights = state.fight.as_ref().is_some_and(|f| f.mind.enemy.is_some());
        let near = to.distance(e.origin) < REACH;
        let treats = healing.patient && near && !sent && sees();
        let goes = healing.patient && !near && !sent && !fights && on.map_or(now >= healing.looks, |g| g.distance(to) >= GONE_ON);
        if goes {
            healing.looks = now + LOOKS_AGAIN;
        }
        let stops = on.is_some() && !fights && (near || !healing.patient);
        let ways = goes.then(|| figures::ways(world));
        if treats {
            world.player_health = (theirs + healing.gives).min(healing.most);
        }
        let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { continue };
        if stops {
            state.walk = None;
        }
        if let Some(ways) = ways {
            state.go(to, ways);
            if let Some(walk) = &mut state.walk {
                walk.pursuit = Some(true);
            }
            state.legs = None;
        }
        let own = !healing.patient && state.health < state.max_health;
        if own {
            state.health = (state.health + healing.gives).min(state.max_health);
        }
        if treats {
            let ahead = (to - eye).truncate();
            state.turning = Some(ahead.y.atan2(ahead.x).to_degrees());
        }
        if let Some(clip) = if treats { Some(&healing.treats) } else { own.then_some(&healing.own) }.filter(|c| !c.is_empty()) {
            let until = Hold::Until(now + BEAT * 4.);
            match &mut state.torso {
                Some(playing) if playing.clip == *clip => playing.hold = until,
                torso => *torso = Some(Playing { clip: clip.clone(), start: now, hold: until }),
            }
        }
        state.heals = Some(healing);
    }
}

#[cfg(test)]
mod tests {
    use super::super::fighters::tests::{fight, place, put, someone, state};
    use super::super::figures::State;
    use super::*;

    fn stage(at: Vec3, worse_off: bool) -> (World, Solid, usize) {
        let (mut world, solid) = place(vec3(200., -150., 0.));
        let player = world.player;
        world.ents[player].put_key(PLAYER_TEAM, "blue");
        let heals = Healing::new((8., 100.), worse_off, ["TREATS", "OWN"]);
        let id = put(&mut world, at, State { heals: Some(heals), ..someone("blue", "red", fight()) });
        (world, solid, id)
    }
    fn go(world: &mut World, solid: &Solid, seconds: f32) {
        for _ in 0..(seconds * 20.).round() as usize {
            world.time += 0.05;
            tick(world, Some(solid));
            figures::tick(world, Some(solid), 0.05);
        }
    }

    /// TC-5 (R-EF-008.C9): it comes up to the hurt player and heals them, a bit at a time, up to the most.
    #[test]
    fn one_heals_the_player() {
        let (mut world, solid, id) = stage(vec3(420., -150., 24.), false);
        world.player_health = 40.;
        go(&mut world, &solid, 0.1);
        assert_eq!(world.player_health, 40., "too far off");
        go(&mut world, &solid, 1.);
        assert!(world.player_health > 40. && state(&world, id).torso.as_ref().is_some_and(|p| p.clip == "TREATS"));
        go(&mut world, &solid, 2.);
        assert_eq!(world.player_health, 100.);
        assert!(world.ents[id].origin.distance(vec3(200., -150., 24.)) < REACH);
        assert!(state(&world, id).walk.is_none());
    }

    /// TC-5 (C9): not one of another side, nor the dead; the weak look after themselves, and some
    /// only after one worse off than they are.
    #[test]
    fn one_heals_only_whom_it_should() {
        let near = vec3(260., -150., 24.);
        let after = |health: f32, own: f32, worse_off: bool, team: &str| {
            let (mut world, solid, id) = stage(near, worse_off);
            world.player_health = health;
            let its = &mut world.ents[id].figure.as_mut().unwrap().state;
            (its.health, its.team) = (own, team.into());
            go(&mut world, &solid, 0.05);
            (world.player_health, state(&world, id).health)
        };
        assert_eq!(after(50., 100., false, "blue"), (58., 100.));
        assert_eq!(after(50., 100., false, "red"), (50., 100.));
        assert_eq!(after(0., 100., false, "blue"), (0., 100.));
        assert_eq!(after(10., 25., false, "blue"), (10., 33.));
        assert_eq!(after(80., 60., true, "blue"), (80., 68.));
        assert_eq!(after(50., 60., true, "blue"), (58., 60.));
    }

    /// TC-5 (C9): what a script sends it to do comes first.
    #[test]
    fn an_errand_comes_before_healing() {
        let (mut world, solid, id) = stage(vec3(260., -150., 24.), false);
        world.player_health = 50.;
        world.ents[id].figure.as_mut().unwrap().state.go(vec3(260., -400., 24.), Default::default());
        go(&mut world, &solid, 1.);
        assert_eq!(world.player_health, 50.);
        assert!(world.ents[id].origin.y < -200.);
    }
}
