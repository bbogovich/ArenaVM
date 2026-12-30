//! Fighters who use the places a map has for a fight: one to shoot from, or, hurt or
//! now and then of its own accord, one the enemy can't see. No two go to the same one, and of those
//! who fight together only one at a time goes after an enemy they have lost sight of. Which figures
//! do, and what class the places are, is the game's to say: it gives a figure's fight a `Cover`.
//! At its place one kneels for a while, and so does the one of them nearest the enemy, over whom the
//! others can shoot.
//!
//! The rules and figures were read from Elite Force's program (`0x20052850`, `0x20052cc0`,
//! `0x200532d0`, `0x20053d40`, `0x20093650`) without running it; what is assumed says so.
use super::fighters::clear;
use super::figures::{self, State, ABOVE_FEET};
use super::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

/// A map's flag on a place kept for an ambush.
const AMBUSH: u32 = 8;
/// How far off a place, and a friend, may be; and how near the enemy a place is none.
const REACH: f32 = 512.;
const TOO_NEAR: f32 = 128.;
/// A place whose direction is this near the enemy's (the cosine) isn't gone to.
const TOWARD: f32 = 0.75;
/// Seconds between two moves, seconds down in hiding, and seconds it waits for one it has lost.
const ROAMS: (f32, f32) = (4., 6.);
const HIDES: (f32, f32) = (3., 4.5);
const STICKS: (f32, f32) = (2., 4.);
/// Seconds down on its heels: hiding, or being the foremost; and having come to a place.
const KNEELS: (f32, f32) = (3., 5.);
const KNEELS_THERE: (f32, f32) = (2., 4.);
/// How often one looks whether it is the foremost, in seconds (assumed).
const LOOKS_ROUND: f32 = 0.3;
/// One move in so many is to hide, if no more than one friend does.
const HIDES_ONCE_IN: u32 = 6;
/// One hurt while others are before it hides once in so many times.
const FLINCHES_ONCE_IN: u32 = 17;
/// With this much of its health left, one gets away from whoever hurt it, once (assumed).
const BADLY_HURT: f32 = 0.35;
/// How near its place one has come to it, and when it looks again after a way that led nowhere (assumed).
const THERE: f32 = 40.;
const LOOKS_AGAIN: f32 = 1.5;

/// What one is doing about it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Doing {
    #[default]
    Fights,
    ToHide,
    Hides,
    ToShoot,
    /// It goes after an enemy it can't see.
    Hunts,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cover {
    /// What the game calls such a place in a map.
    class: String,
    pub doing: Doing,
    /// The place it has, or is going to, which is nobody else's.
    pub point: Option<usize>,
    /// It has been hurt since it last thought of it.
    pub hurt: bool,
    /// It has already got away once.
    fled: bool,
    /// The last place it found no way to.
    avoids: Option<usize>,
    /// When it moves next, when it has hidden long enough, and until when it waits.
    roams: f32,
    until: f32,
    sticks: f32,
    /// Where it last saw its enemy.
    seen_at: Vec3,
    /// Until when it kneels, once it stands still; whether it is down for that; and when it looks
    /// next whether it is the foremost.
    #[serde(default)]
    kneels: f32,
    #[serde(default)]
    down: bool,
    #[serde(default)]
    counts: f32,
}
impl Cover {
    /// For one who uses the places of this class.
    pub fn among(class: &str) -> Self {
        Self { class: class.into(), ..Self::default() }
    }
    /// Nobody to fight, or something else to do: its place is free again.
    pub fn leave(&mut self) {
        (self.doing, self.point, self.kneels) = (Doing::Fights, None, 0.);
    }
}

/// Whom it fights and how that stands.
pub(super) struct Facing {
    pub sees: bool,
    /// The middle of the enemy, and the top of their head.
    pub middle: Vec3,
    pub head: Vec3,
    /// Its weapon carries so far.
    pub reaches: bool,
    /// It runs when it moves.
    pub runs: bool,
}

/// What its friends near it are doing.
#[derive(Default)]
struct Friends {
    near: usize,
    /// Those between it and the enemy.
    before: usize,
    hiding: usize,
    shooting: usize,
    hunting: bool,
    kneeling: bool,
}
fn friends(world: &World, here: Vec3, state: &State, enemy: Vec3) -> Friends {
    let mut found = Friends::default();
    for e in &world.ents {
        let Some(other) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && !e.removed && !e.hidden && !s.team.is_empty() && s.team == state.team) else { continue };
        if e.origin.distance(here) > REACH {
            continue;
        }
        found.near += 1;
        let toward = (e.origin - here).normalize_or_zero().dot((enemy - here).normalize_or_zero());
        found.before += usize::from(toward > 0.707 && e.origin.distance(enemy) < here.distance(enemy));
        let Some(cover) = other.fight.as_ref().and_then(|f| f.cover.as_ref()) else { continue };
        found.kneeling |= cover.down;
        match cover.doing {
            Doing::ToHide | Doing::Hides => found.hiding += 1,
            Doing::ToShoot => found.shooting += 1,
            // One that finds no way there holds nobody up.
            Doing::Hunts => found.hunting |= other.walk.is_some() || world.time < cover.until,
            _ => {}
        }
    }
    found
}

