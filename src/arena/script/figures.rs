//! Characters made of rigid parts (`crate::parts`): legs, a torso and a head joined by tags, each
//! moved by the clips of a list. They stand on the floor, turn, walk to a place, are solid, and can
//! be hurt. Who they are, what they look like and what level scripts ask of them is the game's: it
//! gives an entity a `Figure`, and a `Body` to draw whenever the figure has none.
//!
//! A figure's entity stands `ABOVE_FEET` over its feet. The viewer draws the bodies
//! (`viewer::figures`), as this has no renderer.
use super::acting::pushing::crowds;
use super::world::{Ent, World};
use crate::collision::{Trace, World as Solid};
use crate::parts::{Assembly, Clip, Pose};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, rc::Rc};

/// How far an entity's place is over its feet.
pub const ABOVE_FEET: f32 = 24.;
/// A rise a walker goes up without stopping.
pub(super) const STEP: f32 = 18.;
/// How far down a floor is looked for.
const DEEPEST: f32 = 4096.;
/// How fast falling gets faster, in units a second each second.
const GRAVITY: f32 = 800.;
/// How near a walk ends to where it goes (assumed).
const THERE: f32 = 6.;
/// A walker something holds up for this many seconds is put where it was going next, so that the
/// scene waiting for it goes on (assumed).
const PATIENCE: f32 = 3.;
/// One going after somebody gives up sooner, and looks again later; and tries fewer points, as it
/// may look often (assumed).
const IMPATIENCE: f32 = 0.6;
/// How near its goal one in pursuit waits behind the others rather than squeeze past them.
const CROWD: f32 = 160.;
const TRIED_IN_PURSUIT: usize = 80;
/// Points one route tries before it is given up, how far apart two may be, and how many near ones
/// each looks at (assumed).
const TRIED: usize = 600;
const LEG: f32 = 640.;
const NEAR: usize = 16;

/// How long a clip a script asked for goes on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Hold {
    /// To its end; one that goes round, until something else is asked for.
    Whole,
    Forever,
    /// Until this time.
    Until(f32),
}
/// A clip asked for, and when it began.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playing {
    pub clip: String,
    pub start: f32,
    pub hold: Hold,
}
/// The clips it falls back on.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Manner {
    pub stand: String,
    pub walk: String,
    pub run: String,
    pub die: String,
    /// Down on its heels: going down, staying there, moving there, and getting up again.
    #[serde(default)]
    pub crouch: [String; 4],
}
/// The places a map has for finding a way, and which of them it joins, by their numbers.
pub type Ways = (Vec<Vec3>, Vec<(usize, usize)>);
/// Those of this map: a waypoint is joined to the ones it targets (both ways, which is assumed).
pub fn ways(world: &World) -> Ways {
    let points: Vec<&Ent> = world.ents.iter().filter(|e| e.class.starts_with("waypoint")).collect();
    let mut named = BTreeMap::<String, Vec<usize>>::new();
    for (at, point) in points.iter().enumerate().filter(|(_, p)| !p.name.is_empty()) {
        named.entry(point.name.to_ascii_lowercase()).or_default().push(at);
    }
    let mut links = Vec::new();
    for (at, point) in points.iter().enumerate() {
        for target in ["target", "target2", "target3", "target4"].iter().filter_map(|key| point.key(key)) {
            links.extend(named.get(&target.to_ascii_lowercase()).into_iter().flatten().map(|other| (at, *other)));
        }
    }
    (points.iter().map(|p| p.origin).collect(), links)
}
/// A walk under way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walk {
    pub goal: Vec3,
    /// Places the map has for finding a way, until the way is found.
    points: Vec<Vec3>,
    /// Which of them the map itself joins.
    #[serde(default)]
    links: Vec<(usize, usize)>,
    /// What is left of the way, once it is.
    route: Option<Vec<Vec3>>,
    held_up: f32,
    /// Its own idea, going after somebody, and whether it runs: no script waits for it.
    #[serde(default)]
    pub pursuit: Option<bool>,
}

