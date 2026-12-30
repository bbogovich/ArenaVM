//! Brushes that break when set off (`Classes::breaking`): some go off, once or again and again over a
//! time, from anywhere in the box they filled, and some come off whole, fly, and go off against the
//! first wall. What each does is its game's to say (`Breaks`).
use super::fx::{self, debris::Debris};
use super::quake::Harm;
use super::world::World;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::{prelude::*, rand::gen_range};

/// How often a server frame comes round, which is as soon as anything happens again.
const FRAME: f32 = 0.05;
/// How far a flying piece reaches to each side for what it hits.
const REACH: Vec3 = Vec3::splat(16.);
/// Half of someone's box, round their middle (assumed).
const BODY: Vec3 = vec3(16., 16., 48.);
/// One that meets nothing is gone after this many seconds (assumed).
const LOST: f32 = 10.;
/// Rounding let through where a last firing falls just at the end.
const SLACK: f32 = 1e-3;

/// One explosion of several alike. A pair is a least and a most.
#[derive(Clone, Debug, PartialEq)]
pub struct Blast {
    pub effect: String,
    pub damage: f32,
    /// 0: as far as its harm says.
    pub radius: f32,
    pub size: (f32, f32),
}
/// What a brush does as it breaks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Breaks {
    /// Not there to be seen or run into until it breaks.
    pub unseen: bool,
    pub blast: Option<Blast>,
    pub debris: Option<Debris>,
    /// Seconds between one firing and the next, what part of that chance adds or takes away, and
    /// for how long it goes on.
    pub wait: f32,
    pub jitter: f32,
    pub lasts: f32,
    /// The earthquake that starts with it: how strong, for how long, how far.
    pub quake: Option<(f32, f32, f32)>,
    pub flight: Option<Flight>,
}
/// How a brush that comes off whole flies.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    /// The least one hit has to do to set it off; lesser ones do nothing.
    pub needs: f32,
    pub velocity: (Vec3, Vec3),
    /// Degrees a second about each axis.
    pub spin: (f32, f32),
    pub gravity: f32,
    /// What it does to whatever it touches, each server frame.
    pub harm: f32,
}

/// One that is going off.
#[derive(Clone, Debug)]
struct Firing {
    what: Breaks,
    bounds: (Vec3, Vec3),
    by: Option<usize>,
    start: f32,
    /// When it next fires, after its start.
    next: f32,
}
/// One in the air.
#[derive(Clone, Debug)]
struct Flying {
    id: usize,
    what: Breaks,
    by: Option<usize>,
    velocity: Vec3,
    start: f32,
    touched: f32,
}
/// All that is breaking just now. None of it is kept in a save: a brush is gone by then.
#[derive(Clone, Debug, Default)]
pub struct Breaking {
    firing: Vec<Firing>,
    flying: Vec<Flying>,
}

fn between((low, high): (f32, f32)) -> f32 {
    if high > low { gen_range(low, high) } else { low }
}
fn among((low, high): (Vec3, Vec3)) -> Vec3 {
    vec3(between((low.x, high.x)), between((low.y, high.y)), between((low.z, high.z)))
}

impl World {
    fn breaks(&self, id: usize) -> Option<Breaks> {
        let e = &self.ents[id];
        let breaks = self.rules.breaks.filter(|_| e.breaks_when_fired(self.rules.classes))?;
        Some(breaks(&e.keys, self.bounds_of(id).unwrap_or((e.origin, e.origin))))
    }
    /// A brush breaks: it is solid no more, and gone unless it flies.
    pub(super) fn break_apart(&mut self, id: usize) {
        let what = self.breaks(id).unwrap_or_default();
        let bounds = self.bounds_of(id).unwrap_or((self.ents[id].origin, self.ents[id].origin));
        // Whoever set it off, or set off what did.
        let by = self.ents[id].activator.or_else(|| self.firing.iter().rev().find_map(|&f| self.ents[f].activator));
        self.collision_dirty = true;
        if let Some((magnitude, duration, distance)) = what.quake {
            self.quake_at((bounds.0 + bounds.1) * 0.5, magnitude, duration, distance);
        }
        if let Some(flight) = &what.flight {
            let velocity = among(flight.velocity);
            let e = &mut self.ents[id];
            e.solid = false;
            e.triggerable = false;
            e.durability = None;
            e.spin = among((Vec3::splat(flight.spin.0), Vec3::splat(flight.spin.1)));
            self.breaking.flying.push(Flying { id, what: what.clone(), by, velocity, start: self.time, touched: self.time });
        } else {
            self.ents[id].removed = true;
        }
        self.breaking.firing.push(Firing { what, bounds, by, start: self.time, next: 0. });
    }
    /// Whether it has come off and is in the air.
    pub(super) fn is_flying_off(&self, id: usize) -> bool {
        self.breaking.flying.iter().any(|f| f.id == id)
    }
    /// Whether a hit is too weak to do anything to it.
    pub(super) fn shrugs_off(&self, id: usize, amount: f32) -> bool {
        self.breaks(id).and_then(|b| b.flight).is_some_and(|f| amount < f.needs)
    }
}

