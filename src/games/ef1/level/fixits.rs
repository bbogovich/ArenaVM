//! The Etherians' menders (`ambient_etherian_fixits`): fireflies that rest about their place until
//! something they can see is broken, and then fly to it and make it whole, which a level may wait for.
//!
//! Read from the game's program without running it (efgamex86.dll: what one is `0x20058bf0`, how it
//! finds what is broken `0x20057ac0`, how it mends it `0x20058020`). Marked assumed: how the lights
//! look, and that one broken thing isn't in the way of being seen itself.
use super::fliers::{Flies, LIGHTS};
use super::Host;
use crate::arena::script::fixtures::{Fixture, Use};
use crate::arena::script::shot_look::Lights;
use crate::arena::script::world::World;
use crate::games::ef1::fixtures::number;
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(in crate::games::ef1) const CLASS: &str = "ambient_etherian_fixits";

/// Keys the map leaves out.
const SPEED: f32 = 100.;
const RADIUS: f32 = 20.;
const COUNT: f32 = 6.;
const MOST: f32 = 10.;
/// It looks round this often, about every other time.
const LOOKS: f32 = 0.1;
const SEES: f32 = 1024.;
/// At work it is this near, goes this fast, and takes this long; then it rests.
const NEAR: f32 = 32.;
const WORKS: f32 = 20.;
const TAKES: f32 = 1.5;
const RESTS: f32 = 0.3;
/// A swarm with this spawn flag stays by what it last mended.
const STAYS: u32 = 1;
const HUM: [&str; 2] = ["sound/ambience/stasis/fireflywhisper.wav", "sound/ambience/stasis/fireflywhisper.mp3"];
const MENDS: &str = "sound/ambience/stasis/fireflyfixed.wav";

pub(in crate::games::ef1) fn fixture(e: &BTreeMap<String, String>) -> Fixture {
    let or = |name, or| Some(number(e, name)).filter(|n| *n > 0.).unwrap_or(or);
    let lights = Lights { count: or("count", COUNT).min(MOST) as usize, stray: or("radius", RADIUS), ..LIGHTS };
    // Nothing harms it, and it stops nobody.
    Fixture { used: Use::Nothing, lights: Some(lights), ..Fixture::default() }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Mends {
    flies: Flies,
    speed: f32,
    /// What it is about to mend, and how much longer that takes once it is there.
    broken: Option<usize>,
    work: Option<f32>,
    /// Until it next looks round.
    left: f32,
}

impl Mends {
    pub(super) fn begin(world: &World, id: usize) -> Self {
        let speed = super::number(world, id, "speed").filter(|n| *n > 0.).unwrap_or(SPEED);
        Self { flies: Flies::begin(world, id), speed, broken: None, work: None, left: 0. }
    }
}

impl super::Scene<'_> {
    /// The nearest broken thing it can see.
    fn broken_near(&self, id: usize) -> Option<usize> {
        let from = self.world.ents[id].origin;
        let away = |other: usize| self.world.ents[other].origin.distance(from);
        let seen = |other: usize| {
            let thing = &self.world.ents[other];
            let Some(solid) = self.solid else { return true };
            let met = from.lerp(thing.origin, solid.shot_sweep(from, thing.origin, Vec3::ZERO).fraction);
            let within = |f: &Fixture| (met - thing.origin).cmpge(f.min - Vec3::ONE).all() && (met - thing.origin).cmple(f.max + Vec3::ONE).all();
            thing.fixture.as_deref().is_some_and(within)
        };
        let mut near: Vec<usize> = (0..self.world.ents.len()).filter(|&other| self.world.can_be_mended(other) && away(other) < SEES).collect();
        near.sort_by(|a, b| away(*a).total_cmp(&away(*b)));
        near.into_iter().find(|&other| seen(other))
    }
    pub(super) fn mend(&mut self, id: usize, mends: &mut Mends, dt: f32) {
        self.swarm_hums(id, &HUM);
        // Something else may have mended it first.
        let Some(broken) = mends.broken.filter(|&b| self.world.can_be_mended(b)) else {
            (mends.broken, mends.work) = (None, None);
            mends.flies.go(self.world, id, mends.speed, dt);
            mends.left -= dt;
            if mends.left <= 0. {
                mends.left = LOOKS;
                if self.random() < 0.5 {
                    mends.broken = self.broken_near(id);
                }
            }
            return;
        };
        let place = self.world.ents[broken].origin;
        let speed = if mends.work.is_some() { WORKS } else { mends.speed };
        let at = mends.flies.toward(self.world, id, place, speed, dt);
        match &mut mends.work {
            None if at.distance(place) < NEAR => {
                mends.work = Some(TAKES);
                self.world.say_sound(MENDS.to_owned(), place, false);
            }
            Some(left) if *left > dt => *left -= dt,
            Some(_) => {
                self.world.mend_fixture(broken, Some(id));
                if super::flags(self.world, id) & STAYS != 0 {
                    (mends.flies.home, mends.flies.to) = (place, None);
                }
                (mends.broken, mends.work, mends.left) = (None, None, RESTS);
            }
            None => {}
        }
    }
}