/// What a character is and does, all of which a saved game keeps.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct State {
    /// Its name in the game's list of characters.
    pub kind: String,
    /// Its box: half its width, and its height from the feet up.
    pub half_width: f32,
    pub height: f32,
    pub health: f32,
    pub max_health: f32,
    pub dead: bool,
    /// Its side, and the side it is against, as the game names them.
    pub team: String,
    pub enemy_team: String,
    /// How large it is drawn.
    pub scale: f32,
    /// What hangs on it, by the game's names.
    pub worn: Vec<String>,
    pub manner: Manner,
    pub legs: Option<Playing>,
    pub torso: Option<Playing>,
    /// Whether it comes down to the floor.
    pub falls: bool,
    pub(crate) fall_speed: f32,
    /// It has found the floor it began on, to which it doesn't fall but is put.
    pub(crate) settled: bool,
    /// Where it is turning to and how fast, in degrees.
    pub turning: Option<f32>,
    pub yaw_speed: f32,
    pub walk_speed: f32,
    pub run_speed: f32,
    pub runs: bool,
    pub walk: Option<Walk>,
    /// What it has in its hand, by the game's name.
    #[serde(default)]
    pub holds: String,
    /// How it fights, for one that does.
    #[serde(default)]
    pub fight: Option<Box<super::fighters::Fight>>,
    /// Whom it goes with wherever they go, when it has nothing else to do.
    #[serde(default)]
    pub follows: Option<usize>,
    /// Who leads it, and whether it goes with them now, as its behaviour says.
    #[serde(default)]
    pub leader: Option<usize>,
    #[serde(default)]
    pub with_leader: bool,
    /// How far it lets the one it follows get, if somebody said.
    #[serde(default)]
    pub keeps: Option<f32>,
    /// It is taken away as soon as the player can't see it.
    #[serde(default)]
    pub leaves: bool,
    /// Where it keeps its face to for now, whatever way it goes.
    #[serde(default)]
    pub facing: Option<f32>,
    /// What its head is turned to.
    #[serde(default)]
    pub look: Option<usize>,
    /// How far its head turns: left, right, up and down, where its game says.
    #[serde(default)]
    pub neck: Option<[f32; 4]>,
    /// The yaw and pitch of its head against its body as they are now.
    #[serde(default)]
    pub head: Vec2,
    #[serde(default)]
    pub crouched: bool,
    /// How high it is while crouched.
    #[serde(default)]
    pub crouch_height: f32,
    /// How hard a script pushes it forwards, of 127; back when negative.
    #[serde(default)]
    pub drive: f32,
    /// Its eye gives off the beam its game has for that.
    #[serde(default)]
    pub beam: bool,
    /// How far up it holds its head while it looks at nothing, in degrees.
    #[serde(default)]
    pub tilt: f32,
    /// The legs' clips of leaning to a side, standing and crouched, and since when.
    #[serde(default)]
    pub leaning: Option<([String; 2], f32)>,
    /// What its face shows.
    #[serde(default)]
    pub face: super::faces::Face,
}
impl State {
    /// Go somewhere, by way of the map's points if it isn't straight ahead.
    pub fn go(&mut self, goal: Vec3, (points, links): Ways) {
        self.walk = Some(Walk { goal, points, links, route: None, held_up: 0., pursuit: None });
    }
    /// Whether it runs where it is going.
    fn running(&self) -> bool {
        self.walk.as_ref().and_then(|w| w.pursuit).unwrap_or(self.runs)
    }
    pub(super) fn moving(&self) -> bool {
        self.walk.as_ref().is_some_and(|w| w.route.is_some() && w.held_up == 0.) || self.walk.is_none() && self.drive != 0.
    }
    /// How high it stands as it is now.
    pub fn tall(&self) -> f32 {
        if self.crouched && self.crouch_height > 0. { self.crouch_height.min(self.height) } else { self.height }
    }
    /// Crouch it or let it up, going down or getting up as it does.
    pub fn crouch(&mut self, down: bool, now: f32) {
        if self.crouched == down || self.dead {
            return;
        }
        self.crouched = down;
        let clip = &self.manner.crouch[if down { 0 } else { 3 }];
        if !clip.is_empty() {
            let once = Playing { clip: clip.clone(), start: now, hold: Hold::Whole };
            (self.legs, self.torso) = (Some(once.clone()), Some(once));
        }
    }
    /// Lean it to a side, by these clips, or straighten it. One already leaning so goes on.
    pub fn lean(&mut self, clips: Option<[String; 2]>, now: f32) {
        if self.leaning.as_ref().map(|l| &l.0) != clips.as_ref() {
            self.leaning = clips.map(|clips| (clips, now));
        }
    }
    /// The clip of its legs that leans it, unless it does something else.
    fn leans(&self) -> Option<Playing> {
        let ([up, low], start) = self.leaning.as_ref().filter(|_| !self.dead && !self.moving())?;
        Some(Playing { clip: if self.crouched { low } else { up }.clone(), start: *start, hold: Hold::Forever })
    }
    pub fn half(&self) -> Vec3 {
        vec3(self.half_width, self.half_width, self.height * 0.5)
    }
}

