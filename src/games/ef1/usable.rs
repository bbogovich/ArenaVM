//! A `func_usable` used by the player's hand or by what hits it (`efgamex86.dll`, read without
//! running it). Flag 128 lets the player use one. Flag 8 keeps it where it is: a use sets off what
//! it targets, and it answers no more until `wait` seconds have passed (none: ever), after which
//! the player may use it whatever its flags. Without flag 8 a use takes it away or puts it back,
//! and only taking it away sets off its targets. One with `health` is used by every hit and takes
//! no more after the one that uses it up.
use super::{asked, breakable};
use crate::arena::script::world::World;
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const ALWAYS_THERE: u32 = 8;
const BY_HAND: u32 = 128;
/// How far off the hand reaches.
const REACH: f32 = 64.;

/// What a saved game keeps of them.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Uses {
    ready: BTreeMap<usize, f32>,
    /// Those with flag 8 that have been used, which the player may use from then on.
    used: BTreeSet<usize>,
    health: BTreeMap<usize, f32>,
    /// The characters just used by hand, for the level to answer.
    #[serde(skip)]
    pub hailed: Vec<usize>,
}

fn number(world: &World, id: usize, key: &str) -> f32 {
    world.ents[id].key(key).and_then(|v| v.trim().parse().ok()).filter(|n: &f32| n.is_finite()).unwrap_or(0.)
}
fn flags(world: &World, id: usize) -> u32 {
    number(world, id, "spawnflags") as u32
}

/// As a level is read: one with health is something a shot finds.
pub fn prepare(world: &mut World) {
    for id in 0..world.ents.len() {
        if world.ents[id].class.eq_ignore_ascii_case("func_usable") && number(world, id, "health") > 0. {
            let health = number(world, id, "health");
            world.ents[id].count_hits(Some(health));
        } else if let Some(health) = breakable::health(world, id) {
            world.ents[id].count_hits(Some(health));
        }
    }
}

impl Uses {
    /// Use it, however that came about. Nothing while it isn't to be used; otherwise whether its
    /// targets go off.
    pub fn use_one(&mut self, world: &mut World, id: usize) -> Option<bool> {
        if self.ready.get(&id).is_some_and(|&ready| world.time < ready) {
            return None;
        }
        if flags(world, id) & ALWAYS_THERE == 0 {
            let away = world.ents[id].hidden;
            world.set_there(id, away);
            return Some(!away);
        }
        let wait = number(world, id, "wait");
        self.ready.insert(id, if wait > 0. { world.time + wait } else { f32::MAX });
        self.used.insert(id);
        Some(true)
    }

    /// What a script gives it: with some left it takes hits, with none it takes no more.
    pub fn set_health(&mut self, world: &mut World, id: usize, health: f32) {
        self.health.insert(id, health);
        world.ents[id].count_hits((health > 0.).then_some(health));
    }

    /// Each tick: what the hand is on and what was hit is used.
    pub fn tick(&mut self, world: &mut World) {
        if std::mem::take(&mut world.stage.pressed) {
            if let Some(id) = self.by_hand(world) {
                if world.ents[id].figure.is_some() {
                    self.hailed.push(id);
                } else {
                    world.set_off_by(id, world.player);
                }
            }
        }
        self.struck(world);
    }

    /// The one the player's hand is on, if they pressed Use: a brush or a character, whichever
    /// is met first.
    pub fn by_hand(&self, world: &World) -> Option<usize> {
        let feet = world.ents[world.player].origin;
        let eye = feet + Vec3::Z * crate::games::active().eye;
        let reach = eye + world.arsenal.forward.normalize_or_zero() * REACH;
        let brush = (0..world.ents.len())
            .filter(|&id| {
                let e = &world.ents[id];
                e.class.eq_ignore_ascii_case("func_usable") && !e.removed && !e.hidden && (flags(world, id) & BY_HAND != 0 || self.used.contains(&id))
            })
            .filter_map(|id| Some((id, world.met(id, eye, reach)?)));
        brush.chain(asked::by_hand(world, eye, reach)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id)
    }

    /// What was hit since the last tick is used, and the hit that takes the last of its health
    /// is the last it takes.
    pub fn struck(&mut self, world: &mut World) {
        for (id, amount) in std::mem::take(&mut world.stage.struck) {
            let health = self.health.get(&id).copied().unwrap_or_else(|| breakable::health(world, id).unwrap_or_else(|| number(world, id, "health")));
            if health <= 0. {
                continue;
            }
            self.health.insert(id, health - amount);
            if health - amount <= 0. {
                world.ents[id].count_hits(None);
            }
            if !breakable::is(world, id) {
                world.set_off_by(id, world.player);
            } else if health - amount <= 0. {
                breakable::shatter(world, id, world.player);
            }
        }
    }

    /// After a saved game is read, those used up take no more hits.
    pub fn restore(&self, world: &mut World) {
        for (&id, &health) in &self.health {
            if health <= 0. && id < world.ents.len() {
                world.ents[id].count_hits(None);
            }
        }
    }
}

