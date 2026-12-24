//! What shakes the player's view (`func_earthquake`, the `earthquake` command of scripts and
//! definitions) and what blasts do to those near them, both as gamex86.dll has them.
use super::world::World;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// How often the view jumps to a new angle: once per server frame (`0x1029537c`).
const STEP: f32 = 0.05;
/// A blast with no radius of its own reaches this much further than its damage (`0x10355000`).
const REACH: f32 = 60.;

/// One earthquake under way.
#[derive(Clone, Debug)]
pub struct Quake {
    /// The map's own (`func_earthquake`), which starts over when it's fired again.
    pub from: Option<usize>,
    pub at: Vec3,
    pub start: f32,
    pub duration: f32,
    pub magnitude: f32,
    /// How far it is felt, weakening on the way; 0: everywhere alike.
    pub distance: f32,
    /// It starts, or stops, at full strength (spawnflags 1 and 2).
    pub abrupt: (bool, bool),
}

impl Quake {
    /// Its strength for someone at `feet` (`0x101c98d8`, `0x101c99e8`): it grows over the first
    /// third of its time and dies away over the last.
    pub fn felt(&self, now: f32, feet: Vec3) -> f32 {
        let gone = now - self.start;
        if gone < 0. || gone >= self.duration {
            return 0.;
        }
        let ramp = self.duration * 0.33;
        let share = if gone < self.duration * 0.5 {
            if self.abrupt.0 { 1. } else { (gone / ramp).min(1.) }
        } else if self.abrupt.1 {
            1.
        } else {
            (1. - (gone - self.duration * 0.66) / ramp).clamp(0., 1.)
        };
        let near = if self.distance > 0. { (1. - self.at.distance(feet) / self.distance).max(0.) } else { 1. };
        self.magnitude * share * near
    }
}

/// The view's shaking: it goes from one random angle to the next.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shake {
    from: Vec3,
    to: Vec3,
    at: f32,
}

/// Harm a definition does around it (`doradiusdamage`), until the next time blasts are dealt with.
#[derive(Clone, Debug)]
pub struct Harm {
    pub at: Vec3,
    pub by: Option<usize>,
    pub damage: f32,
    pub radius: f32,
    pub means: String,
    /// The same all the way out to `radius` (`radiusattack`'s last word), and not for its maker.
    pub flat: bool,
}

/// How a crate or barrel goes up (`ExplodeObject`, gamex86.dll `0x101fa9ac`).
#[derive(Clone, Debug, PartialEq)]
pub struct Explosive {
    /// The effect it leaves in its place.
    pub effect: String,
    pub damage: f32,
    pub radius: f32,
}

/// The explosive a definition describes, and the health it has before it goes up.
pub(super) fn explosive_of(assets: &mut Assets, path: &str) -> Option<(Explosive, f32)> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    read_explosive(&crate::arena::actors::rig::sections(&text).server)
}
fn read_explosive(server: &[(String, Vec<String>)]) -> Option<(Explosive, f32)> {
    let words = |name: &str| server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(name)).map(|(_, a)| a.as_slice());
    words("classname")?.first().filter(|c| c.eq_ignore_ascii_case("explodeobject"))?;
    let number = |name: &str, i: usize| words(name).and_then(|a| a.get(i)).and_then(|a| a.parse::<f32>().ok());
    let explosive = Explosive {
        effect: super::fx::model_path(words("doexplosion")?.first()?),
        damage: number("dmg", 0).unwrap_or(120.),
        radius: number("doexplosion", 1).unwrap_or(0.),
    };
    Some((explosive, number("health", 0).unwrap_or(0.)))
}

/// How a shot kicks the player's view, from its weapon's `viewshake` or `advancedViewShake`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kick {
    /// Pitch, yaw and roll in degrees, picked at random between these.
    pub least: Vec3,
    pub most: Vec3,
    /// It takes the place of what is left of the last one, rather than adding to it.
    pub afresh: bool,
}