/// What it is drawn with, made by the game.
pub struct Body {
    pub assembly: Assembly,
    /// Which of the parts the legs' clips move, and which the torso's.
    pub legs: Vec<usize>,
    pub torso: Vec<usize>,
    /// The part that looks round.
    pub head: Option<usize>,
    /// The parts with the looks of its face, plain first, of which one shows: see [`super::faces`].
    pub faces: Vec<Option<usize>>,
    /// The part that is in its hand.
    pub held: Option<usize>,
    pub clips: Rc<BTreeMap<String, Clip>>,
    /// This body and no other, so that the viewer sees when it is made anew.
    pub made: Rc<()>,
}
impl Body {
    /// How long a clip takes once through.
    pub(super) fn length(&self, clip: &str) -> Option<f32> {
        self.once_through(clip).filter(|_| !self.clips[clip].looping)
    }
    /// The same, of one that goes round too; none for a clip it doesn't have.
    pub fn once_through(&self, clip: &str) -> Option<f32> {
        self.clips.get(clip).map(|c| c.count as f32 / c.speed.max(0.1))
    }
}

pub struct Figure {
    pub state: State,
    /// None until the game has made it, and again whenever it must be made anew.
    pub body: Option<Body>,
}
impl Figure {
    pub fn new(state: State) -> Box<Self> {
        Box::new(Self { state, body: None })
    }
    /// The clip to show and how long it has gone on; without one asked for, what it is doing.
    fn showing(&self, asked: Option<&Playing>, now: f32, id: usize) -> (String, f32) {
        if let Some(playing) = asked {
            return (playing.clip.clone(), now - playing.start);
        }
        let manner = &self.state.manner;
        let mut clip = if !self.state.moving() { &manner.stand } else if self.state.running() { &manner.run } else { &manner.walk };
        let low = &manner.crouch[if self.state.moving() { 2 } else { 1 }];
        if self.state.crouched && !low.is_empty() {
            clip = low;
        }
        // Those that stand together don't all sway together.
        (clip.clone(), now + id as f32 * 0.37)
    }
    /// Put its parts in the poses of this moment.
    pub fn pose(&mut self, now: f32, id: usize) {
        let leans = self.state.leans();
        let (legs, torso) = (self.showing(self.state.legs.as_ref().or(leans.as_ref()), now, id), self.showing(self.state.torso.as_ref(), now, id));
        let Some(body) = &mut self.body else { return };
        for head in body.head.into_iter().chain(body.faces.iter().copied().flatten()) {
            if let Some(joint) = body.assembly.parts[head].joint.as_mut() {
                joint.turn = super::looking::turned(self.state.head);
            }
        }
        let look = self.state.face.shows(now, self.state.dead);
        // One without that look keeps its plain one.
        let shows = body.faces.get(look).copied().flatten().or(body.faces.first().copied().flatten());
        for face in body.faces.iter().copied().flatten() {
            body.assembly.parts[face].shown = Some(face) == shows;
        }
        for (parts, (clip, time)) in [(&body.legs, legs), (&body.torso, torso)] {
            let pose = body.clips.get(&clip).map_or(Pose::default(), |c| c.pose(time));
            for &part in parts {
                body.assembly.parts[part].pose = pose;
            }
        }
    }
    fn forget_what_is_over(&mut self, now: f32) {
        let body = self.body.as_ref();
        let over = |p: &Playing| match p.hold {
            Hold::Forever => false,
            Hold::Until(end) => now >= end,
            // A clip it doesn't have is over at once; what it has can't be told without a body.
            Hold::Whole => body.is_some_and(|b| !b.clips.contains_key(&p.clip) || b.length(&p.clip).is_some_and(|l| now - p.start >= l)),
        };
        for playing in [&mut self.state.legs, &mut self.state.torso] {
            if playing.as_ref().is_some_and(over) {
                *playing = None;
            }
        }
    }
}

