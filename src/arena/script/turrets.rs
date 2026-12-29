//! Guns standing where a map places them, on an arm that swings and a head that tips: each looks for
//! whom its side is against, turns to them and fires. Which entities these are, their parts and
//! their figures are the game's (`Fixture::turret`); sides, sight and harm are as for those who
//! fight (`super::fighters`), and breaking is the fixture's.
use super::arsenal::{self, Round};
use super::fighters::{self, Foe};
use super::fixtures::Version;
use super::world::{Ent, Event, World, PLACED_BASE};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

/// How often one looks round, in seconds.
const LOOK: f32 = 0.1;
/// The renderer's ids for the arm and the head of what a map entity draws, past the ids of its
/// versions (`Version::drawn_as`).
pub const ARM: usize = 4;
pub const HEAD: usize = 5;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turret {
    pub team: String,
    pub against: String,
    /// The way its base is turned, in degrees round up.
    pub yaw: f32,
    /// Where its base stands from its own place; the arm from that, as the base is turned; and the
    /// head from the arm, turning with it.
    pub base: Vec3,
    pub arm: Vec3,
    pub head: Vec3,
    /// How far off it notices anyone, from its base.
    pub radius: f32,
    /// Degrees it turns a second, and how far the arm swings and the head tips from rest.
    pub turn: f32,
    pub swing: f32,
    pub tip: f32,
    /// How far ahead of the head its shots begin, and each shot of a round of firing: when, and how
    /// far to the left.
    pub muzzle: f32,
    pub shots: Vec<(f32, f32)>,
    pub cycle: f32,
    /// What it shoots: the name of the flight, and its speed, harm and burst.
    pub round: String,
    pub speed: f32,
    pub damage: f32,
    pub splash: f32,
    pub splash_radius: f32,
    pub means: String,
    /// What its shot is drawn as.
    pub look: &'static [super::shot_look::Part],
    pub fire_sound: &'static str,
    pub wake_sound: &'static str,
    pub rest_sound: &'static str,
    /// As it begins and ends turning; and each second while it looks for whom it has lost.
    pub move_sound: &'static str,
    pub stop_sound: &'static str,
    pub search_sound: &'static str,
    /// Seconds from noticing someone, after a rest, to the first shot; and how long after it last
    /// had someone it turns back.
    pub ready: f32,
    pub memory: f32,
    /// The map places it switched off.
    pub off: bool,
}

/// What it is doing.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Aim {
    pub on: bool,
    /// Its arm's and head's turn from rest, in degrees, up positive.
    pub yaw: f32,
    pub pitch: f32,
    pub enemy: Option<usize>,
    /// When it may fire, when it gives up holding its aim, when it next looks, when the round of
    /// firing began and how many of its shots have gone.
    pub ready_at: f32,
    pub holds_until: f32,
    pub look_at: f32,
    pub began: f32,
    pub fired: usize,
    /// Whether it was turning when it last moved, and when it next sounds its search.
    #[serde(default)]
    pub turning: bool,
    #[serde(default)]
    pub search_at: f32,
}

/// Where the arm and head are and how they are turned.
pub struct Posed {
    pub arm: (Vec3, Quat),
    pub head: (Vec3, Quat),
}

impl Turret {
    pub fn pose(&self, origin: Vec3, rotation: Quat, yaw: f32, pitch: f32) -> Posed {
        let base = rotation * Quat::from_rotation_z(self.yaw.to_radians());
        let arm_turn = base * Quat::from_rotation_z(yaw.to_radians());
        let arm = origin + rotation * self.base + base * self.arm;
        let head = arm + arm_turn * self.head;
        Posed { arm: (arm, arm_turn), head: (head, arm_turn * Quat::from_rotation_y(-pitch.to_radians())) }
    }
    fn flight(&self) -> Round {
        Round { speed: self.speed, direct: self.damage, splash: self.splash, radius: self.splash_radius, means: self.means.clone(), life: Some(10.), look: self.look, ..Round::default() }
    }
}

fn settings(e: &Ent) -> Option<&Turret> {
    e.fixture.as_ref()?.turret.as_deref()
}
/// The side and enemies of a turret, for anything that asks about its shots.
pub(super) fn side(e: &Ent) -> Option<(&str, &str)> {
    settings(e).map(|t| (t.team.as_str(), t.against.as_str()))
}
impl World {
    /// Switch a turret on or off.
    pub(super) fn switch_turret(&mut self, id: usize) {
        if let Some(aim) = self.ents[id].turret.as_mut() {
            aim.on = !aim.on;
            aim.enemy = None;
        }
    }
    /// The arm and head of every turret standing whole, as `transforms` gives what moves: each from
    /// where the map left it.
    pub(super) fn turret_transforms(&self, out: &mut Vec<(usize, Vec3, Quat)>) {
        for e in &self.ents {
            let (Some(turret), Some(aim), Some(index)) = (settings(e), e.turret.as_ref(), e.map_index) else { continue };
            if e.removed || e.hidden || e.version == Version::Broken {
                continue;
            }
            let was = turret.pose(e.start_origin, Quat::IDENTITY, 0., 0.);
            let is = turret.pose(e.origin, e.rotation, aim.yaw, aim.pitch);
            for (part, was, is) in [(ARM, was.arm, is.arm), (HEAD, was.head, is.head)] {
                let turned = (is.1 * was.1.inverse()).normalize();
                out.push((PLACED_BASE * part + index, is.0 - turned * was.0, turned));
            }
        }
    }
}