/// What is left of a kick after each server frame (`0x1034a378`), and what is too little to keep.
const SETTLE: f32 = 0.75;
const STILL: f32 = 0.1;
/// A view is kicked no further than this unless the weapon says (`maxViewShakeChange`).
pub const KICK_LIMIT: f32 = 10.;

impl Kick {
    /// `viewshake magnitude`: any way, rolling half as far again.
    pub fn plain(magnitude: f32) -> Self {
        let most = vec3(magnitude, magnitude, magnitude * 1.5);
        Self { least: -most, most, afresh: true }
    }
    /// `advancedViewShake "pitch yaw roll" "pitch yaw roll" seconds [override]`. The game keeps the
    /// seconds and never reads them.
    pub fn read(words: &[String]) -> Self {
        let corner = |i: usize| {
            let mut n = words.get(i).map_or("", String::as_str).trim_matches('"').split_whitespace().map(|n| n.parse::<f32>().unwrap_or(0.));
            let mut next = || n.next().unwrap_or(0.);
            vec3(next(), next(), next())
        };
        Self { least: corner(0), most: corner(1), afresh: words.get(3).is_some_and(|w| w != "0") }
    }
}

impl World {
    /// The player's shot kicks their view (`0x10349fa8`).
    pub(super) fn kick_view(&mut self, kick: Kick, limit: f32) {
        if kick == Kick::default() {
            return;
        }
        let pick = |a: f32, b: f32| a + (b - a) * macroquad::rand::gen_range(0f32, 1.);
        let new = vec3(pick(kick.least.x, kick.most.x), pick(kick.least.y, kick.most.y), pick(kick.least.z, kick.most.z));
        let left = if kick.afresh { Vec3::ZERO } else { self.kick };
        self.kick = (left + new).clamp(Vec3::splat(-limit), Vec3::splat(limit));
    }
    pub fn start_quake(&mut self, quake: Quake) {
        let now = self.time;
        self.quakes.retain(|q| now < q.start + q.duration && (q.from.is_none() || q.from != quake.from));
        // ARENAVM_TRACE_QUAKE: print each earthquake as it starts.
        if std::env::var_os("ARENAVM_TRACE_QUAKE").is_some() {
            let who = quake.from.map_or("an effect", |id| self.ents[id].name.as_str());
            println!("quake {now:.2} from {who} at {:.0} magnitude {} for {} within {}", quake.at, quake.magnitude, quake.duration, quake.distance);
        }
        if quake.duration > 0. {
            self.quakes.push(quake);
        }
    }
    /// The `earthquake` command: `magnitude duration [distance]`. One just like it still going on
    /// in the same spot is left to run instead (assumed): a phaser held on m1l1a's power coupling
    /// sets its explosion off with every hit, and twenty at once would throw the view about.
    pub(super) fn quake_at(&mut self, at: Vec3, magnitude: f32, duration: f32, distance: f32) {
        let now = self.time;
        if self.quakes.iter().any(|q| q.from.is_none() && q.at.distance(at) < 1. && q.magnitude == magnitude && now < q.start + q.duration) {
            return;
        }
        self.start_quake(Quake { from: None, at, start: self.time, duration, magnitude, distance, abrupt: (false, false) });
    }
    /// A `func_earthquake` is fired. Its strength is 0.8 and its time 1 s unless it says.
    pub(super) fn fire_quake(&mut self, id: usize) {
        let e = &self.ents[id];
        let number = |key: &str, unset: f32| e.key(key).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(unset);
        let flags = number("spawnflags", 0.) as u32;
        let quake = Quake {
            from: Some(id),
            at: e.origin,
            start: self.time,
            duration: number("duration", 1.),
            magnitude: number("magnitude", 0.8),
            distance: number("distance", 0.),
            abrupt: (flags & 1 != 0, flags & 2 != 0),
        };
        self.start_quake(quake);
    }
    /// How far the player's view is off just now, in degrees: pitch, yaw and roll. Everything felt
    /// adds up; roll goes half as far again as the others.
    pub fn view_shake(&mut self, feet: Vec3) -> Vec3 {
        let now = self.time;
        let since = now - self.shake.at;
        if !(0. ..STEP).contains(&since) {
            let felt = self.quakes.iter().map(|q| q.felt(now, feet)).sum::<f32>();
            let mut off = || macroquad::rand::gen_range(-1f32, 1.) * felt;
            let mut to = if felt > 0. { vec3(off() * 2., off() * 2., off() * 3.) } else { Vec3::ZERO };
            // A weapon's kick settles by the same steps. It throws the view up (assumed: which way is
            // up isn't settled by what was read, but only recoil makes sense of the numbers).
            self.kick *= SETTLE;
            if self.kick.abs().max_element() <= STILL {
                self.kick = Vec3::ZERO;
            }
            to += vec3(-self.kick.x, self.kick.y, self.kick.z);
            self.shake = Shake { from: self.shake.to, to, at: now };
            self.quakes.retain(|q| now < q.start + q.duration);
            return self.shake.from;
        }
        self.shake.from.lerp(self.shake.to, since / STEP)
    }