/// Where the shots of what it holds come from.
pub(super) fn muzzle(e: &Ent, f: &Figure) -> Option<Vec3> {
    let body = f.body.as_ref()?;
    let held = body.held?;
    let place = body.assembly.places().get(held).copied().flatten()?;
    let part = &body.assembly.parts[held];
    let tip = part.model.tag("tag_flash", part.pose).map_or(place.translation, |t| place.point(t.translation * part.scale));
    Some(drawn_at(e, f) + e.rotation * tip)
}

/// The box round someone, for shots and for the player.
fn bounds(e: &Ent, f: &State) -> (Vec3, Vec3) {
    let low = e.origin - vec3(f.half_width, f.half_width, ABOVE_FEET);
    (low, low + vec3(f.half_width, f.half_width, f.tall() * 0.5) * 2.)
}
/// Where a living one can be hit.
pub fn target(e: &Ent) -> Option<(Vec3, Vec3)> {
    e.figure.as_ref().filter(|f| !f.state.dead).map(|f| bounds(e, &f.state))
}
/// The box that stops a player whose feet are at `feet`; none for one they are already in, so
/// that they can walk out of it.
pub fn blocks(e: &Ent, feet: Vec3) -> Option<(Vec3, Vec3)> {
    let (low, high) = target(e).filter(|_| e.solid && !e.hidden && !e.removed)?;
    let (reach, body) = (crate::games::active().half_width, crate::games::active().body);
    let outside = feet.x + reach <= low.x || feet.x - reach >= high.x || feet.y + reach <= low.y || feet.y - reach >= high.y || feet.z + body <= low.z || feet.z >= high.z;
    (outside && e.origin.distance(feet) < 256.).then_some((low, high))
}
/// Where it is drawn: made larger or smaller, it still has its feet on the floor.
pub fn drawn_at(e: &Ent, f: &Figure) -> Vec3 {
    e.origin + Vec3::Z * (ABOVE_FEET * (f.state.scale - 1.))
}
/// Whether someone else, or the player, is where a character of this size would come to stand.
pub fn taken(world: &World, at: Vec3, half_width: f32, height: f32) -> bool {
    let low = at - vec3(half_width, half_width, ABOVE_FEET);
    let high = low + vec3(half_width * 2., half_width * 2., height);
    let meets = |(l, h): (Vec3, Vec3)| l.cmplt(high).all() && low.cmplt(h).all();
    let player = &world.ents[world.player];
    let wide = vec2(1., 1.) * crate::games::active().half_width;
    meets((player.origin - wide.extend(0.), player.origin + wide.extend(crate::games::active().body)))
        || world.ents.iter().filter(|e| e.solid && !e.removed && !e.hidden).filter_map(target).any(meets)
}

/// Take health from one; at none it falls down and stays there.
pub fn hurt(world: &mut World, id: usize, amount: f32) {
    let now = world.time;
    let e = &mut world.ents[id];
    let Some(f) = e.figure.as_mut().filter(|f| !f.state.dead) else { return };
    f.state.health -= amount;
    if f.state.health <= 0. {
        f.state.dead = true;
        f.state.walk = None;
        f.state.turning = None;
        let fall = Playing { clip: f.state.manner.die.clone(), start: now, hold: Hold::Forever };
        (f.state.legs, f.state.torso) = (Some(fall.clone()), Some(fall));
        e.solid = false;
    }
}