/// How far round to turn from one heading to another, the short way.
fn round_to(from: f32, to: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}
/// The nearest whom it is against, within reach and in clear sight of its muzzle.
fn nearest(world: &World, solid: Option<&Solid>, id: usize, turret: &Turret, head: Vec3, from: Vec3) -> Option<usize> {
    let sees = |foe: &Foe| {
        let middle = foe.middle();
        let muzzle = head + (middle - head).normalize_or_zero() * turret.muzzle;
        fighters::clear(solid, muzzle, middle)
    };
    (0..world.ents.len())
        .filter(|&other| other != id)
        .filter_map(|other| fighters::foe(world, other))
        .filter(|foe| fighters::hostile((&turret.team, &turret.against), (foe.team, foe.against)))
        .map(|foe| (foe.middle().distance(from), foe))
        .filter(|(far, foe)| *far <= turret.radius && sees(foe))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, foe)| foe.id)
}

/// Let every turret that is switched on and whole look, turn and fire.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, dt: f32) {
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        if e.turret.is_none() || e.removed || e.hidden || e.version == Version::Broken {
            continue;
        }
        let Some(turret) = settings(e).cloned() else { continue };
        let Some(mut aim) = e.turret.clone() else { continue };
        let (origin, rotation) = (e.origin, e.rotation);
        work(world, assets, solid, id, &turret, &mut aim, origin, rotation, dt);
        world.ents[id].turret = Some(aim);
    }
}

#[allow(clippy::too_many_arguments)]
fn work(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, turret: &Turret, aim: &mut Aim, origin: Vec3, rotation: Quat, dt: f32) {
    let now = world.time;
    let at = origin + rotation * turret.base;
    let say = |world: &mut World, sound: &str| {
        if !sound.is_empty() {
            world.events.push(Event::Sound(sound.to_owned(), at));
        }
    };
    // Switched off, it stays as it was left.
    if !aim.on {
        aim.enemy = None;
        return;
    }
    if now >= aim.look_at {
        aim.look_at = now + LOOK;
        let head = turret.pose(origin, rotation, aim.yaw, aim.pitch).head.0;
        let found = nearest(world, solid, id, turret, head, at);
        match (aim.enemy, found) {
            (None, Some(_)) => {
                if aim.holds_until < now {
                    say(world, turret.wake_sound);
                    aim.ready_at = now + turret.ready;
                }
            }
            (Some(_), None) => say(world, turret.rest_sound),
            _ => {}
        }
        aim.enemy = found;
    }
    let target = aim.enemy.and_then(|enemy| fighters::foe(world, enemy)).map(|foe| foe.middle());
    let posed = turret.pose(origin, rotation, aim.yaw, aim.pitch);
    let base = rotation * Quat::from_rotation_z(turret.yaw.to_radians());
    let (yaw, pitch) = match target {
        Some(target) => {
            aim.holds_until = now + turret.memory;
            let way = base.inverse() * (target - posed.head.0);
            (way.y.atan2(way.x).to_degrees(), way.z.atan2(way.truncate().length()).to_degrees())
        }
        None if now < aim.holds_until => {
            if now >= aim.search_at {
                aim.search_at = now + 1.;
                say(world, turret.search_sound);
            }
            return;
        }
        None => (0., 0.),
    };
    let most = turret.turn * dt;
    let toward = |from: f32, to: f32, limit: f32| (from + round_to(from, to.clamp(-limit, limit)).clamp(-most, most)).clamp(-limit, limit);
    let was = vec2(aim.yaw, aim.pitch);
    aim.yaw = toward(aim.yaw, yaw, turret.swing);
    aim.pitch = toward(aim.pitch, pitch, turret.tip);
    let turning = vec2(aim.yaw, aim.pitch).distance(was) > 0.01;
    if turning != std::mem::replace(&mut aim.turning, turning) {
        say(world, if turning { turret.move_sound } else { turret.stop_sound });
    }
    if target.is_some() && now >= aim.ready_at {
        fire(world, assets, id, turret, aim, origin, rotation);
    }
}

/// The next shot of the round of firing, when it is due. It goes the way the head points.
fn fire(world: &mut World, assets: &mut Assets, id: usize, turret: &Turret, aim: &mut Aim, origin: Vec3, rotation: Quat) {
    let now = world.time;
    if aim.fired >= turret.shots.len() && now >= aim.began + turret.cycle {
        aim.fired = 0;
    }
    let Some(&(when, side)) = turret.shots.get(aim.fired) else { return };
    if aim.fired == 0 {
        aim.began = now;
        if let Some(index) = world.ents[id].map_index {
            world.events.push(Event::Replay(PLACED_BASE * HEAD + index));
        }
    } else if now < aim.began + when {
        return;
    }
    aim.fired += 1;
    let (head, turned) = turret.pose(origin, rotation, aim.yaw, aim.pitch).head;
    let from = head + turned * vec3(turret.muzzle, side, 0.);
    let ahead = turned * Vec3::X;
    let key = turret.round.to_ascii_lowercase();
    world.rounds.entry(key.clone()).or_insert_with(|| Some(turret.flight()));
    world.events.push(Event::Sound(turret.fire_sound.to_owned(), from));
    arsenal::launch(world, assets, &key, from, ahead, id);
}