    /// A blast hurts everyone near it, and what breaks, less the further their middle is, down to nothing at
    /// `radius`; whoever caused it takes half. Walls keep it out. `spared` has had its share: what
    /// the projectile hit (gamex86.dll `0x10355000`; the points looked at are Quake's, assumed).
    pub fn blast(&mut self, solid: Option<&Solid>, at: Vec3, by: Option<usize>, spared: Option<usize>, damage: f32, radius: f32, means: &str) {
        self.blast_as(solid, Harm { at, by, damage, radius, means: means.into(), flat: false }, spared);
    }
    fn blast_as(&mut self, solid: Option<&Solid>, harm: Harm, spared: Option<usize>) {
        let Harm { at, by, damage, radius, means, flat } = harm;
        let radius = if radius > 0. { radius } else { damage + REACH };
        let mut struck = Vec::new();
        for (id, e) in self.ents.iter().enumerate() {
            if Some(id) == spared || e.removed || e.hidden {
                continue;
            }
            // Someone alive, or a thing that harm does something to.
            let living = id == self.player || e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.);
            let hull = if living { None } else { e.damage_bounds(self) };
            if !living && hull.is_none() {
                continue;
            }
            let middle = hull.map_or_else(|| self.middle_of(id), |(lo, hi)| (lo + hi) * 0.5);
            let mut share = damage * (1. - middle.distance(at) / radius);
            if flat && share > 0. {
                share = damage;
            }
            if Some(id) == by {
                share *= 0.5;
            }
            // A solid thing would be in its own way: the near side of its box will do.
            let clear = |s: &Solid| match hull {
                Some((lo, hi)) => {
                    let side = at.clamp(lo, hi);
                    at.distance(side) < 2. || s.shot_sweep(at, side - (side - at).normalize() * 2., Vec3::ZERO).fraction >= 1.
                }
                None => reaches(s, at, middle),
            };
            if share > 0. && solid.is_none_or(clear) {
                struck.push((id, share));
            }
        }
        for (id, share) in struck {
            self.hurt_at(id, share, by, &means, None);
        }
    }
    /// A crate or barrel goes up: it is gone, and from somewhere inside it comes the blast, which is
    /// the doing of whoever set it off. One with a `wait` shorter than its `duration` goes off
    /// several times in the original; no map places one, and it isn't done.
    pub(super) fn blow_up(&mut self, id: usize, explosive: &Explosive) {
        let e = &self.ents[id];
        let (lo, hi) = e.damage_bounds(self).unwrap_or((e.origin, e.origin));
        let within = |lo: f32, hi: f32| lo + (hi - lo) * macroquad::rand::gen_range(0f32, 1.);
        let at = vec3(within(lo.x, hi.x), within(lo.y, hi.y), within(lo.z, hi.z));
        self.bursts.push((explosive.effect.clone(), at));
        self.harms.push(Harm { at, by: e.activator, damage: explosive.damage, radius: explosive.radius, means: "explosion".into(), flat: false });
        self.ents[id].removed = true;
        self.collision_dirty = true;
    }
    pub(super) fn do_harms(&mut self, solid: Option<&Solid>) {
        for h in std::mem::take(&mut self.harms) {
            let spared = h.by.filter(|_| h.flat);
            self.blast_as(solid, h, spared);
        }
    }
}

