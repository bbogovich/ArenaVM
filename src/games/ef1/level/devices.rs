//! Three things of its maps that are switched by whatever uses them (`efgamex86.dll`, read without
//! running it): the glow of a stasis teleporter (`fx_teleporter`, `0x20063650` to `0x20063800`, drawn
//! by `0x20023d60`), a crew member's beam with nobody in it (`fx_crew_beam_in`, `0x20063510`) and the
//! hidden gun of the stasis ship (`misc_stasis_shooter`, `0x20081bb0` to `0x20082290`).
//!
//! Assumed: which of the tube's figures are its ends and which their growth, the colours, that the
//! gun shoots from its own place, and what its shot looks like.
use super::{named, Scene};
use crate::arena::script::arsenal::{self, Round};
use crate::arena::script::figures;
use crate::arena::script::fighters::{PLAYER_TEAM, PLAYER_UNSEEN};
use crate::arena::script::fixtures::Version;
use crate::arena::script::fx::{beaming, tubes::Tube};
use crate::arena::script::shot_look::Part;
use crate::arena::script::world::{Event, World};
use crate::games::ef1::icarus::Host;
use crate::games::ef1::{arriving, skill};
use macroquad::prelude::{vec3, Vec3};
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const TELEPORTER: &str = "fx_teleporter";
const BEAM: &str = "fx_crew_beam_in";
const SHOOTER: &str = "misc_stasis_shooter";
pub(super) const CLASSES: [&str; 3] = [TELEPORTER, BEAM, SHOOTER];

/// What a teleporter's spawn flags say: it is off until used, and gives off no sparks.
const STARTS_OFF: u32 = 1;
const PLAIN: u32 = 2;
/// How often its light is renewed, and how near one has to be to see it spark.
const GLOWS: f32 = 0.1;
const SPARKS: f32 = 256.;

/// A beam that takes away rather than brings.
const AWAY: u32 = 1;

/// The gun's side, on which it doesn't fire.
const SIDE: &str = "stasis";
/// It looks for somebody so often, so far each way from it; how often it takes the player as soon as
/// it sees him; and how long it waits after a shot, at least and at most.
const LOOKS: f32 = 0.5;
const REACH: f32 = 512.;
const PLAYER_FIRST: f32 = 0.6;
const RESTS: (f32, f32) = (2., 4.);
/// The longest before it first looks round.
const WAKES: f32 = 4.;
const SPEED: f32 = 550.;
const FIRES: &str = "sound/weapons/stasis_alien/fire.wav";
const SHOT: &[Part] = &[
    Part::Sprite { shader: "gfx/misc/purpleparticle", radius: (6., 8.), alpha: (0.8, 1.), tint: [1.; 3], rolls: true },
    Part::Sprite { shader: "gfx/misc/blueparticle", radius: (10., 14.), alpha: (0.4, 0.6), tint: [1.; 3], rolls: true },
];

pub(super) type All = BTreeMap<usize, Device>;

/// How one is now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Device {
    on: bool,
    next: f32,
    /// The thing a gun is part of, once it has been used.
    owner: Option<usize>,
    /// When it may fire again.
    ready: f32,
}

/// The map's, as they begin.
pub(super) fn setup(world: &mut World) -> All {
    let mut out = All::new();
    for id in 0..world.ents.len() {
        let class = world.ents[id].class.to_ascii_lowercase();
        if class != TELEPORTER && class != SHOOTER {
            continue;
        }
        let mut one = Device::default();
        if class == TELEPORTER {
            let off = super::flags(world, id) & STARTS_OFF != 0;
            // One that is off and has no name, so that nothing can switch it on, glows after all.
            one.on = !off || world.ents[id].name.is_empty();
            one.next = world.time + 1.;
            if !off || named(world, id, "soundset").is_some() {
                world.loops.insert(id, arriving::STASIS.to_owned());
            }
        }
        out.insert(id, one);
    }
    out
}

