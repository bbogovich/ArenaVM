//! What goes by itself in a level besides its doors: stasis doors, platforms, trains, brushes that
//! bob, turn or swing, and timers. Each is an entity like any other, solid and drawn where it
//! stands, so that whoever is on it is carried and a script finds it; this moves it and keeps what
//! it is about. Once a script moves one, it is the script's.
//!
//! Read from the game's program without running it (efgamex86.dll: stasis doors `0x20070500`,
//! platforms `0x2006f390`, trains `0x2006f950`, timers `0x2007f910`, turning `0x2006faf0`, bobbing
//! `0x2006fc50`, swinging `0x2006fdc0`), and from its maps. What that left open is marked assumed.
use super::fixits::{self, Mends};
use super::fliers::{self, Flies};
use super::mines::{self, Mine};
use super::{facing, flags, named, number, Host, Scene};
use crate::arena::approach::Visitor;
use crate::arena::script::world::World;
use macroquad::prelude::{vec3, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// The classes that are done here.
pub(super) const CLASSES: [&str; 10] = [super::mines::CLASS, super::fixits::CLASS, super::fliers::CLASS, "func_stasis_door", "func_plat", "func_train", "func_timer", "func_bobbing", "func_rotating", "func_pendulum"];

/// How long a stasis door fades, coming and going, and how often an open one looks round.
const FADE: f32 = 1.;
const LOOKS: f32 = 2.;
/// It stays open for one this near its middle.
const NEAR: f32 = 128.;
/// How far out of its faces it notices one.
const NOTICES: f32 = 96.;
/// Doors notice nobody before this.
const WAKES: f32 = 0.5;
/// Its sound, as the first of these the game has.
const STASIS: [&str; 2] = ["sound/movers/doors/stasisdoor.wav", "sound/movers/doors/stasisdoor.mp3"];
/// The faintest that is still solid (`World::colliders`), and a little.
const FAINT: f32 = 0.06;
/// How long a platform waits at its top, whatever its `wait`, and before it sets off.
const RESTS: f32 = 1.;
const SETS_OFF: f32 = 0.05;
/// A train or a timer that starts by itself does so after this.
const STARTS: f32 = 0.1;
/// One step of the game's, which a timer's spread is kept short of (assumed).
const STEP: f32 = 0.1;
/// Corners passed in one tick, in case they all stand in one place.
const MOST_CORNERS: usize = 16;
/// What the game's gravity is without a setting.
const GRAVITY: f32 = 800.;

pub(super) type All = BTreeMap<usize, Going>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) enum Going {
    Gate(Gate),
    Lift(Lift),
    Train(Train),
    Timer(Timer),
    Bobs(Bobs),
    Turns { base: Vec3, speed: Vec3, clock: f32 },
    Swings { base: Vec3, angle: f32, often: f32, phase: f32, clock: f32 },
    Flies(Flies),
    Mends(Mends),
    Mine(Mine),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Is {
    Shut,
    Opening,
    Open,
    Closing,
}
/// A stasis door: a field that fades away for whoever comes, and never slides.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Gate {
    is: Is,
    /// When it is done with that, or an open one next looks round. None for one that waits, out
    /// of sight, for the one before it to be opened.
    due: Option<f32>,
    /// Where it notices one, and whether it does: one with a name does only once it was used.
    sensor: (Vec3, Vec3),
    notices: bool,
    /// The one that takes its place for good once it has opened.
    behind: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum At {
    Bottom,
    Rising,
    Top,
    Falling,
}
/// A platform. The map has it at its top; it waits at its bottom.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Lift {
    top: Vec3,
    height: f32,
    /// How far under its top it is.
    down: f32,
    at: At,
    /// Until it sets off.
    left: Option<f32>,
    speed: f32,
    harm: f32,
    /// Where standing sets it off; none for one with a name.
    sensor: Option<(Vec3, Vec3)>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Train {
    /// The corner it makes for; none once it has come to its last.
    to: Option<usize>,
    /// Its own speed, and the one it goes at now.
    own: f32,
    speed: f32,
    left: f32,
    /// It hasn't left its first corner.
    fresh: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Timer {
    /// When it next goes off; none for one that is off.
    next: Option<f32>,
    wait: f32,
    spread: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Bobs {
    middle: Vec3,
    by: Vec3,
    cycle: f32,
    phase: f32,
    /// How long it has gone, which stands while it does.
    clock: f32,
    going: bool,
    harm: f32,
}

/// A number the map gives, unless it gives none or nought.
fn some(world: &World, id: usize, key: &str) -> Option<f32> {
    number(world, id, key).filter(|n| *n != 0.)
}
/// The box round a brush with its origin at `at`: the engine holds a model's bounds a unit wider
/// each way than the map does.
fn around(world: &World, id: usize, at: Vec3) -> (Vec3, Vec3) {
    world.box_at(id, at).map_or((at, at), |(low, high)| (low - Vec3::ONE, high + Vec3::ONE))
}
pub(super) fn corner(world: &World, name: &str) -> Option<usize> {
    world.named(name).into_iter().find(|&id| world.ents[id].class.eq_ignore_ascii_case("path_corner"))
}

/// Everything of these kinds in the level, put where it starts.
pub(super) fn setup(world: &mut World) -> All {
    let mut all = All::new();
    for id in 0..world.ents.len() {
        if world.ents[id].removed {
            continue;
        }
        let (class, flags, origin) = (world.ents[id].class.to_ascii_lowercase(), flags(world, id), world.ents[id].origin);
        let unnamed = world.ents[id].name.is_empty();
        let harm = some(world, id, "dmg").unwrap_or(2.);
        let phase = number(world, id, "phase").unwrap_or(0.);
        let going = match class.as_str() {
            "func_stasis_door" => {
                let (mut low, mut high) = around(world, id, origin);
                let thin = (0..3).min_by(|&a, &b| (high - low)[a].total_cmp(&(high - low)[b])).unwrap_or(0);
                low[thin] -= NOTICES;
                high[thin] += NOTICES;
                let behind = named(world, id, "target2").and_then(|name| world.named(&name).into_iter().find(|&other| other != id && world.ents[other].class.eq_ignore_ascii_case(&class)));
                Going::Gate(Gate { is: Is::Shut, due: None, sensor: (low, high), notices: unnamed && flags & 128 == 0, behind })
            }
            "func_plat" => {
                let (low, high) = around(world, id, Vec3::ZERO);
                let height = some(world, id, "height").unwrap_or(high.z - low.z - number(world, id, "lip").unwrap_or(8.)).max(0.);
                let bottom = origin - Vec3::Z * height;
                let (mut from, mut to) = (low + bottom + vec3(33., 33., 0.), high + bottom + vec3(-33., -33., 8.));
                for axis in 0..2 {
                    if to[axis] <= from[axis] {
                        let middle = (low + high)[axis] * 0.5 + bottom[axis];
                        (from[axis], to[axis]) = (middle - 1., middle + 1.);
                    }
                }
                let speed = some(world, id, "speed").unwrap_or(200.).abs();
                world.ents[id].origin = bottom;
                Going::Lift(Lift { top: origin, height, down: height, at: At::Bottom, left: None, speed, harm, sensor: unnamed.then_some((from, to)) })
            }
            "func_train" => {
                let first = corner(world, &world.ents[id].target().to_owned());
                let Some(first) = first else { continue };
                world.ents[id].origin = world.ents[first].origin;
                if named(world, id, "noise").is_some() {
                    super::loop_sound(world, id, true);
                }
                let own = some(world, id, "speed").unwrap_or(100.);
                Going::Train(Train { to: Some(first), own, speed: own, left: STARTS, fresh: true })
            }
            "func_timer" => {
                let wait = number(world, id, "wait").unwrap_or(1.);
                let spread = number(world, id, "random").unwrap_or(1.);
                let spread = if spread >= wait { wait - STEP } else { spread };
                Going::Timer(Timer { next: (flags & 1 != 0).then_some(world.time + STARTS), wait, spread })
            }
            "func_bobbing" => {
                let height = number(world, id, "height").unwrap_or(32.);
                let by = if flags & 1 != 0 { Vec3::X } else if flags & 2 != 0 { Vec3::Y } else { Vec3::Z } * height;
                let (cycle, going) = (some(world, id, "speed").unwrap_or(4.).abs(), flags & 4 == 0);
                // One that waits does so the other side of its middle from where it would begin.
                let clock = if going { 0. } else { 2. * phase * cycle };
                let bobs = Bobs { middle: origin, by, cycle, phase, clock, going, harm };
                world.ents[id].origin = bobs.place();
                Going::Bobs(bobs)
            }
            "func_rotating" => {
                let speed = some(world, id, "speed").unwrap_or(100.);
                // Pitch, yaw and roll.
                let about = if flags & 4 != 0 { Vec3::Z } else if flags & 8 != 0 { Vec3::X } else { Vec3::Y };
                world.ents[id].turns_riders = true;
                Going::Turns { base: facing(world, id), speed: about * speed, clock: 0. }
            }
            "func_pendulum" => {
                let length = around(world, id, Vec3::ZERO).0.z.abs().max(8.);
                let often = (GRAVITY / (3. * length)).sqrt() / TAU;
                world.ents[id].turns_riders = true;
                Going::Swings { base: facing(world, id), angle: some(world, id, "speed").unwrap_or(30.), often, phase, clock: 0. }
            }
            fliers::CLASS => Going::Flies(Flies::begin(world, id)),
            fixits::CLASS => Going::Mends(Mends::begin(world, id)),
            mines::CLASS => Going::Mine(Mine::begin(world, id)),
            _ => continue,
        };
        all.insert(id, going);
    }
    // The one behind another isn't there until that has been opened. (The game puts it away half
    // a second into the level, before anyone can be there to see it.)
    let behind: Vec<usize> = all.values().filter_map(|g| if let Going::Gate(gate) = g { gate.behind } else { None }).collect();
    for id in behind {
        if let Some(Going::Gate(gate)) = all.get_mut(&id) {
            gate.is = Is::Open;
            world.ents[id].alpha = Some(0.);
        }
    }
    world.collision_dirty |= !all.is_empty();
    all
}

impl Bobs {
    fn place(&self) -> Vec3 {
        self.middle + self.by * ((self.clock / self.cycle - self.phase) * TAU).sin()
    }
}

/// Everyone alive who may be noticed, stood on or in the way.
fn bodies(world: &World) -> Vec<Visitor> {
    let mut all = world.visitors();
    if world.player_health > 0. {
        let (sizes, feet) = (crate::games::active(), world.ents[world.player].origin);
        let wide = vec3(sizes.half_width, sizes.half_width, 0.);
        all.push(Visitor { who: Some(world.player), low: feet - wide, high: feet + wide + Vec3::Z * sizes.body, origin: feet + Vec3::Z * super::ORIGIN_ABOVE_FEET, velocity: None });
    }
    all
}
fn meets(body: &Visitor, (low, high): (Vec3, Vec3)) -> bool {
    body.low.cmple(high).all() && body.high.cmpge(low).all()
}

/// Those a brush would come into, going from where it is to `to`. Whoever is on top goes with it.
fn in_the_way(world: &World, id: usize, to: Vec3, bodies: &[Visitor]) -> Vec<usize> {
    let from = world.ents[id].origin;
    let by = to - from;
    if by == Vec3::ZERO || (by.z > 0. && by.x == 0. && by.y == 0.) {
        return vec![];
    }
    let (Some(before), Some(after)) = (world.shape_at(id, from), world.shape_at(id, to)) else { return vec![] };
    let touched = |shape: &crate::collision::Collider, body: &Visitor, lower: f32| {
        let middle = (body.low + body.high) * 0.5 - Vec3::Z * lower;
        shape.touches(middle, middle, (body.high - body.low) * 0.5 - Vec3::ONE)
    };
    bodies.iter().filter(|b| touched(&after, b, 0.) && !touched(&before, b, 0.) && !touched(&before, b, 4.)).filter_map(|b| b.who).collect()
}

impl Scene<'_> {
    /// Move all of it on.
    pub(super) fn go_on(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.level.kept.going).unwrap_or_default();
        // A timer needs nobody, and most levels have nothing else or nothing at all.
        let bodies = if all.is_empty() { vec![] } else { bodies(self.world) };
        let mut opened = vec![];
        all.retain(|&id, going| {
            if self.world.ents.get(id).is_none_or(|e| e.removed) {
                self.world.loops.remove(&id);
                return false;
            }
            match going {
                Going::Gate(gate) => {
                    if self.gate(id, gate, &bodies) {
                        opened.push((gate.behind, gate.sensor));
                        return false;
                    }
                }
                Going::Lift(lift) => self.lift(id, lift, &bodies, dt),
                Going::Train(train) => self.train(id, train, &bodies, dt),
                Going::Timer(timer) => {
                    if timer.next.is_some_and(|at| at <= self.world.time) {
                        self.timer(id, timer);
                    }
                }
                Going::Bobs(bobs) if bobs.going => {
                    bobs.clock += dt;
                    let to = bobs.place();
                    // It stops for nobody (assumed).
                    for who in in_the_way(self.world, id, to, &bodies) {
                        self.world.hurt_at(who, bobs.harm, None, "crush", None);
                    }
                    self.stand(id, to, None);
                }
                Going::Bobs(_) => {}
                Going::Flies(flies) => {
                    self.swarm_hums(id, &fliers::SOUND);
                    flies.go(self.world, id, fliers::SPEED, dt);
                }
                Going::Mends(mends) => self.mend(id, mends, dt),
                Going::Mine(mine) => self.mine(id, mine, &bodies, dt),
                Going::Turns { base, speed, clock } => {
                    *clock += dt;
                    let at = self.world.ents[id].origin;
                    self.stand(id, at, Some(*base + *speed * *clock));
                }
                Going::Swings { base, angle, often, phase, clock } => {
                    *clock += dt;
                    let at = self.world.ents[id].origin;
                    let roll = *angle * ((*clock * *often - *phase) * TAU).sin();
                    self.stand(id, at, Some(*base + Vec3::Z * roll));
                }
            }
            true
        });
        for (behind, sensor) in opened {
            if let Some(Going::Gate(gate)) = behind.and_then(|id| all.get_mut(&id)) {
                (gate.sensor, gate.notices, gate.due) = (sensor, true, Some(self.world.time + LOOKS));
            }
        }
        self.level.kept.going = Some(all);
    }

    fn stand(&mut self, id: usize, at: Vec3, angles: Option<Vec3>) {
        if angles.is_some() || self.world.ents[id].origin != at {
            self.world.send(id, Some(at), angles, 0.);
        }
    }

    /// It was used. What its class says it does then; a train, and what turns or swings, nothing.
    pub(super) fn use_going(&mut self, id: usize) {
        let now = self.world.time;
        let Some(mut going) = self.level.kept.going.as_mut().and_then(|all| all.remove(&id)) else { return };
        match &mut going {
            Going::Gate(gate) => {
                gate.notices = true;
                if gate.is == Is::Shut {
                    self.open(id, gate);
                }
            }
            Going::Lift(lift) => match lift.at {
                At::Bottom => lift.left = lift.left.or(Some(SETS_OFF)),
                At::Top if flags(self.world, id) & 8 != 0 => lift.left = Some(SETS_OFF),
                At::Top => lift.left = Some(RESTS),
                At::Rising => lift.at = At::Falling,
                At::Falling => lift.at = At::Rising,
            },
            Going::Timer(timer) => match timer.next {
                Some(_) => timer.next = None,
                None => self.timer(id, timer),
            },
            // It keeps its place in its cycle.
            Going::Bobs(bobs) => bobs.going = !bobs.going,
            Going::Train(_) | Going::Turns { .. } | Going::Swings { .. } | Going::Flies(_) | Going::Mends(_) | Going::Mine(_) => {}
        }
        if self.trace {
            println!("going  {now:8.2} {} is used", self.called(id));
        }
        self.level.kept.going.get_or_insert_with(All::new).insert(id, going);
    }

    /// A script takes a brush somewhere: from then on it goes only as scripts say.
    pub(super) fn taken_over(&mut self, id: usize) {
        let Some(all) = &mut self.level.kept.going else { return };
        if all.get(&id).is_some_and(|g| !matches!(g, Going::Gate(_) | Going::Timer(_))) {
            all.remove(&id);
            self.world.loops.remove(&id);
        }
    }

    fn timer(&mut self, id: usize, timer: &mut Timer) {
        let spread = timer.spread * (self.random() * 2. - 1.);
        timer.next = Some(self.world.time + (timer.wait + spread).max(0.));
        self.world.fire_plainly(id);
    }

    fn open(&mut self, id: usize, gate: &mut Gate) {
        (gate.is, gate.due) = (Is::Opening, Some(self.world.time + FADE));
        self.hum(id);
    }
    fn hum(&mut self, id: usize) {
        let at = self.world.sounds_from(id);
        let sound = STASIS.into_iter().find(|path| self.assets.contains(path)).unwrap_or(STASIS[0]);
        self.world.say_sound(sound.into(), at, false);
        if self.trace {
            println!("going  {:8.2} {} fades", self.world.time, self.called(id));
        }
    }

    /// It starts by its sound set, and `halt` stops it.
    fn sets_off(&mut self, id: usize) {
        if let Some([start, moving, _]) = self.mover_waves(id).as_deref() {
            let at = self.world.sounds_from(id);
            self.world.say_sound(start.clone(), at, false);
            self.world.loops.insert(id, moving.clone());
        }
        if self.trace {
            println!("going  {:8.2} {} sets off from {}", self.world.time, self.called(id), self.world.ents[id].origin);
        }
    }
    /// A train stands, though what it sounds like all the time goes on.
    fn stands(&mut self, id: usize) {
        self.halt(id);
        if named(self.world, id, "noise").is_some() {
            super::loop_sound(self.world, id, true);
        }
        if self.trace {
            println!("going  {:8.2} {} stands at {}", self.world.time, self.called(id), self.world.ents[id].origin);
        }
    }

    /// Says when it has opened for good, and another is to take its place.
    fn gate(&mut self, id: usize, gate: &mut Gate, bodies: &[Visitor]) -> bool {
        let now = self.world.time;
        if gate.is == Is::Shut && gate.notices && now >= WAKES && bodies.iter().any(|b| meets(b, gate.sensor)) {
            self.open(id, gate);
        }
        if let Some(due) = gate.due.filter(|due| *due <= now) {
            match gate.is {
                Is::Shut => gate.due = None,
                Is::Opening => {
                    (gate.is, gate.due) = (Is::Open, Some(due + LOOKS));
                    if gate.behind.is_some() {
                        self.world.ents[id].removed = true;
                        self.world.collision_dirty = true;
                        // From now on it is the other's to say.
                        self.lets_through(id, false);
                        return true;
                    }
                }
                Is::Open => {
                    let middle = self.world.sounds_from(id);
                    if bodies.iter().any(|b| b.origin.distance(middle) < NEAR) {
                        gate.due = Some(now + LOOKS);
                    } else {
                        (gate.is, gate.due) = (Is::Closing, Some(now + FADE));
                        self.hum(id);
                    }
                }
                Is::Closing => (gate.is, gate.due) = (Is::Shut, None),
            }
        }
        // Solid from the moment it starts to come until it is all but gone.
        let left = gate.due.map_or(0., |due| ((due - now) / FADE).clamp(0., 1.));
        let alpha = match gate.is {
            Is::Shut => None,
            Is::Opening => Some(left.max(FAINT)),
            Is::Open => Some(0.),
            Is::Closing => Some((1. - left).max(FAINT)),
        };
        let was = self.world.ents[id].alpha;
        if was != alpha {
            self.world.ents[id].alpha = alpha;
            self.world.collision_dirty |= was.is_some_and(|a| a < 0.05) != alpha.is_some_and(|a| a < 0.05);
        }
        // Noise passes while it isn't shut, but not by one that waits behind another.
        self.lets_through(id, gate.is != Is::Shut && gate.due.is_some());
        false
    }

    fn lets_through(&mut self, id: usize, open: bool) {
        let mut areas = std::mem::take(&mut self.world.areas);
        areas.set_way(id, open, || around(self.world, id, self.world.ents[id].origin));
        self.world.areas = areas;
    }

    fn lift(&mut self, id: usize, lift: &mut Lift, bodies: &[Visitor], dt: f32) {
        if let Some(left) = &mut lift.left {
            *left -= dt;
        }
        let due = lift.left.is_some_and(|left| left <= 0.);
        match lift.at {
            At::Bottom => {
                if due {
                    (lift.at, lift.left) = (At::Rising, None);
                    self.world.fire_plainly(id);
                    self.sets_off(id);
                } else if let Some(by) = lift.sensor.filter(|_| lift.left.is_none()).and_then(|sensor| bodies.iter().find(|b| meets(b, sensor))).and_then(|b| b.who) {
                    self.world.set_off_by(id, by);
                }
            }
            At::Top => {
                let toggles = flags(self.world, id) & 8 != 0;
                let (low, high) = around(self.world, id, lift.top);
                if due {
                    (lift.at, lift.left) = (At::Falling, None);
                    self.sets_off(id);
                } else if !toggles && bodies.iter().any(|b| meets(b, (low - Vec3::ONE, high + Vec3::ONE))) {
                    lift.left = Some(RESTS);
                }
            }
            At::Rising | At::Falling => {
                let step = lift.speed * dt;
                let down = if lift.at == At::Rising { lift.down - step } else { lift.down + step }.clamp(0., lift.height);
                let to = lift.top - Vec3::Z * down;
                let caught = in_the_way(self.world, id, to, bodies);
                if !caught.is_empty() {
                    for who in caught {
                        self.world.hurt_at(who, lift.harm, None, "crush", None);
                    }
                    // Back from them, unless it is one that crushes.
                    if flags(self.world, id) & 4 == 0 {
                        lift.at = if lift.at == At::Rising { At::Falling } else { At::Rising };
                    }
                    return;
                }
                lift.down = down;
                self.stand(id, to, None);
                let arrived = if lift.at == At::Rising { (down == 0.).then_some((At::Top, "opentarget")) } else { (down == lift.height).then_some((At::Bottom, "closetarget")) };
                if let Some((at, key)) = arrived {
                    lift.at = at;
                    lift.left = (at == At::Top && flags(self.world, id) & 8 == 0).then_some(RESTS);
                    self.halt(id);
                    if let Some(name) = named(self.world, id, key) {
                        let by = self.world.ents[id].activator().or(Some(self.world.player));
                        self.world.fire_named(&name, by);
                    }
                }
            }
        }
    }

    fn train(&mut self, id: usize, train: &mut Train, bodies: &[Visitor], dt: f32) {
        let mut dt = dt;
        for _ in 0..MOST_CORNERS {
            let Some(to) = train.to else { return };
            if train.left > 0. {
                train.left -= dt;
                if train.left > 0. {
                    return;
                }
                dt = -train.left;
                train.left = 0.;
                if !train.fresh {
                    self.sets_off(id);
                }
            }
            let (from, there) = (self.world.ents[id].origin, self.world.ents[to].origin);
            let far = from.distance(there);
            let step = train.speed * dt;
            if step < far {
                let to = from + (there - from) * (step / far);
                // It waits for whoever is in the way, and does them no harm.
                if in_the_way(self.world, id, to, bodies).is_empty() {
                    self.stand(id, to, None);
                }
                return;
            }
            if !in_the_way(self.world, id, there, bodies).is_empty() {
                return;
            }
            self.stand(id, there, None);
            dt -= far / train.speed;
            let next = corner(self.world, &self.world.ents[to].target().to_owned());
            if next.is_none() {
                train.to = None;
                self.stands(id);
                return;
            }
            let target = self.world.ents[to].target().to_owned();
            self.world.fire_named(&target, Some(id));
            train.to = next;
            train.speed = some(self.world, to, "speed").unwrap_or(train.own).max(1.);
            train.left = number(self.world, to, "wait").unwrap_or(0.).max(0.);
            if train.left > 0. && !train.fresh {
                self.stands(id);
            } else if train.fresh && train.left <= 0. {
                self.sets_off(id);
            }
            train.fresh = false;
        }
    }
}
