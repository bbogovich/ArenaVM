//! The Etherian mines of the stasis levels (`ambient_etherian_mine`): each drifts by the place the
//! map gives it, goes after one of the Starfleet who comes near, and goes off on whoever of
//! another side touches it, or a moment after it is shot (R-EF-009.C14).
//!
//! Read from the game's program without running it (efgamex86.dll: spawn `0x20056d50`, think
//! `0x20056ec0`, touch `0x20057480`, die `0x20057410`, explode `0x200572c0`). Assumed: what stops
//! one is met as a wall is, and its blast is measured as the engine measures the others.
use super::Host;
use crate::arena::approach::Visitor;
use crate::arena::script::fighters::{PLAYER_TEAM, PLAYER_UNSEEN};
use crate::arena::script::fixtures::{Fixture, Use, Version};
use crate::arena::script::quake::Harm;
use crate::arena::script::world::World;
use macroquad::prelude::{vec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(in crate::games::ef1) const CLASS: &str = "ambient_etherian_mine";
pub(in crate::games::ef1) const MODEL: &str = "models/mapobjects/stasis/mine.md3";
const LOW: Vec3 = vec3(-8., -8., -30.);
const HIGH: Vec3 = vec3(8., 8., 8.);
const HEALTH: f32 = 1.;
const SPEED: f32 = 40.;
const RADIUS: f32 = 160.;
const SPLASH: (f32, f32) = (30., 64.);
const THINKS: f32 = 0.1;
/// Of its thoughts, this share look round for someone.
const LOOKS: f32 = 0.25;
/// Stopped, it isn't pushed anew for this long.
const STOPPED: f32 = 1.;
/// Shot, it goes off this long after, and up to this much later.
const FUSE: (f32, f32) = (0.3, 0.2);
/// The Etherians' side.
const OWNERS: &str = "stasis";
const SOUGHT: &str = "starfleet";

pub(in crate::games::ef1) fn fixture(_: &BTreeMap<String, String>) -> Fixture {
    // It stops nobody, as touching it is the end of it. Its target waits for the bang.
    Fixture { min: LOW, max: HIGH, health: Some(HEALTH), used: Use::Nothing, sets_off: Some(String::new()), ..Fixture::default() }
}

/// Whether one of this side sets a mine off by touching it.
fn sets_off_by(team: &str) -> bool {
    !team.is_empty() && !team.eq_ignore_ascii_case(OWNERS)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Mine {
    home: Vec3,
    /// How it is going, and until when it isn't pushed anew.
    velocity: Vec3,
    wait: f32,
    enemy: Option<usize>,
    /// Until it next thinks.
    think: f32,
    /// Until it goes off, once shot.
    fuse: Option<f32>,
    /// Pitch, yaw and roll, which only the fuse changes.
    turned: Vec3,
}

impl Mine {
    pub(super) fn begin(world: &World, id: usize) -> Self {
        let turned = super::facing(world, id);
        Self { home: world.ents[id].origin, velocity: Vec3::ZERO, wait: 0., enemy: None, think: THINKS, fuse: None, turned }
    }
}

fn team(world: &World, id: usize) -> &str {
    let e = &world.ents[id];
    if id == world.player {
        return e.key(PLAYER_TEAM).unwrap_or(SOUGHT);
    }
    e.figure.as_ref().map_or("", |f| f.state.team.as_str())
}
fn unseen(world: &World, id: usize) -> bool {
    let e = &world.ents[id];
    match &e.figure {
        _ if id == world.player => e.key(PLAYER_UNSEEN).is_some(),
        Some(figure) => figure.state.fight.as_ref().is_some_and(|f| f.unseen),
        None => true,
    }
}
fn eyes(body: &Visitor) -> Vec3 {
    vec3(body.origin.x, body.origin.y, body.low.z + crate::games::active().eye)
}
/// Do the boxes of a mine here and of this meet?
fn meets(at: Vec3, low: Vec3, high: Vec3) -> bool {
    (at + LOW).cmple(high + Vec3::ONE).all() && (at + HIGH).cmpge(low - Vec3::ONE).all()
}

impl super::Scene<'_> {
    fn given(&self, id: usize, key: &str, or: f32) -> f32 {
        super::number(self.world, id, key).filter(|n| *n > 0.).unwrap_or(or)
    }

    pub(super) fn mine(&mut self, id: usize, mine: &mut Mine, bodies: &[Visitor], dt: f32) {
        if self.world.ents[id].version == Version::Broken && mine.fuse.is_none() {
            let by_owner = self.world.ents[id].activator().is_some_and(|by| by < self.world.ents.len() && team(self.world, by) == OWNERS);
            if by_owner {
                // Its own side's harm does nothing to it.
                let e = &mut self.world.ents[id];
                (e.version, e.durability) = (Version::Whole, Some(HEALTH));
            } else {
                mine.fuse = Some(FUSE.0 + FUSE.1 * self.random());
            }
        }
        let at = self.world.ents[id].origin;
        if let Some(fuse) = &mut mine.fuse {
            *fuse -= dt;
            if *fuse <= 0. {
                return self.goes_off(id);
            }
        } else if bodies.iter().any(|b| meets(at, b.low, b.high) && b.who.is_some_and(|who| sets_off_by(team(self.world, who)))) {
            return self.goes_off(id);
        }
        mine.think -= dt;
        if mine.think <= 0. {
            mine.think = (mine.think + THINKS).max(0.);
            match mine.fuse {
                Some(_) => mine.turned += vec3(self.random() * 2. - 1., self.random() * 6. - 3., self.random() * 2. - 1.),
                None => self.ponder(id, mine, bodies),
            }
        }
        let to = self.moved(id, mine, dt);
        match mine.fuse {
            // Its box meets shots wherever it is, so only the fuse's tumble has to be sent.
            Some(_) => self.world.send(id, Some(to), Some(mine.turned), 0.),
            None => self.world.ents[id].origin = to,
        }
    }

    /// Look round, and set its course.
    fn ponder(&mut self, id: usize, mine: &mut Mine, bodies: &[Visitor]) {
        let (at, now) = (self.world.ents[id].origin, self.world.time);
        let (radius, speed) = (self.given(id, "radius", RADIUS), self.given(id, "speed", SPEED));
        if self.random() < LOOKS {
            let sought = bodies.iter().filter(|b| b.who.is_some_and(|who| team(self.world, who) == SOUGHT && !unseen(self.world, who)));
            let near = sought.filter(|b| b.origin.distance(at) <= radius && eyes(b).distance(mine.home) <= radius);
            if let Some(body) = near.min_by(|a, b| a.origin.distance(at).total_cmp(&b.origin.distance(at))) {
                if mine.enemy.is_none() {
                    mine.wait = 0.;
                }
                mine.enemy = body.who;
            }
        }
        if mine.wait > now {
            return;
        }
        if let Some(enemy) = mine.enemy {
            match bodies.iter().find(|b| b.who == Some(enemy)).map(eyes).filter(|eyes| eyes.distance(at) < radius) {
                Some(eyes) => mine.velocity = (eyes - at).normalize_or_zero() * speed,
                None => mine.enemy = None,
            }
            if mine.enemy.is_some() {
                return;
            }
        }
        let home = mine.home - at;
        let mut way = home.normalize_or_zero();
        if home.length() <= speed * 0.25 {
            way.z *= 0.25;
            way += vec3(self.random(), self.random(), self.random()) * 2. - Vec3::ONE;
            mine.wait = now + 0.5 + 0.2 * self.random();
        }
        mine.velocity = way.normalize_or_zero() * speed;
    }

    /// Where its course takes it, short of what is in the way.
    fn moved(&mut self, id: usize, mine: &mut Mine, dt: f32) -> Vec3 {
        let at = self.world.ents[id].origin;
        let to = at + mine.velocity * dt;
        if to == at {
            return at;
        }
        let now = self.world.time;
        let another = self.world.ents.iter().enumerate().any(|(other, e)| {
            other != id && !e.removed && e.class == CLASS && meets(to, e.origin + LOW, e.origin + HIGH) && to.distance(e.origin) < at.distance(e.origin)
        });
        if another {
            mine.wait = now + STOPPED;
            return at;
        }
        let Some(solid) = self.solid else { return to };
        let (middle, half) = ((LOW + HIGH) * 0.5, (HIGH - LOW) * 0.5);
        let met = solid.shot_sweep(at + middle, to + middle, half);
        // One the map puts partly in a wall comes out of it (assumed).
        if met.start_solid || met.fraction >= 1. {
            return to;
        }
        (mine.velocity, mine.wait) = (-mine.velocity, now + STOPPED);
        at.lerp(to, met.fraction)
    }

    fn goes_off(&mut self, id: usize) {
        let damage = self.given(id, "splashdamage", SPLASH.0);
        let radius = self.given(id, "splashradius", SPLASH.1);
        let which = 1 + ((self.random() * 3.) as u32).min(2);
        let e = &mut self.world.ents[id];
        let (at, target, by) = (e.origin, e.target().to_owned(), e.activator());
        e.removed = true;
        self.world.collision_dirty = true;
        self.world.wreck(at, super::super::wreck::barrel());
        self.world.harms.push(Harm { at, by: None, damage, radius, means: "explosion".into(), flat: false });
        self.world.say_sound(format!("sound/weapons/explosions/mine{which}.wav"), at, false);
        if !target.is_empty() {
            self.world.fire_named(&target, by);
        }
    }
}

#[cfg(test)]
#[path = "../mines_tests.rs"]
mod tests;