/// Bring every one of them up to now. Called with the solid world letting characters through each
/// other.
pub fn tick(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let (now, player) = (world.time, world.ents[world.player].origin);
    // Those who go after somebody don't walk through each other.
    let pursuit = |e: &Ent| e.figure.as_ref().is_some_and(|f| f.state.walk.as_ref().is_some_and(|w| w.pursuit.is_some()));
    let standing = |(id, e): (usize, &Ent)| e.figure.as_ref().filter(|f| !f.state.dead && e.solid && !e.hidden && !e.removed).map(|f| (id, e.origin, f.state.half_width));
    let others: Vec<(usize, Vec3, f32)> = if world.ents.iter().any(pursuit) { world.ents.iter().enumerate().filter_map(standing).collect() } else { Vec::new() };
    for id in 0..world.ents.len() {
        let e = &mut world.ents[id];
        if e.removed {
            continue;
        }
        let Some(mut figure) = e.figure.take() else { continue };
        figure.forget_what_is_over(now);
        // A script that moves it has it whole.
        if e.motion.is_none() {
            let state = &mut figure.state;
            walk(e, state, solid, player, (id, &others), dt);
            super::driven::drive(e, state, solid, player, dt);
            turn(e, state, dt);
            if let Some(solid) = solid.filter(|_| state.falls || state.walk.is_some() || state.drive != 0.) {
                fall(e, state, solid, dt);
            }
        }
        e.figure = Some(figure);
    }
    super::unseen::tick(world, solid);
    super::looking::tick(world, dt);
    super::faces::tick(world);
}

fn turn(e: &mut Ent, state: &mut State, dt: f32) {
    let Some(wanted) = state.facing.filter(|_| !state.dead).or(state.turning) else { return };
    let yaw = e.rotation.to_euler(EulerRot::ZYX).0.to_degrees();
    let off = (wanted - yaw + 180.).rem_euclid(360.) - 180.;
    // The lists give the turn for each of the 20 steps a second the game takes (assumed).
    let most = state.yaw_speed * 20. * dt;
    if off.abs() <= most {
        state.turning = None;
    }
    e.rotation = Quat::from_rotation_z((yaw + off.clamp(-most, most)).to_radians());
}

/// Sweep its box, by the entity's place.
pub(super) fn sweep(solid: &Solid, state: &State, from: Vec3, to: Vec3, less: f32) -> Trace {
    let half = vec3(state.half_width, state.half_width, (state.tall() - less).max(2.) * 0.5);
    let middle = Vec3::Z * (half.z + less - ABOVE_FEET);
    solid.sweep(from + middle, to + middle, half)
}

fn fall(e: &mut Ent, state: &mut State, solid: &Solid, dt: f32) {
    let mut from = e.origin + Vec3::Z * STEP;
    let mut trace = sweep(solid, state, from, from - Vec3::Z * DEEPEST, 0.);
    if trace.start_solid {
        // No room to come from above: a low ceiling, or something it stands in.
        from = e.origin + Vec3::Z;
        trace = sweep(solid, state, from, from - Vec3::Z * DEEPEST, 0.);
    }
    if trace.start_solid || trace.fraction >= 1. {
        return;
    }
    let floor = from.z - DEEPEST * trace.fraction;
    let down = e.origin.z - floor;
    if !state.settled || down <= if state.fall_speed > 0. { 0. } else { STEP } {
        e.origin.z = floor;
        state.fall_speed = 0.;
        state.settled = true;
    } else {
        state.fall_speed += GRAVITY * dt;
        e.origin.z = (e.origin.z - state.fall_speed * dt).max(floor);
        if e.origin.z <= floor {
            state.fall_speed = 0.;
        }
    }
}

