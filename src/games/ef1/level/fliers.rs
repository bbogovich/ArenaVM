//! The Etherians' fireflies (`ambient_etherian_fliers`): a handful of lights that fly from corner
//! to corner of a path, and that a shot scatters, which may be what a level waits for.
//!
//! Read from the game's program without running it (efgamex86.dll: what one is `0x20058a40`, how it
//! flies `0x200576e0`, what its end does `0x20057680`). Marked assumed: how the lights look and
//! move about each other, that they keep to every corner of their path, how one without a path
//! goes round, and that they leave the player alone, though the game has them turn on one who hurts them.
use super::going::corner;
use crate::arena::script::fixtures::{Fixture, Use};
use crate::arena::script::shot_look::{Lights, Part};
use crate::arena::script::world::World;
use crate::games::ef1::fixtures::{key, number};
use macroquad::prelude::{vec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(in crate::games::ef1) const CLASS: &str = "ambient_etherian_fliers";

pub(super) const SPEED: f32 = 140.;
/// Their course is set this often, and keeps this much of what it was.
const COURSE: f32 = 0.1;
const KEEPS: f32 = 0.7;
/// They have come to a corner within this.
const THERE: f32 = 16.;
const HALF: f32 = 20.;
const HEALTH: f32 = 40.;
/// How far from its place one without a path goes (assumed).
const ROUND: f32 = 48.;
/// The first of these the game has.
pub(super) const SOUND: [&str; 2] = ["sound/ambience/stasis/fireflyfixed.wav", "sound/ambience/stasis/fireflyfixed.mp3"];

pub(super) const LIGHTS: Lights = Lights {
    each: &[
        Part::Sprite { shader: "gfx/misc/stasisparticle1", radius: (5., 8.), alpha: (0.7, 1.), tint: [1.; 3], rolls: false },
        Part::Sprite { shader: "gfx/misc/stasisparticle2", radius: (10., 14.), alpha: (0.2, 0.4), tint: [1.; 3], rolls: true },
    ],
    // As many as the game has go with one.
    count: 6,
    stray: 18.,
    round: 2.4,
};

pub(in crate::games::ef1) fn fixture(e: &BTreeMap<String, String>) -> Fixture {
    let health = Some(number(e, "health")).filter(|h| *h > 0.).unwrap_or(HEALTH);
    let sets_off = Some(key(e, "target2").unwrap_or_default().to_owned());
    Fixture { min: Vec3::splat(-HALF), max: Vec3::splat(HALF), health: Some(health), used: Use::Nothing, goes: true, sets_off, lights: Some(LIGHTS), ..Fixture::default() }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Flies {
    pub(super) home: Vec3,
    /// The corner they make for.
    pub(super) to: Option<usize>,
    /// The way they go.
    course: Vec3,
    /// Until it is next set, and how long they have flown.
    left: f32,
    clock: f32,
}

impl Flies {
    pub(super) fn begin(world: &World, id: usize) -> Self {
        Self { home: world.ents[id].origin, to: corner(world, world.ents[id].target()), course: Vec3::ZERO, left: 0., clock: 0. }
    }
    /// On along the path, or round its place.
    pub(super) fn go(&mut self, world: &mut World, id: usize, speed: f32, dt: f32) {
        self.clock += dt;
        let goal = match self.to {
            Some(corner) => world.ents[corner].origin,
            None => self.home + vec3(self.clock.cos(), self.clock.sin(), (self.clock * 0.7).sin() * 0.5) * ROUND,
        };
        let at = self.toward(world, id, goal, speed, dt);
        if let Some(here) = self.to.filter(|_| at.distance(goal) < THERE) {
            self.to = corner(world, world.ents[here].target()).or(Some(here));
        }
    }
    /// A step to a place, which it comes round to; and where that leaves it.
    pub(super) fn toward(&mut self, world: &mut World, id: usize, goal: Vec3, speed: f32, dt: f32) -> Vec3 {
        let mut at = world.ents[id].origin;
        self.left -= dt;
        if self.left <= 0. {
            self.left = (self.left + COURSE).max(0.);
            let wanted = (goal - at).normalize_or_zero();
            self.course = (wanted * (1. - KEEPS) + self.course * KEEPS).normalize_or(wanted);
        }
        // They slow down to turn round, or they would go round a near corner for ever.
        let turned = self.course.dot((goal - at).normalize_or_zero()).clamp(0.25, 1.);
        at += self.course * (speed * turned * dt).min(at.distance(goal).max(1.));
        world.ents[id].origin = at;
        at
    }
}

impl super::Scene<'_> {
    /// They are heard as long as they are there.
    pub(super) fn swarm_hums(&mut self, id: usize, sounds: &[&str]) {
        if !self.world.loops.contains_key(&id) {
            let sound = sounds.iter().copied().find(|path| self.assets.contains(path)).unwrap_or(sounds[0]);
            self.world.loops.insert(id, sound.into());
        }
    }
}