/// Is there a clear way from a blast to someone's middle, or to a little to any side of it?
fn reaches(solid: &Solid, from: Vec3, middle: Vec3) -> bool {
    [(0., 0.), (15., 15.), (15., -15.), (-15., 15.), (-15., -15.)]
        .iter()
        .any(|(x, y)| solid.shot_sweep(from, middle + vec3(*x, *y, 0.), Vec3::ZERO).fraction >= 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quake(distance: f32) -> Quake {
        Quake { from: None, at: Vec3::ZERO, start: 10., duration: 3., magnitude: 2., distance, abrupt: (false, false) }
    }

    #[test]
    fn a_quake_grows_holds_and_dies_away() {
        let q = quake(0.);
        assert_eq!(q.felt(9.9, Vec3::ZERO), 0.);
        assert!((q.felt(10.495, Vec3::ZERO) - 1.).abs() < 0.01, "half way up");
        assert_eq!(q.felt(11.4, Vec3::splat(9000.)), 2., "with no distance it is felt everywhere");
        assert!((q.felt(12.475, Vec3::ZERO) - 1.).abs() < 0.02, "half way down");
        assert_eq!(q.felt(13., Vec3::ZERO), 0.);
        let sudden = Quake { abrupt: (true, true), ..q };
        assert_eq!((sudden.felt(10., Vec3::ZERO), sudden.felt(12.99, Vec3::ZERO)), (2., 2.));
    }

    #[test]
    fn a_quake_weakens_with_distance() {
        let q = quake(400.);
        assert_eq!(q.felt(11.4, vec3(100., 0., 0.)), 1.5);
        assert_eq!(q.felt(11.4, vec3(500., 0., 0.)), 0.);
    }

    #[test]
    fn the_view_shakes_and_comes_to_rest() {
        let mut world = World::default();
        world.time = 1.;
        world.quake_at(Vec3::ZERO, 1., 0.6, 0.);
        let mut most = 0f32;
        for i in 0..100 {
            world.time = 1. + i as f32 * 0.01;
            let off = world.view_shake(Vec3::ZERO);
            assert!(off.x.abs() <= 2. && off.y.abs() <= 2. && off.z.abs() <= 3.);
            most = most.max(off.length());
        }
        assert!(most > 0.1, "it shook");
        assert_eq!(world.view_shake(Vec3::ZERO), Vec3::ZERO);
        assert!(world.quakes.is_empty());
    }

    #[test]
    fn the_same_explosion_over_and_over_shakes_once_at_a_time() {
        let mut world = World::default();
        for i in 0..10 {
            world.time = i as f32 * 0.05;
            world.quake_at(Vec3::ONE, 2.75, 1.1, 800.);
        }
        assert_eq!(world.quakes.len(), 1);
        world.time = 1.2;
        world.quake_at(Vec3::ONE, 2.75, 1.1, 800.);
        world.quake_at(Vec3::ZERO, 2.75, 1.1, 800.);
        assert_eq!(world.quakes.len(), 2, "again once it is over, and elsewhere at any time");
    }

    #[test]
    fn shots_kick_the_view_up_to_a_limit_and_it_settles() {
        let words = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let rifle = Kick::read(&words(&["4 0 0", "4 0 0", "0.5"]));
        assert_eq!(rifle, Kick { least: vec3(4., 0., 0.), most: vec3(4., 0., 0.), afresh: false });
        assert!(Kick::read(&words(&["-0.5 -0.5 -0.5", "0.5 0.5 0.5", "0.5", "1"])).afresh);
        let mut world = World::default();
        world.time = 1.;
        for _ in 0..4 {
            world.kick_view(rifle, KICK_LIMIT);
        }
        assert_eq!(world.kick.x, KICK_LIMIT, "they add up, so far and no further");
        world.view_shake(Vec3::ZERO);
        world.time += 0.049;
        assert!(world.view_shake(Vec3::ZERO).x < -7., "up");
        for _ in 0..40 {
            world.time += 0.05;
            world.view_shake(Vec3::ZERO);
        }
        world.time += 0.05;
        assert_eq!(world.view_shake(Vec3::ZERO), Vec3::ZERO);
    }

    #[test]
    fn a_blast_hurts_by_distance_and_its_maker_half() {
        let mut world = World::default();
        world.ents.push(Default::default());
        world.ents[0].class = "player".into();
        world.player = 0;
        world.player_health = 100.;
        let middle = world.middle_of(0);
        world.blast(None, middle + Vec3::X * 50., None, None, 40., 100., "explosion");
        assert_eq!(world.player_health, 80.);
        world.blast(None, middle + Vec3::X * 50., Some(0), None, 40., 100., "explosion");
        assert_eq!(world.player_health, 70.);
        // With no radius it reaches its damage and 60 more.
        world.blast(None, middle + Vec3::X * 50., None, None, 40., 0., "explosion");
        assert_eq!(world.player_health, 50.);
        world.blast(None, middle, None, Some(0), 40., 100., "explosion");
        assert_eq!(world.player_health, 50., "what it hit has had its share");
        // A stomp does the same however near it is.
        world.harms.push(Harm { at: middle + Vec3::X * 90., by: None, damage: 20., radius: 100., means: "alien_melee".into(), flat: true });
        world.do_harms(None);
        assert_eq!(world.player_health, 30.);
    }
    #[test]
    fn a_shot_crate_goes_up_with_its_neighbour_and_whoever_stands_by() {
        let word = |c: &str, a: &[&str]| (c.to_owned(), a.iter().map(|w| w.to_string()).collect::<Vec<_>>());
        let server = [word("classname", &["ExplodeObject"]), word("doexplosion", &["fx/fx-crate.tik", "196"]), word("health", &["25"])];
        let (explosive, health) = read_explosive(&server).unwrap();
        assert_eq!((explosive.damage, explosive.radius, health), (120., 196., 25.));
        assert_eq!(explosive.effect, "models/fx/fx-crate.tik");
        assert!(read_explosive(&[word("classname", &["ScriptModel"]), word("doexplosion", &["fx/fx-crate.tik"])]).is_none());

        let mut world = World::default();
        world.ents.push(Default::default());
        world.ents[0].class = "player".into();
        world.player = 0;
        world.player_health = 100.;
        for x in [150., 250., 900.] {
            let mut e = crate::arena::script::world::Ent { durability: Some(health), explosive: Some(explosive.clone()), triggerable: true, ..Default::default() };
            e.origin = vec3(x, 0., 40.);
            e.start_origin = e.origin;
            world.ents.push(e);
        }
        world.hurt(1, 10., Some(0));
        assert!(!world.ents[1].removed);
        world.hurt(1, 20., Some(0));
        assert!(world.ents[1].removed && !world.ents[2].removed);
        world.do_harms(None);
        assert!(world.ents[2].removed, "its neighbour goes up next");
        assert!(!world.ents[3].removed, "the far one is out of reach");
        assert!(world.player_health < 100.);
        assert_eq!(world.bursts.len(), 2);
    }
}