fn walk(e: &mut Ent, state: &mut State, solid: Option<&Solid>, player: Vec3, (me, others): (usize, &[(usize, Vec3, f32)]), dt: f32) {
    let Some(mut walk) = state.walk.take() else { return };
    if walk.route.is_none() {
        let route = way(solid, state, e.origin, walk.goal, (&walk.points, &walk.links), if walk.pursuit.is_some() { TRIED_IN_PURSUIT } else { TRIED });
        if route.is_none() && walk.pursuit.is_some() {
            return;
        }
        // Nowhere to go by: as if it were straight ahead, and `PATIENCE` does the rest.
        walk.route = Some(route.unwrap_or_else(|| vec![walk.goal]));
        (walk.points, walk.links) = Ways::default();
    }
    let route = walk.route.as_mut().expect("just made");
    let mut left = if walk.pursuit.unwrap_or(state.runs) { state.run_speed } else { state.walk_speed } * dt;
    while let Some(&next) = route.first() {
        let ahead = (next - e.origin).truncate();
        if ahead.length() <= if route.len() == 1 { THERE } else { state.half_width } {
            route.remove(0);
            continue;
        }
        if left <= 0. {
            break;
        }
        let step = ahead.clamp_length_max(left);
        left = 0.;
        state.turning = Some(ahead.y.atan2(ahead.x).to_degrees());
        let to = e.origin + step.extend(0.);
        // Held up by another away from the goal, it squeezes past (assumed): one may stand guard in a passage.
        let squeezes = e.origin.distance(walk.goal) > CROWD;
        // Only one nearer the goal holds it up, so that of two one always goes on.
        let before = |id: usize, at: Vec3| at.distance(walk.goal).total_cmp(&e.origin.distance(walk.goal)).then(id.cmp(&me)).is_lt();
        let full = walk.pursuit.is_some() && !(squeezes && walk.held_up >= IMPATIENCE) && others.iter().any(|&(id, at, half_width)| {
            let (off, room) = (|from: Vec3| (from - at).truncate().length(), state.half_width + half_width);
            // Once in another, away from the goal, it goes on through.
            let through = squeezes && off(e.origin) < room;
            id != me && !through && (to.z - at.z).abs() < state.height && off(to) < room && before(id, at)
        });
        let clear = !full && !(e.solid && crowds(e.origin, to, player)) && solid.is_none_or(|s| {
            let trace = sweep(s, state, e.origin, to, STEP);
            trace.start_solid || trace.fraction >= 1.
        });
        if clear {
            walk.held_up = 0.;
            e.origin = to;
        } else {
            walk.held_up += dt;
            if walk.pursuit.is_some() && walk.held_up >= IMPATIENCE && !(full && squeezes) {
                return;
            }
            if walk.held_up >= PATIENCE {
                walk.held_up = 0.;
                e.origin = next;
                route.remove(0);
            }
        }
    }
    if !route.is_empty() {
        state.walk = Some(walk);
    }
}

/// Whether one can walk straight from one place to another, with floor all the way.
pub(super) fn passes(solid: &Solid, state: &State, from: Vec3, to: Vec3) -> bool {
    let half = vec3(state.half_width, state.half_width, (state.height - STEP).max(2.) * 0.5);
    let middle = Vec3::Z * (half.z + STEP - ABOVE_FEET);
    let trace = solid.ledge_trace(from + middle, to + middle, half);
    !trace.start_solid && trace.fraction >= 1.
}