/// Whether somebody living has this place; one that is thinking just now isn't counted.
pub(super) fn has_taken(world: &World, point: usize) -> bool {
    world.ents.iter().filter(|e| !e.removed).filter_map(|e| e.figure.as_ref()).any(|f| !f.state.dead && f.state.fight.as_ref().and_then(|f| f.cover.as_ref()).is_some_and(|c| c.point == Some(point)))
}

/// The nearest free place to shoot at the enemy from, or to hide from them.
fn choose(world: &World, solid: Option<&Solid>, here: Vec3, state: &State, cover: &Cover, enemy: &Facing, hide: bool) -> Option<usize> {
    let toward = (enemy.middle - here).normalize_or_zero();
    let ambush = |id: usize| world.ents[id].key("spawnflags").and_then(|f| f.trim().parse::<u32>().ok()).unwrap_or(0) & AMBUSH != 0;
    let mut near: Vec<(f32, usize)> = world.ents.iter().enumerate().filter(|(_, e)| !e.removed && e.class == cover.class).map(|(id, e)| (e.origin.distance(here), id)).filter(|(far, _)| *far <= REACH).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.into_iter().map(|(_, id)| id).find(|&id| {
        let at = world.ents[id].origin;
        let own = cover.point == Some(id) || cover.avoids == Some(id);
        if own || ambush(id) || at.distance(enemy.middle) < TOO_NEAR || (at - here).normalize_or_zero().dot(toward) >= TOWARD {
            return false;
        }
        if has_taken(world, id) || figures::taken(world, at, state.half_width, state.height) {
            return false;
        }
        let eye = at + Vec3::Z * (state.height * 0.88 - ABOVE_FEET);
        let shows = clear(solid, eye, enemy.middle) || clear(solid, eye, enemy.head);
        shows != hide
    })
}

/// Set out for a place, if there is one.
fn goes(world: &World, solid: Option<&Solid>, id: usize, state: &mut State, cover: &mut Cover, enemy: &Facing, hide: bool) -> bool {
    let here = world.ents[id].origin;
    let Some(point) = choose(world, solid, here, state, cover, enemy, hide) else { return false };
    (cover.point, cover.doing) = (Some(point), if hide { Doing::ToHide } else { Doing::ToShoot });
    state.go(world.ents[point].origin, figures::ways(world));
    if let Some(walk) = &mut state.walk {
        walk.pursuit = Some(enemy.runs);
    }
    // It doesn't slide along in a clip it was left standing in.
    state.legs = None;
    true
}