impl Scene<'_> {
    /// Something uses one.
    pub(super) fn use_device(&mut self, id: usize) {
        let now = self.world.time;
        let class = self.world.ents[id].class.to_ascii_lowercase();
        if class == BEAM {
            return self.beam(id);
        }
        let mut one = self.level.kept.devices.remove(&id).unwrap_or_default();
        if class == TELEPORTER {
            one.on = !one.on;
            one.next = now + GLOWS;
            if one.on {
                self.world.loops.insert(id, arriving::STASIS.to_owned());
            } else {
                self.world.loops.remove(&id);
            }
        } else {
            one.owner = one.owner.or_else(|| self.owner(id));
            if one.owner.is_some() {
                one.on = !one.on;
                one.next = now + self.random() * WAKES;
            } else {
                self.wrong(id, "is no breakable thing's target, so that it does nothing".into());
            }
        }
        self.level.kept.devices.insert(id, one);
    }

    /// The beam comes or goes where its target is, or where it is itself without one.
    fn beam(&mut self, id: usize) {
        let target = self.world.ents[id].target().to_owned();
        let at = if target.is_empty() { Some(id) } else { self.find(&target, id) };
        let Some(at) = at else { return self.wrong(id, format!("no {target} to beam")) };
        let away = super::flags(self.world, id) & AWAY != 0;
        match super::number(self.world, id, "type").unwrap_or(0.) as i32 {
            2 => arriving::borg(self.world, at),
            3 => arriving::lights(self.world, id, arriving::STASIS),
            _ => arriving::transport(self.world, at, !away),
        }
    }

    /// The breakable thing whose target a gun is.
    fn owner(&self, id: usize) -> Option<usize> {
        let name = &self.world.ents[id].name;
        let owns = |e: &&crate::arena::script::world::Ent| e.class.eq_ignore_ascii_case(crate::games::ef1::fixtures::BREAKABLE) && e.target().eq_ignore_ascii_case(name);
        self.world.ents.iter().position(|e| !name.is_empty() && owns(&e))
    }

    pub(super) fn work_devices(&mut self) {
        let now = self.world.time;
        let mut all = std::mem::take(&mut self.level.kept.devices);
        for (&id, one) in all.iter_mut().filter(|(_, one)| one.on && one.next <= now) {
            if self.world.ents[id].removed {
                one.on = false;
            } else if self.world.ents[id].class.eq_ignore_ascii_case(TELEPORTER) {
                one.next = now + GLOWS;
                glow(self.world, id);
            } else {
                one.next = now + LOOKS;
                self.look_round(id, one);
            }
        }
        self.level.kept.devices = all;
    }

    fn look_round(&mut self, id: usize, one: &mut Device) {
        let owned = one.owner.is_some_and(|owner| {
            let e = &self.world.ents[owner];
            !e.removed && e.version != Version::Broken && e.durability.is_none_or(|left| left > 0.)
        });
        if !owned {
            one.on = false;
            return;
        }
        if self.world.time < one.ready {
            return;
        }
        let from = self.world.ents[id].origin;
        let Some(to) = self.aim(from) else { return };
        one.ready = self.world.time + gen_range(RESTS.0, RESTS.1);
        let hard = skill::of(self.world);
        let round = format!("{SHOOTER}/{hard}");
        self.world.rounds.entry(round.clone()).or_insert_with(|| Some(Round { speed: SPEED, direct: 3. + 2. * hard as f32, life: Some(10.), means: "stasis_attack".into(), look: SHOT, hit_sound: "sound/weapons/stasis_alien/hit_wall.wav".into(), ..Round::default() }));
        self.world.events.push(Event::Sound(FIRES.into(), from));
        arsenal::launch(self.world, self.assets, &round, from, (to - from).normalize_or_zero(), one.owner.unwrap_or(id));
    }

    /// Where the gun fires: at the player if it comes to that, and otherwise at the nearest it sees.
    fn aim(&self, from: Vec3) -> Option<Vec3> {
        let world = &*self.world;
        let mut best = None::<(f32, Vec3)>;
        for id in 0..world.ents.len() {
            let Some((low, high)) = seen_by(world, id) else { continue };
            if !(low.cmple(from + REACH).all() && high.cmpge(from - REACH).all()) {
                continue;
            }
            // Somewhere between its middle and its head.
            let middle = (low + high) * 0.5;
            let to = vec3(middle.x, middle.y, gen_range(low.z + figures::ABOVE_FEET, high.z));
            if !self.solid.is_none_or(|walls| walls.shot_sweep(from, to, Vec3::ZERO).fraction >= 1.) {
                continue;
            }
            if id == world.player && gen_range(0., 1.) < PLAYER_FIRST {
                return Some(to);
            }
            let far = from.distance(to);
            if best.is_none_or(|(least, _)| far < least) {
                best = Some((far, to));
            }
        }
        best.map(|(_, to)| to)
    }
}

/// The box of one the gun may fire at.
fn seen_by(world: &World, id: usize) -> Option<(Vec3, Vec3)> {
    let e = &world.ents[id];
    if id == world.player {
        let there = world.player_health > 0. && e.key(PLAYER_UNSEEN).is_none() && e.key(PLAYER_TEAM) != Some(SIDE);
        let game = crate::games::active();
        return there.then(|| (e.origin - vec3(game.half_width, game.half_width, 0.), e.origin + vec3(game.half_width, game.half_width, game.body)));
    }
    let state = &e.figure.as_ref()?.state;
    let hides = e.removed || e.hidden || state.team == SIDE || state.fight.as_ref().is_some_and(|f| f.unseen);
    figures::target(e).filter(|_| !hides)
}

/// A teleporter's light for a moment, and its sparks when the player is near.
fn glow(world: &mut World, id: usize) {
    let (now, at, plain) = (world.time, world.ents[id].origin, super::flags(world, id) & PLAIN != 0);
    let strength = 0.3 + 0.2 * (now * 5.).sin();
    let tint = if plain { [1., 1., 0.8, strength] } else { [0.5, 0.4, 1., strength] };
    // It lasts a little past the next, so that it doesn't flicker.
    world.fx.tubes.push(Tube { shader: "gfx/misc/psychic", at: at - Vec3::Z * 16., height: 42., radii: (36., 52.), tint, dies: now + GLOWS * 1.05 });
    let far = world.ents[world.player].origin.distance(at);
    if plain || far >= SPARKS {
        return;
    }
    let top = at + Vec3::Z * 80.;
    beaming::shaft(world, "gfx/misc/blueparticle", at, top, 1. + (1. - far / SPARKS) * 3., 0.12);
    for _ in 0..2 {
        let shader = if gen_range(0., 1.) < 0.5 { "gfx/misc/ltblueparticle" } else { "gfx/misc/purpleparticle" };
        let way = vec3(gen_range(-1., 1.), gen_range(-1., 1.), gen_range(-1., 1.)).normalize_or_zero() * (far * 0.25 + gen_range(0., 24.));
        // Drawn in to the middle.
        beaming::puff(world, (at + top) * 0.5 + way, beaming::Puff { shader, after: 0., life: 0.5, velocity: way * -2., accel: Vec3::ZERO, radius: gen_range(1., 3.), growth: 0., roll: 0. });
    }
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