/// Everything due by now goes off: the bursts asked for, with where and how big.
fn fire(world: &mut World) -> Vec<(String, Vec3, f32)> {
    let mut bursts = Vec::new();
    let mut firing = std::mem::take(&mut world.breaking.firing);
    firing.retain_mut(|f| {
        while f.next <= world.time - f.start + SLACK {
            if f.next > f.what.lasts + SLACK {
                return false;
            }
            let at = among(f.bounds);
            if let Some(blast) = &f.what.blast {
                bursts.push((blast.effect.clone(), at, between(blast.size)));
                if blast.damage > 0. {
                    world.harms.push(Harm { at, by: f.by, damage: blast.damage, radius: blast.radius, means: "explosion".into(), flat: false });
                }
            }
            world.debris.extend(f.what.debris.clone().map(|d| Debris { first: Some(at), ..d }));
            f.next += (f.what.wait * (1. + f.what.jitter * gen_range(-1f32, 1.))).max(FRAME);
        }
        true
    });
    world.breaking.firing.extend(firing);
    bursts
}

/// Those in the air move, hurt what they touch, and go off against the world.
fn fly(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let now = world.time;
    let mut hits = Vec::new();
    let mut flying = std::mem::take(&mut world.breaking.flying);
    flying.retain_mut(|f| {
        let Some(flight) = f.what.flight.clone() else { return false };
        if world.ents[f.id].removed {
            return false;
        }
        f.velocity.z -= flight.gravity * dt;
        let from = world.ents[f.id].origin;
        let mut to = from + f.velocity * dt;
        // Its middle is what meets a wall; one still in the wall it was part of gets out first (assumed).
        let trace = solid.map(|s| s.sweep(from, to, Vec3::ZERO)).filter(|t| !t.start_solid && t.fraction < 1.);
        if let Some(t) = &trace {
            to = from.lerp(to, t.fraction);
        }
        world.ents[f.id].origin = to;
        if now - f.touched >= FRAME - SLACK {
            f.touched = now;
            hits.extend(touched(world, f.id, to).into_iter().map(|id| (id, flight.harm)));
        }
        if trace.is_none() && now - f.start < LOST {
            return true;
        }
        if trace.is_some() {
            let bounds = world.bounds_of(f.id).unwrap_or((to, to));
            // Its box may reach into the wall it met; what goes off does so in front of it.
            let what = Breaks { lasts: 0., flight: None, quake: None, ..f.what.clone() };
            let at = among(bounds);
            let at = solid.map_or(at, |s| to.lerp(at, (s.sweep(to, at, Vec3::ZERO).fraction - 0.05).max(0.)));
            world.breaking.firing.push(Firing { what, bounds: (at, at), by: f.by, start: now, next: 0. });
        }
        world.ents[f.id].removed = true;
        false
    });
    world.breaking.flying.extend(flying);
    for (id, amount) in hits {
        world.hurt_at(id, amount, None, "explosion", None);
    }
}