/// Let one decide where to fight from. True when it is seen to, and so doesn't go after the enemy.
pub(super) fn step(world: &World, solid: Option<&Solid>, id: usize, state: &mut State, cover: &mut Cover, enemy: &Facing, planned: &mut bool) -> bool {
    let (now, here) = (world.time, world.ents[id].origin);
    if state.walk.as_ref().is_some_and(|w| w.pursuit.is_none()) {
        // A script sends it somewhere.
        cover.leave();
        return false;
    }
    if enemy.sees {
        (cover.seen_at, cover.sticks) = (enemy.middle, now + gen_range(STICKS.0, STICKS.1));
        if cover.roams == 0. {
            // Not all at once.
            cover.roams = now + gen_range(0., ROAMS.0);
        }
    } else if cover.seen_at == Vec3::ZERO {
        // Told of an enemy, or having heard them, it goes to look.
        cover.seen_at = enemy.middle;
    }
    let turn = |state: &mut State, to: Vec3| state.facing = Some((to.y - here.y).atan2(to.x - here.x).to_degrees());
    if matches!(cover.doing, Doing::ToHide | Doing::ToShoot) {
        if state.walk.is_some() {
            if cover.doing == Doing::ToHide {
                // It turns its back on them.
                state.facing = None;
            }
            return true;
        }
        let there = cover.point.is_some_and(|p| (world.ents[p].origin - here).truncate().length() <= THERE);
        if !there {
            (cover.avoids, cover.roams) = (cover.point, now + LOOKS_AGAIN);
            cover.leave();
        } else if cover.doing == Doing::ToHide {
            (cover.doing, cover.until) = (Doing::Hides, now + gen_range(HIDES.0, HIDES.1));
            cover.kneels = now + gen_range(KNEELS_THERE.0, KNEELS_THERE.1);
        } else {
            (cover.doing, cover.roams) = (Doing::Fights, now + gen_range(ROAMS.0, ROAMS.1));
            cover.kneels = now + gen_range(KNEELS_THERE.0, KNEELS_THERE.1);
        }
    }
    if cover.doing == Doing::Hides {
        if now < cover.until {
            turn(state, cover.seen_at);
            return true;
        }
        (cover.doing, cover.roams) = (Doing::Fights, now + gen_range(STICKS.0, STICKS.1));
        cover.sticks = now;
    }
    // Looking for a place, and for a way there, is for one at a time.
    if cover.hurt && !*planned {
        cover.hurt = false;
        let badly = !cover.fled && state.health < state.max_health * BADLY_HURT;
        let group = friends(world, here, state, enemy.middle);
        let foremost = group.near > 0 && group.before == 0 && !(group.shooting > 2 && group.hiding > 2);
        if badly || foremost || gen_range(0, FLINCHES_ONCE_IN) == 0 {
            *planned = true;
            if goes(world, solid, id, state, cover, enemy, true) {
                cover.fled |= badly;
                return true;
            }
        }
    }
    // The foremost of them goes down where it is and stays there, so that the others shoot over it.
    if enemy.sees && enemy.reaches && now >= cover.kneels && now >= cover.counts && low(state) {
        cover.counts = now + LOOKS_ROUND;
        let eye = here + Vec3::Z * (state.crouch_height * 0.88 - ABOVE_FEET);
        let group = friends(world, here, state, enemy.middle);
        // Not where it would see nothing from down there (assumed).
        if group.near > 0 && group.before == 0 && !group.kneeling && (clear(solid, eye, enemy.middle) || clear(solid, eye, enemy.head)) {
            cover.kneels = now + gen_range(KNEELS.0, KNEELS.1);
            if cover.doing == Doing::Hunts {
                cover.doing = Doing::Fights;
            }
            if state.walk.as_ref().is_some_and(|w| w.pursuit.is_some()) {
                state.walk = None;
            }
        }
    }
    if now < cover.kneels && state.walk.is_none() && low(state) {
        if !enemy.sees {
            turn(state, cover.seen_at);
        }
        return true;
    }
    if enemy.sees {
        if cover.doing == Doing::Hunts {
            (cover.doing, cover.roams) = (Doing::Fights, now + gen_range(STICKS.0, STICKS.1));
        }
        if now >= cover.roams && !*planned {
            cover.roams = now + gen_range(ROAMS.0, ROAMS.1);
            *planned = true;
            let hide = gen_range(0, HIDES_ONCE_IN) == 0 && friends(world, here, state, enemy.middle).hiding <= 1;
            if goes(world, solid, id, state, cover, enemy, hide) {
                return true;
            }
        }
        // At its place it stays, if it can hit them from there.
        return cover.point.is_some() && enemy.reaches;
    }
    if cover.doing == Doing::Hunts {
        return false;
    }
    let waits = now < cover.sticks || friends(world, here, state, enemy.middle).hunting;
    if waits {
        turn(state, cover.seen_at);
        if state.walk.as_ref().is_some_and(|w| w.pursuit.is_some()) {
            state.walk = None;
        }
        return true;
    }
    cover.leave();
    (cover.doing, cover.until) = (Doing::Hunts, now + LOOKS_AGAIN);
    false
}

/// Whether it can get down on its heels.
fn low(state: &State) -> bool {
    state.crouch_height > 0. && !state.manner.crouch[0].is_empty()
}
/// Let one down or up as its place asks. One a script made crouch is left as it is.
pub(super) fn kneel(state: &mut State, cover: &mut Cover, now: f32) {
    let down = now < cover.kneels && state.walk.is_none() && low(state);
    if down != cover.down && (cover.down || !state.crouched) {
        state.crouch(down, now);
        cover.down = down;
        if state.walk.is_some() {
            // It gets up as it goes.
            state.legs = None;
        }
    }
}
/// A scene begins, or it has nobody left to fight: it gets up.
pub(super) fn stand(state: &mut State, cover: &mut Cover, now: f32) {
    cover.kneels = 0.;
    kneel(state, cover, now);
}

#[cfg(test)]
#[path = "cover_tests.rs"]
mod tests;