/// The way from one place to another past the map's points: the shortest found, straight on when
/// nothing is in between. Where the map joins two points it is taken at its word. Doors and other
/// things that move aren't counted as in the way.
fn way(solid: Option<&Solid>, state: &State, from: Vec3, to: Vec3, (points, links): (&[Vec3], &[(usize, usize)]), tried: usize) -> Option<Vec<Vec3>> {
    let clear = |a: Vec3, b: Vec3| solid.is_none_or(|s| passes(s, state, a, b));
    if clear(from, to) {
        return Some(vec![to]);
    }
    // The points, then the end; the start is no point's neighbour.
    let place = |i: usize| points.get(i).copied().unwrap_or(to);
    let mut best = BTreeMap::<usize, (f32, Option<usize>)>::new();
    let mut open: Vec<usize> = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    let look = |at: Vec3, along: f32, by: Option<usize>, open: &mut Vec<usize>, done: &std::collections::BTreeSet<usize>, best: &mut BTreeMap<usize, (f32, Option<usize>)>| {
        let mut near: Vec<(f32, usize)> = (0..=points.len()).filter(|i| !done.contains(i)).map(|i| (at.distance(place(i)), i)).filter(|n| n.0 < LEG).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let end = near.iter().position(|n| n.1 == points.len()).filter(|&at| at >= NEAR).map(|at| near[at]);
        near.truncate(NEAR);
        near.extend(end);
        for (far, i) in near {
            let length = along + far;
            if best.get(&i).is_none_or(|b| length < b.0) && clear(at, place(i)) {
                best.insert(i, (length, by));
                if !open.contains(&i) {
                    open.push(i);
                }
            }
        }
    };
    let joined = |at: usize| links.iter().filter_map(move |&(a, b)| (a == at).then_some(b).or((b == at).then_some(a)));
    look(from, 0., None, &mut open, &done, &mut best);
    while done.len() < tried {
        let guess = |i: &usize| best[i].0 + place(*i).distance(to);
        let at = (0..open.len()).min_by(|a, b| guess(&open[*a]).total_cmp(&guess(&open[*b])))?;
        let next = open.swap_remove(at);
        if next == points.len() {
            let mut route = vec![to];
            let mut back = best[&next].1;
            while let Some(i) = back {
                route.push(place(i));
                back = best[&i].1;
            }
            route.reverse();
            return Some(route);
        }
        done.insert(next);
        for other in joined(next).filter(|other| !done.contains(other)) {
            let length = best[&next].0 + place(next).distance(place(other));
            if best.get(&other).is_none_or(|b| length < b.0) {
                best.insert(other, (length, Some(next)));
                if !open.contains(&other) {
                    open.push(other);
                }
            }
        }
        look(place(next), best[&next].0, Some(next), &mut open, &done, &mut best);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bsp::Bsp;
    use crate::parts::{tests::small_md3, Model, Part, Skin};

    fn someone() -> State {
        let manner = Manner { stand: "STAND".into(), walk: "WALK".into(), run: "RUN".into(), die: "DIE".into(), crouch: Default::default() };
        State { half_width: 16., height: 56., health: 100., max_health: 100., scale: 1., falls: true, yaw_speed: 45., walk_speed: 100., run_speed: 300., manner, ..State::default() }
    }
    fn stage(at: Vec3, state: State) -> (World, usize) {
        let mut world = World::new(&Bsp::two_boxes());
        world.ents[0].origin = vec3(-400., -400., 0.);
        let id = world.add_named(Ent { origin: at, solid: true, figure: Some(Figure::new(state)), ..Ent::default() });
        (world, id)
    }
    fn go(world: &mut World, solid: &Solid, seconds: f32) {
        for _ in 0..(seconds * 20.).round() as usize {
            world.time += 0.05;
            tick(world, Some(solid), 0.05);
        }
    }
    fn state(world: &mut World, id: usize) -> &mut State {
        &mut world.ents[id].figure.as_mut().unwrap().state
    }

    /// TC-2 (R-EF-006.C2): they stand on the floor, unless they fly or there is none.
    #[test]
    fn a_character_stands_on_the_floor() {
        let solid = Solid::from_bsp(&Bsp::two_boxes()).unwrap();
        for (at, falls, z) in [(vec3(200., 200., 90.), true, 24.), (vec3(200., 200., 90.), false, 90.), (vec3(200., 200., 10.), true, 24.), (vec3(3000., 0., 90.), true, 90.)] {
            let (mut world, id) = stage(at, State { falls, ..someone() });
            go(&mut world, &solid, 0.05);
            assert!((world.ents[id].origin.z - z).abs() < 0.2, "from {at}: {}", world.ents[id].origin);
        }
    }

    /// TC-2 (C2): it turns the short way, no faster than it can, and walks to a place round what is
    /// in the way.
    #[test]
    fn a_character_turns_and_walks_there() {
        // The slab as part of the world: a wall that doesn't move.
        let mut walled = Bsp::two_boxes();
        walled.world_brushes = 0..2;
        let solid = Solid::from_bsp(&walled).unwrap();
        let (mut world, id) = stage(vec3(32., -100., 24.), someone());
        state(&mut world, id).turning = Some(-90.);
        go(&mut world, &solid, 0.05);
        assert!((world.ents[id].rotation * Vec3::X).y < -0.6 && state(&mut world, id).turning.is_some());
        let goal = vec3(32., 100., 24.);
        state(&mut world, id).go(goal, (vec![vec3(-60., -80., 24.), vec3(-60., 80., 24.), vec3(900., 0., 24.)], Vec::new()));
        go(&mut world, &solid, 1.);
        assert!(state(&mut world, id).moving() && world.ents[id].origin.x < -20., "{}", world.ents[id].origin);
        go(&mut world, &solid, 4.);
        assert!(state(&mut world, id).walk.is_none());
        assert!(world.ents[id].origin.distance(goal) < THERE + 1., "{}", world.ents[id].origin);
        // Nothing to go round by: it still gets there.
        state(&mut world, id).go(vec3(32., -100., 24.), Ways::default());
        go(&mut world, &solid, 9.);
        assert!(state(&mut world, id).walk.is_none() && world.ents[id].origin.y < -90.);
    }

    /// TC-2 (R-EF-008.C2): two points the map joins are a way, however far apart and whatever its
    /// own look finds in between.
    #[test]
    fn a_way_the_map_joins_is_taken() {
        let mut walled = Bsp::two_boxes();
        walled.world_brushes = 0..2;
        let solid = Solid::from_bsp(&walled).unwrap();
        let (from, to) = (vec3(32., -100., 24.), vec3(32., 1020., 24.));
        let points = [vec3(32., -90., 24.), vec3(32., 1000., 24.)];
        let route = |links: &[(usize, usize)]| way(Some(&solid), &someone(), from, to, (&points, links), TRIED);
        assert!(route(&[]).is_none());
        for links in [[(0, 1)], [(1, 0)]] {
            assert_eq!(route(&links), Some(vec![points[0], points[1], to]));
        }
    }

    /// TC-2 (C2): its clips are its list's: standing by itself, and what is asked for as long as that is held.
    #[test]
    fn clips_move_the_parts_that_wear_them() {
        let clip = |first, looping| Clip { first, count: 1, looping, speed: 1. };
        let part = || Part::new(Rc::new(Model::parse(&small_md3("tag_torso", "a/b"), "made up").unwrap()), Skin::default());
        let mut assembly = Assembly::single(part());
        assembly.attach(0, "tag_torso", part()).unwrap();
        let clips = Rc::new(BTreeMap::from([("STAND".to_owned(), clip(0, true)), ("WAVE".to_owned(), clip(1, false))]));
        let (mut world, id) = stage(vec3(200., 0., 24.), someone());
        world.ents[id].figure.as_mut().unwrap().body = Some(Body { assembly, legs: vec![0], torso: vec![1], head: None, faces: vec![], held: None, clips, made: Rc::default() });
        let solid = Solid::from_bsp(&Bsp::two_boxes()).unwrap();
        let shown = |world: &mut World| {
            let now = world.time;
            let f = world.ents[id].figure.as_mut().unwrap();
            f.pose(now, id);
            f.body.as_ref().unwrap().assembly.parts.iter().map(|p| p.pose.from).collect::<Vec<_>>()
        };
        for (hold, after) in [(Hold::Whole, [0, 0]), (Hold::Until(1.6), [0, 0]), (Hold::Forever, [0, 1])] {
            world.time = 0.;
            state(&mut world, id).torso = Some(Playing { clip: "WAVE".into(), start: 0., hold });
            go(&mut world, &solid, 0.5);
            assert_eq!(shown(&mut world), [0, 1], "{hold:?}");
            go(&mut world, &solid, 1.5);
            assert_eq!(shown(&mut world), after, "{hold:?}");
        }
    }

    /// TC-2 (C1): it stops the player and takes harm until it has no health left.
    #[test]
    fn a_character_is_solid_and_can_be_hurt() {
        let (mut world, id) = stage(vec3(200., 0., 24.), someone());
        let near = vec3(160., 0., 0.);
        assert_eq!(world.body_colliders(near).len(), 1);
        assert!(world.body_colliders(vec3(195., 0., 0.)).is_empty(), "nobody is held inside another");
        assert!(taken(&world, vec3(210., 10., 24.), 16., 56.) && !taken(&world, vec3(260., 0., 24.), 16., 56.));
        world.hurt_at(id, 60., Some(0), "phaser", None);
        assert_eq!(state(&mut world, id).health, 40.);
        assert_eq!(world.body_colliders(near).len(), 1);
        world.hurt_at(id, 60., Some(0), "phaser", None);
        assert!(state(&mut world, id).dead && world.body_colliders(near).is_empty());
        assert_eq!(state(&mut world, id).legs.as_ref().unwrap().clip, "DIE");
    }
}