/// Everyone and everything hurtable a flying piece is touching.
fn touched(world: &World, flying: usize, at: Vec3) -> Vec<usize> {
    let (low, high) = (at - REACH, at + REACH);
    let meets = |id: usize| {
        let e = &world.ents[id];
        if id == flying || e.removed || e.hidden {
            return false;
        }
        let living = id == world.player || e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.);
        let hull = if living {
            let middle = world.middle_of(id);
            Some((middle - BODY, middle + BODY))
        } else {
            e.damage_bounds(world)
        };
        hull.is_some_and(|(lo, hi)| lo.cmple(high).all() && hi.cmpge(low).all())
    };
    (0..world.ents.len()).filter(|&id| meets(id)).collect()
}

/// Whatever is breaking goes on doing so.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, dt: f32) {
    fly(world, solid, dt);
    for (effect, at, size) in fire(world) {
        fx::burst_sized(world, assets, &effect, at, Vec3::Z, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bsp::Bsp, games::{Classes, Rules}};
    use std::collections::BTreeMap;

    static CLASSES: Classes = Classes { breaking: &["func_explodeobject", "func_explodingwall"], ..Classes::NONE };
    static RULES: Rules = Rules { classes: &CLASSES, breaks: Some(as_told), ..Rules::NONE };

    /// Five explosions with their pieces in a second, or a wall thrown one way, with what the
    /// brush's keys change of that.
    fn as_told(keys: &BTreeMap<String, String>, _: (Vec3, Vec3)) -> Breaks {
        let number = |name: &str, or: f32| keys.get(name).map_or(or, |v| v.parse().unwrap());
        let blast = Blast { effect: keys.get("doexplosion").map_or("bang.tik", |e| e).into(), damage: number("dmg", 120.), radius: 0., size: (1., 1.) };
        if let Some(way) = keys.get("base_velocity") {
            let way = crate::bsp::vector(way).unwrap();
            let flight = Flight { needs: 60., velocity: (way - 140., way + 140.), spin: (0., 600.), gravity: 800., harm: 10. };
            return Breaks { blast: Some(blast), flight: Some(flight), ..Default::default() };
        }
        let piece = Debris { models: vec!["a.tik".into()], count: 2, ..Default::default() };
        Breaks {
            blast: (!keys.contains_key("quiet")).then_some(blast),
            debris: Some(piece),
            wait: 0.25,
            lasts: number("duration", 1.),
            quake: keys.contains_key("shakes").then_some((1., 1., 500.)),
            ..Default::default()
        }
    }
    /// A world with one brush, 64 by 64 by 96 round (1032, 0, 48), named `it`.
    fn broken(pairs: &[(&str, &str)]) -> (World, usize) {
        let mut map = Bsp::two_boxes();
        let keys = [("targetname", "it"), ("model", "*1"), ("origin", "1000 0 0")].iter().chain(pairs);
        map.entities = vec![keys.map(|(k, v)| (k.to_string(), v.to_string())).collect()];
        map.place_by_format(b"EF2!");
        let w = World::new_by(&map, &RULES);
        let id = w.all_named("it")[0];
        (w, id)
    }
    /// What bursts, and when, over some seconds of small steps.
    fn over(w: &mut World, seconds: f32) -> Vec<(f32, Vec3)> {
        let start = w.time;
        let mut seen = Vec::new();
        for i in 0..=(seconds * 100.) as usize {
            w.time = start + i as f32 * 0.01;
            seen.extend(fire(w).into_iter().map(|(_, at, _)| (w.time - start, at)));
        }
        seen
    }

    /// Issue #110: explosions every `wait` seconds until `duration` is over, each from
    /// somewhere in the box, each with its harm and its pieces.
    #[test]
    fn a_brush_goes_off_again_until_its_time_is_over() {
        let (mut w, it) = broken(&[("classname", "func_explodeobject"), ("dmg", "150")]);
        w.ents[it].activator = Some(w.player);
        w.fire(it);
        assert!(w.ents[it].removed && w.collision_dirty);
        let seen = over(&mut w, 3.);
        assert_eq!(seen.len(), 5, "{seen:?}");
        for (i, (when, at)) in seen.iter().enumerate() {
            assert!((when - i as f32 * 0.25).abs() < 0.02, "{when}");
            assert!((*at - vec3(1032., 0., 48.)).abs().cmple(vec3(32.1, 32.1, 48.1)).all(), "{at}");
        }
        assert_ne!(seen[0].1, seen[1].1);
        assert_eq!((w.harms.len(), w.debris.len()), (5, 5));
        assert!(w.harms.iter().zip(&seen).all(|(h, s)| h.at == s.1 && h.damage == 150. && h.by == Some(w.player)));
        assert!(w.debris.iter().zip(&seen).all(|(d, s)| d.first == Some(s.1)));
    }
    /// Issue #95: the map gives a brush's bounds where it is drawn, its origin already in them; and
    /// a script may have taken it elsewhere since.
    #[test]
    fn a_brush_breaks_where_it_is() {
        let (mut w, it) = broken(&[("classname", "func_explodeobject")]);
        w.ents[it].origin.y += 200.;
        w.fire(it);
        assert!((over(&mut w, 0.)[0].1 - vec3(1032., 200., 48.)).abs().cmple(vec3(32.1, 32.1, 48.1)).all());
    }
    #[test]
    fn a_script_gives_a_brush_another_explosion() {
        use crate::arena::script::{commands::Binding, lang::Value, vm::Host};
        let mut assets = Assets::fixture();
        let (mut w, it) = broken(&[("classname", "func_explodeobject"), ("doexplosion", "small.tik")]);
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(it), "doexplosion", &[Value::Str("large.tik".into())]);
        w.fire(it);
        assert_eq!(fire(&mut w)[0].0, "large.tik");
    }
    #[test]
    fn a_brush_told_to_does_no_harm_or_makes_no_explosion() {
        let (mut w, it) = broken(&[("classname", "func_explodeobject"), ("dmg", "0"), ("duration", "0")]);
        w.fire(it);
        assert_eq!((over(&mut w, 1.).len(), w.harms.len()), (1, 0));
        let (mut w, it) = broken(&[("classname", "func_explodeobject"), ("quiet", "1")]);
        w.fire(it);
        assert_eq!((over(&mut w, 1.).len(), w.harms.len(), w.debris.len()), (0, 0, 5));
    }
    #[test]
    fn a_brush_shakes_the_view_once_if_its_map_asks() {
        let (mut w, it) = broken(&[("classname", "func_explodeobject"), ("shakes", "1")]);
        w.fire(it);
        over(&mut w, 1.5);
        assert_eq!(w.quakes.iter().map(|q| (q.magnitude, q.duration, q.distance)).collect::<Vec<_>>(), [(1., 1., 500.)]);
    }
    /// One hit of its health, not several lesser ones, sends a wall flying.
    #[test]
    fn an_exploding_wall_flies_until_it_meets_the_world() {
        let (mut w, it) = broken(&[("classname", "func_explodingwall"), ("base_velocity", "-400 0 0")]);
        w.ents[it].durability = Some(60.);
        for _ in 0..3 {
            w.hurt_at(it, 59., None, "", None);
        }
        assert!(w.ents[it].solid && !w.is_flying_off(it));
        w.hurt_at(it, 60., None, "", None);
        assert!(w.is_flying_off(it) && !w.ents[it].solid && !w.ents[it].removed && w.ents[it].spin != Vec3::ZERO);
        assert_eq!(over(&mut w, 0.2).len(), 1);
        let wall = Solid::fixture(&[(vec3(700., -2000., -2000.), vec3(720., 2000., 2000.))]);
        let player = w.player;
        w.ents[player].origin = w.ents[it].origin - Vec3::Z * 48.;
        assert_eq!(touched(&w, it, w.ents[it].origin), [player]);
        let start = w.time;
        while !w.ents[it].removed && w.time < start + 5. {
            w.time += 0.02;
            fly(&mut w, Some(&wall), 0.02);
        }
        let end = w.ents[it].origin;
        assert!((end.x - 720.).abs() < 2. && end.z < 0., "{end}");
        let seen = over(&mut w, 0.5);
        assert_eq!(seen.len(), 1);
        assert!(seen[0].1.x >= 720., "in front of the wall: {seen:?}");
        assert!(!w.is_flying_off(it));
    }
}
