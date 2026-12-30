//! `ARENAVM_DRIVE`: steps that play a level through the real game loop with no hands on the
//! controls. Each step is a player's action (walk to a point, press Use, crouch, jump, fire), so
//! the level's triggers, doors, lifts and puzzles answer as they would to a player. Steps run in
//! order, separated by `;` or new lines; `@file` reads them from a file. `#` starts a comment,
//! unless a number follows it.
//!
//! | Step | Does |
//! |---|---|
//! | `go x y [z] [jump\|crouch] [scene]` | Walk to the point (within 20 units), facing it (and up or down to z), going round the frame of a doorway it is caught on, crouching, jumping or crouch-jumping past what else holds it up (and content to stand beside a point too near a wall for the body), and with `ARENAVM_AIM` shooting an enemy who does; gives up after 30 s of free play. With `scene`, also done when a scene takes hold of the player on the way, so a `skip` can follow, or the level changes, or a teleporter on the way puts the player elsewhere |
//! | `face x y z` | Turn to look at the point |
//! | `aim name` | Turn to look at the centre of the entity with that targetname (the box a shot can hit, its model, or a character's chest), and keep the view on it through the steps after until one turns the view |
//! | `climb x y z` | Push towards x y looking up (or down) until the feet are at height z: ladders |
//! | `tp x y z` | Put the player there |
//! | `use` | Press Use once |
//! | `hold s` | Hold Use for s seconds |
//! | `crouch s` | Hold crouch for s seconds |
//! | `jump` | Press jump once |
//! | `leap x y [fire]` | Once on the ground, jump, and steer in the air to come down on the point, holding fire meanwhile if asked (at most 30 s). For low gravity, where a jump goes far |
//! | `fire s [2] [crouch] [at x y z]` | Hold fire (or the alternate fire) for s seconds, crouching if asked, at that point if one is given, whoever else is near |
//! | `shoot name… [and other…] [s]` | Follow whichever of the things of those names shows with the view, and fire while the shot would land on it, until all are destroyed or gone (at most s seconds, 60 by default). Those after `and` are shot when none of the first can be hit, and needn't fall; `shots` there means projectiles in the air |
//! | `fell name… [s]` | Hold fire with the game's own aim until all of those names are dead or gone, and not a moment longer (at most s seconds, 60 by default) |
//! | `dodge [r]` | From here on, while a `fell`, `fire`, `fight` or `shoot` stands and shoots, step out of the way of shots about to hit, out from under shells, and back from an enemy near enough to strike, up to r units (64) from where the step began and never over an edge; `dodge 0` ends it |
//! | `wary [r]` | From here on, stop on a `go` or in a `wait` to draw a gun, shoot and dodge while a live enemy within r units (1500) has a clear line to the player; one that takes no harm in 8 s is let be. Hurt or short of ammunition, the player also steps over to a console within 320 units and back. A `hold` it stops only for one within 200 units, and begins again after. Not on a ladder or in a jump, nor between a `use` or `hold` and the end of the next `go`. `wary 0` ends it |
//! | `weapon n` | Change to the nth weapon carried, counting from 1. One that runs dry while firing is changed for the next that can fire |
//! | `wait s` | Do nothing for s seconds |
//! | `off name` | Wait until the trigger of that name is next turned off (a flame jet's harm, a steam vent's; at most 30 s) |
//! | `until name x y z [r]` | Wait until something of that name next comes within r (16) units of the point: a lift or a pod on its round, or a light that comes on, as a hidden thing isn't there (at most 60 s). One without a name goes by its brush model, `*12`, or by its number among the entities of the map, `#12`; this holds for `shoot`, `fell` and `fight` too |
//! | `fight name x y z [r]` | Hold fire until the thing of that name is there, as `until` but satisfied at once if it already is (a door the last enemy's death opens; at most 120 s) |
//! | `take class` | Walk to the nearest thing of that class, wherever it lies, and be done once it is gone: a weapon someone dropped. Waits for one to be there (at most 60 s of free play in all) |
//! | `loop`, `again objective` | Repeat the steps between the two until the objective of that name is done (at most 40 rounds) |
//! | `skip` | Skip the scene, as Esc does, once there is one that can be skipped: its script has given a `skipthread`, or its game runs scenes fast (waits up to 60 s) |
//! | `free [s]` | Wait until no scene holds the player (at most s seconds, 240 by default) |
//! | `level name` | Wait until that level has loaded (at most 300 s). Reached early, the steps before it are passed over |
//! | `report [n]` | Print the debug dump's first n lines (12) |
//! | `press name` | Work that button on the screen in front, as a click would |
//! | `thread name` | Start that script thread, to see what a level does without playing up to it |
//! | `save name` | Save the game under that name, to start a later run from (`ARENAVM_LOAD`) |
use crate::arena::script::arms::Refill;
use crate::collision::player_slice;
use macroquad::math::{vec2, Vec2, Vec3};
use std::collections::BTreeMap;

enum Step {
    Loop,
    Again(String),
    Go(Vec2, Option<f32>, Gait, bool),
    /// Of this class; `was_on` once one has been seen.
    Take(String),
    Face(Vec3),
    Aim(String),
    Climb(Vec3),
    Teleport(Vec3),
    Use,
    Hold(f32),
    Crouch(f32),
    Jump,
    Leap(Vec2, bool),
    Shoot(Vec<String>, f32),
    Fell(Vec<String>, f32),
    /// For so long, with which fire, crouching, at nothing in particular, at this point.
    Fire(f32, u8, bool, bool, Option<Vec3>),
    Dodge(f32),
    Wary(f32),
    Weapon(usize),
    Wait(f32),
    Off(String),
    Until(String, Vec3, f32),
    Fight(String, Vec3, f32),
    Free(f32),
    Skip,
    Level(String),
    Report(usize),
    Save(String),
    Press(String),
    Thread(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Gait {
    Walk,
    Jump,
    Crouch,
}

/// What the drive asks of the controls this frame.
#[derive(Default)]
pub struct Controls {
    /// Direction to walk, in the world's x and y.
    pub wish: Vec2,
    /// Yaw and pitch to look along, in radians.
    pub face: Option<(f32, f32)>,
    pub teleport: Option<Vec3>,
    pub jump: bool,
    pub crouch: bool,
    pub use_pressed: bool,
    pub use_held: bool,
    /// 0 for the fire, 1 for the alternate fire.
    pub fire: Option<u8>,
    /// Fire whatever is in the sights: a weak door is no target to `ARENAVM_AIM`.
    pub fire_blind: bool,
    /// The view is the step's: `ARENAVM_AIM` mustn't turn it to something nearer.
    pub holds_view: bool,
    pub weapon: Option<usize>,
    /// Skip the scene running.
    pub skip: bool,
    /// Save the game under this name.
    pub save: Option<String>,
    /// Work this button on the screen in front.
    pub press: Option<String>,
    /// Start this script thread.
    pub thread: Option<String>,
}

/// What the drive needs to know of the game this frame.
pub struct Seen<'a> {
    pub map: &'a str,
    pub eye: Vec3,
    pub feet: Option<Vec3>,
    pub grounded: bool,
    /// How fast the player moves over the ground.
    pub speed: Vec2,
    pub frozen: bool,
    pub world: &'a crate::arena::script::world::World,
    pub solid: Option<&'a crate::collision::World>,
}

pub struct Drive {
    steps: Vec<(String, Step)>,
    at: usize,
    /// Seconds in the current step, and of them the ones the player was free to move.
    elapsed: f32,
    free: f32,
    started: bool,
    /// The trigger an `off` waits for has been seen on; what an `until` waits for, away; whoever
    /// makes a `leap`, off the ground.
    was_on: bool,
    /// Rounds of the `loop` under way.
    rounds: u32,
    /// The level the step under way began in.
    began_in: String,
    /// Getting past what holds the player up in a `go`.
    stuck_from: Vec3,
    stuck_clock: f32,
    attempt: u32,
    /// Where the present attempt began.
    tried_from: Vec3,
    /// Held up in a `go`: since when, and where.
    held: f32,
    held_at: Vec2,
    /// The way round a doorway's frame: a step aside, then on through, and how long that may take.
    past: Option<([Vec2; 2], f32)>,
    /// How often this step has tried one.
    pasts: u32,
    trying: f32,
    /// Where the player was last frame, for the speed a `leap` steers against.
    feet_before: Option<Vec3>,
    objectives: Vec<(String, bool, bool)>,
    scanned: Option<usize>,
    /// How far a step that shoots may stray to `dodge`, and where it began.
    dodge: f32,
    stand: Option<Vec2>,
    /// On the way to a console and back, and when each was last gone to.
    errand: Option<Errand>,
    called: BTreeMap<usize, f32>,
    /// The tool put away for a fight.
    tool: Option<usize>,
    /// Where to go back to before walking on, after dodging away from there, and how long that may take.
    home: Option<(Vec2, f32)>,
    /// How near an enemy stops a `wary` player; the one being fought with its health and for how
    /// long that hasn't changed; and those nothing came of.
    wary: f32,
    foe: Option<(usize, f32, f32)>,
    spared: Vec<usize>,
    /// Since when each enemy has been there to see, for the player's reaction to one that appears.
    met: BTreeMap<usize, f32>,
    /// What an `aim` turned the view to. The view keeps following it through the steps after,
    /// until one turns the view itself, so a player still sliding from a walk stays on target.
    tracking: Option<String>,
}

/// Further in one frame than anyone runs or falls: a teleporter's doing.
const ELSEWHERE: f32 = 100.;
/// How near an enemy stops a wary player's `hold`.
const STRUCK: f32 = 200.;
/// How near an enemy can strike: a lurker's or chewer's swing reaches 192 units, and both have width.
const CLAW: f32 = 230.;

impl Drive {
    /// The drive from `ARENAVM_DRIVE`, if set.
    pub fn from_env() -> Option<Self> {
        let text = std::env::var("ARENAVM_DRIVE").ok()?;
        let text = match text.strip_prefix('@') {
            Some(path) => match std::fs::read_to_string(path.trim()) {
                Ok(text) => text,
                Err(error) => {
                    println!("drive: can't read {path}: {error}");
                    return None;
                }
            },
            None => text,
        };
        let mut steps = Vec::new();
        // A comment runs to the end of its line, `;` in it included.
        for line in text.lines().flat_map(|l| without_comment(l).split(';')) {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            match parse(line) {
                Some(step) => steps.push((line.to_owned(), step)),
                None => println!("drive: can't read step '{line}'"),
            }
        }
        Some(Self { steps, at: 0, elapsed: 0., free: 0., started: false, was_on: false, rounds: 0, began_in: String::new(), stuck_from: Vec3::ZERO, stuck_clock: 0., attempt: 0, tried_from: Vec3::ZERO, held: 0., held_at: Vec2::ZERO, past: None, pasts: 0, trying: 0., feet_before: None, objectives: Vec::new(), scanned: None, dodge: 0., stand: None, home: None, errand: None, called: BTreeMap::new(), tool: None, wary: 0., foe: None, spared: Vec::new(), met: BTreeMap::new(), tracking: None })
    }

    pub fn finished(&self) -> bool {
        self.at >= self.steps.len()
    }

    /// Advance by `dt` and say what the controls do this frame.
    pub fn tick(&mut self, dt: f32, seen: &Seen) -> Controls {
        let mut out = self.step(dt, seen);
        if self.surprised(seen) {
            out.fire = None;
        }
        // A gun run dry is changed for the next, as anyone would.
        if let (Some(0), None, Some(slot)) = (out.fire, out.weapon, seen.world.arsenal.spare()) {
            let name = |s: usize| seen.world.arsenal.weapons.get(s).map_or("", |w| &w.name);
            println!("drive {:7.2} {} out of ammunition for {}, on to {}", seen.world.time, seen.map, seen.world.arsenal.current.map_or("", name), name(slot));
            out.weapon = Some(slot);
        }
        out
    }

    /// An enemy has only just appeared nearby: nobody shoots it in that instant. Shot within the
    /// 0.1 s scripts take to put it in its group, it is never missed there, and the group's death
    /// thread doesn't run (m6-deck16_engineering's waves then stop; in the original as well, by
    /// gamex86.dll `0x1023d404`).
    fn surprised(&mut self, seen: &Seen) -> bool {
        let now = seen.world.time;
        let there = |(id, e): (usize, &super::script::world::Ent)| {
            let foe = !e.removed && !e.hidden && e.origin.distance(seen.eye) < 2000. && e.actor.as_ref().is_some_and(|a| a.actor_type == "enemy" && a.health > 0.);
            foe.then_some(id)
        };
        let foes = seen.world.ents.iter().enumerate().filter_map(there).collect::<Vec<_>>();
        self.met.retain(|id, since| foes.contains(id) && *since <= now);
        foes.into_iter().any(|id| now - *self.met.entry(id).or_insert(now) < 0.3)
    }

    fn step(&mut self, dt: f32, seen: &Seen) -> Controls {
        let mut out = Controls::default();
        self.watch_objectives(seen);
        // A dead player or a failed mission leaves the game on the failure screen: say so and stop, rather
        // than wait there looking like a stall.
        let dead = seen.world.player_health <= 0.;
        if (dead || seen.world.mission_failed) && self.at < self.steps.len() {
            let how = if dead { "the player died" } else { "gave up: the mission failed" };
            println!("drive {:7.2} {} {how} during [{}] {}", seen.world.time, seen.map, self.at + 1, self.steps[self.at].0);
            self.at = self.steps.len();
            return out;
        }
        // An enemy in sight stops a wary player's walk or wait, and its clock with it.
        // But not between Use and the way through what it opened, which may close again.
        let opened = self.steps[..self.at.min(self.steps.len())].iter().rev().find(|(_, s)| !matches!(s, Step::Wait(_) | Step::Weapon(..))).is_some_and(|(_, s)| matches!(s, Step::Use | Step::Hold(_)));
        // Nor on a ladder or in a jump: a step back there is a fall.
        let footed = seen.grounded || self.stand.is_some();
        let stops = self.wary > 0. && footed && !opened && !seen.frozen && matches!(self.steps.get(self.at), Some((_, Step::Go(_, _, _, false) | Step::Wait(_))));
        // Nor does anyone go on holding Use while they are struck from beside it.
        let holds = self.wary > 0. && !seen.frozen && matches!(self.steps.get(self.at), Some((_, Step::Hold(_))));
        if let (true, Some(feet)) = (stops || holds, seen.feet) {
            if self.fights(dt, seen, if holds { STRUCK } else { self.wary }) {
                if holds {
                    self.elapsed = 0.;
                }
                let stand = self.stand_at(feet);
                out.wish = self.evade(seen, feet, stand);
                out.fire = Some(0);
                // Nobody fights with a tricorder: draw a gun, and take the tool out again after.
                let arsenal = &seen.world.arsenal;
                if let (true, Some(gun)) = (arsenal.weapon().is_some_and(|w| w.tool), arsenal.next_gun()) {
                    self.tool = self.tool.or(arsenal.current);
                    out.weapon = Some(gun);
                }
                // Nor with what bursts in their own face, while the foe is that close.
                let burst = super::script::arsenal::burst(seen.world);
                let close = burst > 0. && self.foe.is_some_and(|(id, ..)| seen.world.ents[id].origin.distance(feet) < burst + 40.);
                if let (true, None, Some(gun)) = (close, out.weapon, arsenal.next_direct()) {
                    self.tool = self.tool.or(arsenal.current);
                    out.weapon = Some(gun);
                }
                self.feet_before = seen.feet;
                return out;
            }
            self.leave_stand();
            if let Some(tool) = self.tool.take() {
                out.weapon = Some(tool);
                return out;
            }
            if matches!(self.steps.get(self.at), Some((_, Step::Go(_, _, Gait::Walk, _)))) && self.refills(dt, feet, seen, &mut out) {
                self.feet_before = seen.feet;
                return out;
            }
        }
        // The level can end before its route does, when a fight goes better than it was planned:
        // on to the step that waits for the next one.
        if self.started && *seen.map != *self.began_in {
            let next = self.steps[self.at..].iter().position(|(_, s)| matches!(s, Step::Level(_)));
            if let Some(ahead) = next.filter(|&n| n > 0 && matches!(&self.steps[self.at + n].1, Step::Level(to) if seen.map.eq_ignore_ascii_case(to))) {
                self.at += ahead;
                (self.started, self.elapsed, self.free) = (false, 0., 0.);
            }
        }
        let Some((text, step)) = self.steps.get(self.at) else { return out };
        let where_ = seen.feet.map_or("flying".to_owned(), |f| format!("{:.0} {:.0} {:.0}", f.x, f.y, f.z));
        if !self.started {
            self.started = true;
            self.began_in = seen.map.to_string();
            println!("drive {:7.2} {} [{}] {text}  (feet {where_})", seen.world.time, seen.map, self.at + 1);
        }
        // A walk sets off from where it was planned to, not from where dodging left the player: a few
        // steps to one side lead into a crate or a doorway's frame.
        if let (Step::Go(..) | Step::Hold(_), Some((home, left)), Some(feet), false) = (step, self.home, seen.feet, seen.frozen) {
            let back = home - feet.truncate();
            // Further off than a fight leads, a scene moved the player: that place is no longer on the way.
            if (12. ..400.).contains(&back.length()) && left > 0. && room(seen, feet, back.normalize()) {
                self.home = Some((home, left - dt));
                out.wish = back.normalize();
                self.feet_before = seen.feet;
                return out;
            }
            self.home = None;
        }
        self.elapsed += dt;
        if !seen.frozen {
            self.free += dt;
        }
        let shoots = matches!(step, Step::Fell(..) | Step::Fire(..) | Step::Fight(..) | Step::Shoot(..));
        let done = match step {
            Step::Go(goal, height, gait, until_scene) => match seen.feet {
                Some(feet) => {
                    let to = *goal - feet.truncate();
                    if seen.frozen || feet.truncate().distance(self.held_at) > 6. {
                        (self.held, self.held_at) = (0., feet.truncate());
                    }
                    self.held += dt;
                    // A point too close to a wall for the body to stand on: beside it will do.
                    let beside = self.held > 1. && to.length() < crate::games::active().half_width + 8.;
                    if to.length() < 20. || beside || (*until_scene && (seen.frozen || *seen.map != *self.began_in || self.feet_before.is_some_and(|b| b.distance(feet) > ELSEWHERE))) {
                        true
                    } else if self.free > 30. {
                        println!("drive: gave up on '{text}' at {where_}, {:.0} units short", to.length());
                        let ahead = feet + (to.normalize_or_zero() * 28.).extend(0.);
                        for name in seen.world.solid_at(&(8..80).step_by(8).map(|z| ahead + Vec3::Z * z as f32).collect::<Vec<_>>()) {
                            println!("drive:   in the way: {name}");
                        }
                        true
                    } else {
                        out.wish = to.normalize_or_zero();
                        // A height given turns the view up or down to it, which is how ladders climb.
                        let pitch = height.map_or(0., |z| (z - seen.eye.z).atan2(to.length()));
                        out.face = Some((to.y.atan2(to.x), pitch));
                        out.crouch = *gait == Gait::Crouch;
                        out.jump = *gait == Gait::Jump && seen.grounded;
                        // Held up by something: try what a player would, in turn: crouch under it,
                        // jump onto it, jump and pull the legs up, then step round it on either side.
                        let (goal, walks, jumps) = (*goal, *gait == Gait::Walk, *gait == Gait::Jump);
                        let rounds = !seen.frozen && !jumps && self.go_past(dt, feet, goal, seen, &mut out);
                        if !seen.frozen && !rounds && walks {
                            let before = self.attempt;
                            self.unstick(dt, feet, seen, &mut out);
                            // An enemy may be what holds them up. Auto-aim lets go a shot only at one.
                            if self.trying > 0. && std::env::var_os("ARENAVM_AIM").is_some() {
                                out.fire = Some(0);
                            }
                            if self.attempt != before && std::env::var_os("ARENAVM_TRACE_FEET").is_some() {
                                // As wide and as tall as the player, and from the floor up: a low lip stops them too.
                                let on = to.normalize_or_zero();
                                let points = (1..92).step_by(3).flat_map(|z| {
                                    [18., 24., 30.].into_iter().flat_map(move |far| [-1., 0., 1.].map(|side| side * crate::games::active().half_width).map(|side| feet + (on * far + on.perp() * side).extend(z as f32)))
                                });
                                let names = seen.world.solid_at(&points.collect::<Vec<_>>());
                                // Over a step's height, and below it.
                                let stops = [(20., 94.), (1., 18.)].map(|(low, high)| {
                                    let middle = feet + Vec3::Z * ((low + high) / 2.);
                                    let half = player_slice((high - low) / 2.);
                                    seen.solid.map_or_else(String::new, |s| s.what_stops(middle, middle + (on * 20.).extend(0.), half))
                                });
                                println!("drive: held up at {where_}: {names:?}, stopped by {}, low down by {}", stops[0], stops[1]);
                            }
                        }
                        false
                    }
                }
                None => true,
            },
            Step::Climb(at) => match seen.feet {
                Some(feet) if (feet.z - at.z).abs() > 12. && self.free <= 30. => {
                    let to = at.truncate() - feet.truncate();
                    out.wish = to.normalize_or_zero();
                    out.face = Some((to.y.atan2(to.x), if at.z > feet.z { 0.6 } else { -0.6 }));
                    false
                }
                Some(feet) => {
                    if (feet.z - at.z).abs() > 12. {
                        println!("drive: gave up on '{text}' at {where_}");
                    }
                    true
                }
                None => true,
            },
            Step::Face(at) => {
                let to = *at - seen.eye;
                out.face = Some((to.y.atan2(to.x), to.z.atan2(to.truncate().length())));
                out.holds_view = true;
                true
            }
            Step::Aim(name) => {
                match seen.world.aim_centre(name) {
                    Some((at, how)) => {
                        println!("drive: aim {name} at {:.0} {:.0} {:.0} ({how})", at.x, at.y, at.z);
                        self.tracking = Some(name.clone());
                    }
                    None => {
                        println!("drive: nothing named '{name}' to aim at");
                        self.tracking = None;
                    }
                }
                true
            }
            Step::Teleport(at) => {
                out.teleport = Some(*at);
                true
            }
            Step::Use => {
                out.use_pressed = true;
                out.use_held = true;
                // What is used is what the player faces, not the enemy auto-aim would turn to.
                out.holds_view = true;
                true
            }
            Step::Hold(s) => {
                out.use_pressed = self.elapsed <= dt;
                out.use_held = true;
                out.holds_view = true;
                // Still at what the step before faced: a fight in between turned the view.
                if let Some((_, Step::Face(at))) = self.at.checked_sub(1).and_then(|before| self.steps.get(before)) {
                    let to = *at - seen.eye;
                    out.face = Some((to.y.atan2(to.x), to.z.atan2(to.truncate().length())));
                }
                self.elapsed >= *s
            }
            Step::Crouch(s) => {
                out.crouch = true;
                self.elapsed >= *s
            }
            Step::Jump => {
                out.jump = true;
                true
            }
            Step::Leap(goal, fire) => match (seen.feet, self.feet_before) {
                (Some(feet), Some(before)) if self.elapsed <= 30. => {
                    let speed = if dt > 0. { (feet - before).truncate() / dt } else { Vec2::ZERO };
                    if *fire {
                        out.fire = Some(0);
                    }
                    // `was_on`: off the ground since the jump.
                    if self.was_on {
                        out.wish = steer(*goal - feet.truncate(), speed);
                        seen.grounded
                    } else {
                        out.jump = seen.grounded;
                        // Still running as they take off: a frame without costs a run-up.
                        out.wish = (*goal - feet.truncate()).normalize_or_zero();
                        self.was_on = self.trying > 0. && !seen.grounded;
                        self.trying = f32::from(seen.grounded);
                        false
                    }
                }
                _ => true,
            },
            Step::Shoot(names, s) => {
                let world = seen.world;
                let life = |id: usize| world.ents[id].actor.as_ref().map(|a| a.health).or(world.ents[id].durability);
                let standing = |names: &'_ [String]| {
                    names
                        .iter()
                        .filter_map(|name| Some((name.clone(), find(world, name).next()?)))
                        .filter(|&(_, id)| life(id).is_none_or(|l| l > 0.))
                        .collect::<Vec<_>>()
                };
                // Those after `and` are shot when none of the others can be hit, and needn't fall.
                let (names, after) = names.split_at(names.iter().position(|n| n == "and").unwrap_or(names.len()));
                let left = standing(names);
                let others = standing(after);
                let over = self.elapsed > *s;
                if over {
                    println!("drive: not destroyed in {s} s: {:?}", left.iter().map(|(name, id)| (name, life(*id))).collect::<Vec<_>>());
                }
                out.fire_blind = true;
                out.holds_view = true;
                let mut shown = left.iter().chain(&others).filter(|(_, id)| !world.ents[*id].hidden).filter_map(|&(ref name, id)| {
                    let middle = if name.starts_with('#') { world.damage_bounds_of(&world.ents[id]).map(|(a, b)| (a + b) * 0.5) } else { world.aim_centre(name).map(|c| c.0) };
                    let to = middle? - seen.eye;
                    let (yaw, pitch) = (to.y.atan2(to.x), to.z.atan2(to.truncate().length()));
                    let (yaw, pitch) = world.vehicle.as_ref().map_or((yaw, pitch), |v| v.clamp_view(yaw, pitch));
                    let ahead = Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
                    let lands = crate::arena::script::arsenal::meets_first(world, seen.solid, seen.eye, ahead, to.length() * 1.1, id, world.player);
                    Some(((yaw, pitch), lands))
                });
                // `shots` after `and`: what others have in the air, the hardest hitting first.
                let mut flying = world.flying.iter().filter(|s| s.owner != world.player && s.round.health > 0.).collect::<Vec<_>>();
                flying.retain(|_| after.iter().any(|n| n == "shots"));
                flying.sort_by(|a, b| b.damage.total_cmp(&a.damage).then((a.at - seen.eye).length().total_cmp(&(b.at - seen.eye).length())));
                let incoming = flying.into_iter().find_map(|s| {
                    let to = s.at - seen.eye;
                    let (yaw, pitch) = (to.y.atan2(to.x), to.z.atan2(to.truncate().length()));
                    let (yaw, pitch) = world.vehicle.as_ref().map_or((yaw, pitch), |v| v.clamp_view(yaw, pitch));
                    let ahead = Vec3::new(yaw.cos() * pitch.cos(), yaw.sin() * pitch.cos(), pitch.sin());
                    let (clear, _) = crate::arena::script::arsenal::trace(world, seen.solid, seen.eye, ahead, to.length() * 1.1, world.player);
                    crate::arena::script::arsenal::shot_in_the_way(world, seen.eye, ahead, clear).map(|_| ((yaw, pitch), true))
                });
                let first = shown.next();
                if let Some((view, lands)) = first.filter(|(_, lands)| *lands).or_else(|| shown.find(|(_, lands)| *lands)).or(incoming).or(first) {
                    out.face = Some(view);
                    out.fire = lands.then_some(0);
                }
                over || left.is_empty()
            }
            Step::Fell(names, s) => {
                let world = seen.world;
                let lives = |e: &super::script::world::Ent| match &e.figure {
                    Some(f) => !f.state.dead && !e.hidden,
                    None => e.actor.as_ref().map(|a| a.health).or(e.durability).is_none_or(|l| l > 0.),
                };
                let left = names.iter().filter(|name| find(world, name).any(|id| lives(&world.ents[id]))).collect::<Vec<_>>();
                let over = self.elapsed > *s;
                if over && !left.is_empty() {
                    println!("drive: still standing after {s} s: {left:?}");
                }
                out.fire = (!left.is_empty()).then_some(0);
                over || left.is_empty()
            }
            Step::Fire(s, mode, crouch, blind, at) => {
                if let Some(at) = at {
                    let to = *at - seen.eye;
                    out.face = Some((to.y.atan2(to.x), to.z.atan2(to.truncate().length())));
                    out.holds_view = true;
                }
                out.fire = Some(*mode);
                out.fire_blind = *blind;
                out.crouch = *crouch;
                self.elapsed >= *s
            }
            Step::Dodge(reach) => {
                self.dodge = *reach;
                true
            }
            Step::Wary(reach) => {
                self.wary = *reach;
                true
            }
            Step::Weapon(n) => {
                out.weapon = Some(n.saturating_sub(1));
                true
            }
            Step::Wait(s) => self.elapsed >= *s,
            Step::Loop => {
                self.rounds = 0;
                true
            }
            Step::Again(objective) => {
                self.rounds += 1;
                let reached = self.objectives.iter().any(|(name, _, done)| *done && name.eq_ignore_ascii_case(objective));
                let start = self.steps[..self.at].iter().rposition(|(_, s)| matches!(s, Step::Loop));
                match start {
                    _ if reached => (),
                    Some(_) if self.rounds >= 40 => println!("drive: '{objective}' isn't done after 40 rounds"),
                    Some(start) => self.at = start,
                    None => println!("drive: no loop to go back to"),
                }
                true
            }
            Step::Off(name) => {
                let on = seen.world.trigger_on(name);
                self.was_on |= on == Some(true);
                let over = self.elapsed > 30.;
                if on.is_none() || over {
                    println!("drive: '{name}' {}", if over { "didn't turn off in 30 s" } else { "isn't there" });
                }
                on.is_none() || over || (self.was_on && on == Some(false))
            }
            Step::Take(class) => {
                let feet = seen.feet.unwrap_or(seen.eye);
                let lying = nearest(seen.world.ents.iter().filter(|e| !e.removed && !e.hidden && e.class.eq_ignore_ascii_case(class)).map(|e| e.origin), feet);
                self.was_on |= lying.is_some();
                let over = self.free > 60.;
                if over {
                    println!("drive: no '{class}' was taken in 60 s");
                }
                if let Some(at) = lying {
                    let to = at.truncate() - feet.truncate();
                    out.wish = to.normalize_or_zero();
                    out.face = Some((to.y.atan2(to.x), 0.));
                    if !seen.frozen {
                        self.unstick(dt, feet, seen, &mut out);
                    }
                }
                over || (self.was_on && lying.is_none())
            }
            Step::Until(name, at, r) => {
                let mut named = find(seen.world, name).map(|id| &seen.world.ents[id]).peekable();
                let missing = named.peek().is_none();
                let there = named.any(|e| !e.hidden && e.origin.distance(*at) <= *r);
                self.was_on |= !there;
                let over = self.elapsed > 60.;
                if missing || over {
                    println!("drive: '{name}' {}", if over { "didn't come in 60 s" } else { "isn't there" });
                }
                missing || over || (self.was_on && there)
            }
            Step::Fight(name, at, r) => {
                out.fire = Some(0);
                let there = find(seen.world, name).map(|id| &seen.world.ents[id]).any(|e| !e.hidden && e.origin.distance(*at) <= *r);
                let over = self.elapsed > 120.;
                if over && !there {
                    println!("drive: '{name}' didn't come in 120 s of fighting");
                }
                there || over
            }
            Step::Skip => {
                if seen.world.can_skip() {
                    out.skip = true;
                    true
                } else if self.elapsed > 60. {
                    println!("drive: no scene to skip in 60 s");
                    true
                } else {
                    false
                }
            }
            Step::Free(s) => {
                let over = self.elapsed >= *s;
                if over {
                    println!("drive: still held by a scene after {s} s");
                }
                (!seen.frozen && self.elapsed > 0.5) || over
            }
            Step::Level(name) => {
                let over = self.elapsed > 300.;
                if over {
                    println!("drive: {name} not reached in 300 s");
                }
                seen.map.eq_ignore_ascii_case(name) || over
            }
            Step::Save(name) => {
                out.save = Some(name.clone());
                true
            }
            Step::Press(name) => {
                out.press = Some(name.clone());
                true
            }
            Step::Thread(name) => {
                out.thread = Some(name.clone());
                true
            }
            Step::Report(lines) => {
                let feet = seen.feet.unwrap_or(seen.eye);
                let within = (0..90).step_by(6).flat_map(|z| [(0., 0.), (14., 0.), (-14., 0.), (0., 14.), (0., -14.)].map(|(x, y)| feet + Vec3::new(x, y, 2. + z as f32))).collect::<Vec<_>>();
                for solid in seen.world.solid_at(&within) {
                    println!("report: standing in {solid}");
                }
                for line in seen.world.report(seen.feet.unwrap_or(seen.eye), false).iter().take(*lines) {
                    println!("  {line}");
                }
                true
            }
        };
        if let (true, Some(feet)) = (shoots && self.dodge > 0. && !seen.frozen, seen.feet) {
            let stand = self.stand_at(feet);
            out.wish = self.evade(seen, feet, stand);
        }
        self.feet_before = seen.feet;
        // A step that turns the view ends the tracking of an `aim`; otherwise the view stays on
        // its target, wherever the player has slid to since.
        if out.face.is_some() {
            self.tracking = None;
        } else if let Some(name) = &self.tracking {
            match seen.world.aim_centre(name) {
                Some((at, _)) => {
                    let to = at - seen.eye;
                    out.face = Some((to.y.atan2(to.x), to.z.atan2(to.truncate().length())));
                }
                None => self.tracking = None,
            }
        }
        if done {
            self.at += 1;
            self.was_on = false;
            self.elapsed = 0.;
            self.free = 0.;
            self.started = false;
            self.attempt = 0;
            (self.held, self.past, self.pasts) = (0., None, 0);
            self.trying = 0.;
            self.leave_stand();
            if self.finished() {
                println!("drive {:7.2} {} finished (feet {where_})", seen.world.time, seen.map);
            }
        }
        out
    }

    /// Whether an enemy in sight is worth stopping for.
    fn fights(&mut self, dt: f32, seen: &Seen, reach: f32) -> bool {
        let Some(id) = seen.world.foe_in_sight(seen.solid, seen.eye, reach, &self.spared) else { return false };
        let foe = &seen.world.ents[id];
        let health = foe.actor.as_ref().map(|a| a.health).or(foe.figure.as_ref().map(|f| f.state.health)).unwrap_or(0.);
        let still = match self.foe {
            Some((foe, was, still)) if foe == id && was == health => still + dt,
            _ => 0.,
        };
        self.foe = Some((id, health, still));
        if still > 8. {
            println!("drive: no harm done to {} ({}) at {:.0} in 8 s, left be", foe.name, foe.class, foe.origin);
            self.spared.push(id);
        }
        true
    }

    /// Where the player makes a stand: here, or where they were before dodging took them off.
    fn stand_at(&mut self, feet: Vec3) -> Vec2 {
        let home = self.home.map(|(at, _)| at).filter(|at| at.distance(feet.truncate()) < 400.);
        *self.stand.get_or_insert(home.unwrap_or(feet.truncate()))
    }

    /// The stand is over: remember the place, to set off from there.
    fn leave_stand(&mut self) {
        if let Some(at) = self.stand.take() {
            self.home = Some((at, 1.5));
        }
    }

    /// Hurt or short of ammunition with a console near by that has some: over to it, and back again.
    fn refills(&mut self, dt: f32, feet: Vec3, seen: &Seen, out: &mut Controls) -> bool {
        let world = seen.world;
        if self.errand.is_none() && seen.grounded {
            let now = world.time;
            let near = |(id, e): (usize, &super::script::world::Ent)| {
                let gives = station(world, id).filter(|s| s.short)?;
                let called = self.called.get(&id).is_some_and(|&t| (0. ..30.).contains(&(now - t)));
                let level = (-16. ..110.).contains(&(e.origin.z - feet.z));
                let there = !called && level && !e.removed && !e.hidden && e.origin.truncate().distance(feet.truncate()) < 364.;
                if !there {
                    return None;
                }
                // In front of it, clear of the wall it is on. Not every model looks the way its angle says:
                // then from the side that can be walked to.
                let at = e.origin.truncate();
                let front = (e.rotation * Vec3::X).truncate().normalize_or_zero();
                let toward = (feet.truncate() - at).normalize_or_zero();
                let sides = if gives.by_touch { vec![toward] } else { vec![front, front.perp(), -front.perp(), -front] };
                // One that is walked into may be wider than it is deep: seen to from a step further off.
                let off = if gives.by_touch { 60. } else { 44. };
                let by = sides.into_iter().map(|side| at + side * off).find(|&by| by.distance(feet.truncate()) < 320. && walkable(seen, feet, by))?;
                Some((by.distance(feet.truncate()), id, if gives.by_touch { at } else { by }))
            };
            let found = world.ents.iter().enumerate().filter_map(near).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, console, to)) = found {
                println!("drive {:7.2} {} to the console at {:.0} (health {:.0})", now, seen.map, world.ents[console].origin, world.player_health);
                self.called.insert(console, now);
                self.home = None;
                self.errand = Some(Errand { console, to, from: feet.truncate(), back: false, left: 10. });
            }
        }
        let Some(errand) = &mut self.errand else { return false };
        errand.left -= dt;
        let goal = if errand.back { errand.from } else { errand.to };
        let way = goal - feet.truncate();
        let console = world.ents.get(errand.console);
        let has = station(world, errand.console).unwrap_or_default();
        if errand.back && (way.length() < 16. || errand.left <= 0.) {
            self.errand = None;
            return false;
        }
        if !errand.back && (errand.left <= 0. || !has.more) {
            (errand.back, errand.left) = (true, 4.);
        } else if way.length() >= 12. {
            out.wish = way.normalize();
            out.face = Some((way.y.atan2(way.x), 0.));
        } else if let Some(console) = console {
            let to = console.origin - seen.eye;
            out.face = Some((to.y.atan2(to.x), to.z.atan2(to.truncate().length())));
            out.use_pressed = !has.running;
            out.use_held = true;
        }
        true
    }

    /// Which way to step from the shots about to hit, the soonest first; back to `stand` when none is.
    fn evade(&self, seen: &Seen, feet: Vec3, stand: Vec2) -> Vec2 {
        // Out of fire first, by the shortest way, and of two as short the one nearer the stand.
        if seen.world.harmful_at(feet) {
            let out = way_out(feet.truncate(), stand, |at| seen.world.harmful_at(at.extend(feet.z)), |way| clear(seen, feet, way));
            return out.unwrap_or(Vec2::ZERO);
        }
        let mut shots = seen.world.flying.iter().filter(|s| s.owner != seen.world.player).filter_map(|s| threat(s.at, s.velocity, feet)).collect::<Vec<_>>();
        shots.sort_by(|a, b| a.0.total_cmp(&b.0));
        // A lobbed shell is out-walked, not side-stepped: away from where it will come down.
        let pull = crate::arena::script::arsenal::falling(seen.world);
        let shells = seen.world.flying.iter().filter(|s| s.owner != seen.world.player && s.round.gravity > 0. && s.round.radius > 0.);
        let coming = shells.filter_map(|s| lands(s.at, s.velocity, s.round.gravity * pull, feet.z).filter(|(_, at)| at.distance(feet.truncate()) < s.round.radius + 24.));
        if let Some((_, at)) = coming.min_by(|a, b| a.0.total_cmp(&b.0)) {
            let off = (feet.truncate() - at).try_normalize().unwrap_or(Vec2::X);
            let ways = [0f32, 0.8, -0.8, 1.6, -1.6].map(|turn| Vec2::from_angle(turn).rotate(off));
            return ways.into_iter().find(|way| (feet.truncate() + *way * 24. - stand).length() < 320. && footing(seen, feet, *way)).unwrap_or(Vec2::ZERO);
        }
        let free = |way: Vec2| {
            let to = feet.truncate() + way * 24.;
            (to - stand).length() <= if self.dodge > 0. { self.dodge } else { 64. } && footing(seen, feet, way)
        };
        let back = stand - feet.truncate();
        // Out of reach of whoever is close enough to strike, straight away from them or slantwise.
        // But a blade has to get close.
        let blade = seen.world.arsenal.weapon().is_some_and(|w| w.modes[0].melee && w.modes[0].projectile_path.is_empty() && !w.modes[0].bullet);
        let near = |from: Vec2, reach: f32| {
            if blade {
                return None;
            }
            let foe = |e: &&super::script::world::Ent| !e.removed && !e.hidden && e.solid && e.actor.as_ref().is_some_and(|a| a.actor_type == "enemy" && a.health > 0.);
            away(from.extend(feet.z), reach, seen.world.ents.iter().filter(foe).map(|e| e.origin))
        };
        if let (true, Some(off)) = (shots.is_empty(), near(feet.truncate(), CLAW)) {
            let off = off.normalize_or_zero();
            let ways = [0f32, 0.8, -0.8, 1.6, -1.6].map(|turn| Vec2::from_angle(turn).rotate(off));
            let open = |way: &Vec2| (feet.truncate() + *way * 24. - stand).length() < 290. && footing(seen, feet, *way);
            return ways.into_iter().find(open).unwrap_or(Vec2::ZERO);
        }
        match shots.first() {
            Some(&(_, way)) => [way, -way].into_iter().find(|&way| free(way)).unwrap_or(Vec2::ZERO),
            None if near(stand, CLAW + 60.).is_some() => Vec2::ZERO,
            // Not over an edge: a stand can begin in the step off a ladder.
            None if back.length() > 16. && room(seen, feet, back.normalize()) => back.normalize(),
            None => Vec2::ZERO,
        }
    }

    /// Caught on a doorway's frame in a `go`, step aside to where the way on is clear and go through
    /// before turning for the goal, as a player who sees the frame does. False when there is no such
    /// way, or it has been tried in vain.
    fn go_past(&mut self, dt: f32, feet: Vec3, goal: Vec2, seen: &Seen, out: &mut Controls) -> bool {
        if self.past.is_none() && self.held > 0.4 && self.pasts < 4 && seen.grounded {
            if let Some(solid) = seen.solid {
                self.pasts += 1;
                let clear = |from: Vec3, to: Vec3, size| {
                    let t = solid.sweep(from, to, size);
                    (if t.start_solid { 0. } else { t.fraction }, t.normal)
                };
                self.past = way_past(clear, feet, goal, out.crouch).map(|way| (way, 2.5));
            }
        }
        let Some((way, left)) = &mut self.past else { return false };
        *left -= dt;
        let to = way[0] - feet.truncate();
        if to.length() < 3. {
            way[0] = way[1];
        }
        if *left <= 0. || way[1].distance(feet.truncate()) < 6. {
            self.past = None;
            return false;
        }
        // Slowly for the short step aside, so as not to run past it.
        out.wish = (to / 12.).clamp_length_max(1.);
        true
    }

    /// Held up in a `go`: every half second without progress, try the next way past.
    fn unstick(&mut self, dt: f32, feet: Vec3, seen: &Seen, out: &mut Controls) {
        let grounded = seen.grounded;
        self.stuck_clock += dt;
        if self.stuck_clock >= 0.5 {
            let moved = (feet - self.stuck_from).truncate().length();
            self.stuck_from = feet;
            self.stuck_clock = 0.;
            if moved < 12. && self.trying <= 0. {
                self.attempt += 1;
                self.trying = 1.5;
                // Crouching led under a lip, not past it: no jump gets anywhere from there.
                if self.attempt % 5 != 2 {
                    self.tried_from = feet;
                }
            }
        }
        if self.trying > 0. {
            self.trying -= dt;
            let back = (self.tried_from - feet).truncate();
            match self.attempt % 5 {
                1 => out.crouch = true,
                2 if self.trying > 1. && back.length() > 3. && back.length() < 32. && grounded => out.wish = back.normalize(),
                2 => out.jump = grounded,
                3 => {
                    out.jump = grounded;
                    out.crouch = !grounded;
                }
                // Caught on a doorway's frame: a step to one side, then on; the next time to the other.
                side => {
                    let way = if side == 4 { out.wish.perp() } else { -out.wish.perp() };
                    if self.trying > 1.25 && room(seen, feet, way) {
                        out.wish = way;
                    }
                }
            }
        }
    }

    /// Print each objective as it is shown, completed or failed, and what the scan is on.
    fn watch_objectives(&mut self, seen: &Seen) {
        if seen.world.scanned != self.scanned {
            self.scanned = seen.world.scanned;
            if let Some(e) = self.scanned.and_then(|id| seen.world.ents.get(id)) {
                println!("scan {:7.2} {} on {} {} {:?}", seen.world.time, seen.map, e.class, e.name, seen.world.scan_lines(self.scanned.unwrap_or(0)));
            }
        }
        let now = seen.world.objectives.list.iter().map(|o| (o.name.clone(), o.shown, o.complete || o.failed)).collect::<Vec<_>>();
        for (name, shown, done) in &now {
            let before = self.objectives.iter().find(|(n, ..)| n == name);
            if *shown && !before.is_some_and(|b| b.1) {
                println!("objective {:7.2} {} shown {name}", seen.world.time, seen.map);
            }
            if *done && !before.is_some_and(|b| b.2) {
                println!("objective {:7.2} {} done {name}", seen.world.time, seen.map);
            }
        }
        self.objectives = now;
    }
}

/// From `feet`, held up on the way to `goal`: the nearest place to either side from which the way
/// on is clear, and the place beyond, both with floor under them. `sweep` says how far a slice of the
/// body gets, and what faces it there.
fn way_past(sweep: impl Fn(Vec3, Vec3, crate::collision::Size) -> (f32, Vec3), feet: Vec3, goal: Vec2, low: bool) -> Option<[Vec2; 2]> {
    // Over what the player steps up on, and under what they pass beneath.
    let (up, size) = if low { (34., player_slice(13.)) } else { (57., player_slice(37.)) };
    let from = feet + Vec3::Z * up;
    let wish = (goal - feet.truncate()).normalize_or_zero();
    let floor = |at: Vec3| sweep(at, at - Vec3::Z * 60., size).0 < 1.;
    // Straight at what holds them up: the wall they slide along, or the frame at its end.
    let mut ways = Vec::new();
    let mut push = wish;
    for _ in 0..2 {
        let (fraction, normal) = sweep(from, from + (push * 8.).extend(0.), size);
        let into = -normal.truncate().normalize_or_zero();
        if fraction >= 1. || into == Vec2::ZERO {
            break;
        }
        ways.push(into);
        push = (push - into * push.dot(into)).normalize_or_zero();
    }
    (1..=16).map(|n| n as f32 * 4.).find_map(|aside| {
        ways.iter().rev().flat_map(|&into| [into.perp(), -into.perp()].map(|side| (into, side))).find_map(|(into, side)| {
            let (first, then) = ((side * aside).extend(0.), (into * 48.).extend(0.));
            let open = sweep(from, from + first, size).0 >= 1. && sweep(from + first, from + first + then, size).0 >= 1. && floor(from + first) && floor(from + first + then);
            let past = feet.truncate() + side * aside + into * 48.;
            (open && past.distance(goal) < feet.truncate().distance(goal)).then_some([feet.truncate() + side * aside, past])
        })
    })
}

/// Which way to push in the air to come to rest over a point `to` away, moving at `speed`: towards
/// it, and against the speed that would carry the player past it.
fn steer(to: Vec2, speed: Vec2) -> Vec2 {
    ((to - speed * 0.8) / 40.).clamp_length_max(1.)
}

/// Whether a shot is about to hit someone standing at `feet` (within a second, passing within 48
/// units): when, and which way is out of its path.
fn threat(at: Vec3, velocity: Vec3, feet: Vec3) -> Option<(f32, Vec2)> {
    let to = feet + Vec3::Z * 50. - at;
    let time = to.dot(velocity) / velocity.length_squared().max(1.);
    let across = velocity.truncate().perp().normalize_or_zero();
    // Where the player stands from the path as it passes.
    let off = to - velocity * time;
    if !(0. ..1.).contains(&time) || off.truncate().length() > 48. || off.z.abs() > 80. || across == Vec2::ZERO {
        return None;
    }
    Some((time, if off.truncate().dot(across) < 0. { -across } else { across }))
}

/// A line up to its comment: a `#` with no number right after it, which would name an entity (`#12`).
fn without_comment(line: &str) -> &str {
    let starts = |&(at, _): &(usize, &str)| !line[at + 1..].starts_with(|c: char| c.is_ascii_digit());
    line.match_indices('#').find(starts).map_or(line, |(at, _)| &line[..at])
}

fn parse(line: &str) -> Option<Step> {
    let words = line.split_whitespace().collect::<Vec<_>>();
    let n = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
    let point = |i: usize| Some(Vec3::new(n(i)?, n(i + 1)?, n(i + 2)?));
    Some(match words.first()?.to_ascii_lowercase().as_str() {
        "go" => {
            let has = |word: &str| words.iter().skip(1).any(|w| w.eq_ignore_ascii_case(word));
            let gait = if has("jump") {
                Gait::Jump
            } else if has("crouch") {
                Gait::Crouch
            } else {
                Gait::Walk
            };
            Step::Go(vec2(n(1)?, n(2)?), n(3), gait, has("scene"))
        }
        "face" => Step::Face(point(1)?),
        "take" => Step::Take(words.get(1)?.to_string()),
        "aim" => Step::Aim(words.get(1)?.to_string()),
        "climb" => Step::Climb(point(1)?),
        "tp" => Step::Teleport(point(1)?),
        "use" => Step::Use,
        "hold" => Step::Hold(n(1)?),
        "crouch" => Step::Crouch(n(1)?),
        "jump" => Step::Jump,
        "leap" => Step::Leap(vec2(n(1)?, n(2)?), words.contains(&"fire")),
        "shoot" | "fell" => {
            let (seconds, names) = match words.last()?.parse::<f32>() {
                Ok(s) => (s, &words[1..words.len() - 1]),
                Err(_) => (60., &words[1..]),
            };
            if names.is_empty() {
                return None;
            }
            let names = names.iter().map(|n| n.trim_start_matches('$').to_lowercase()).collect();
            if words[0] == "fell" { Step::Fell(names, seconds) } else { Step::Shoot(names, seconds) }
        }
        "fire" => {
            let at = words.iter().position(|w| *w == "at").and_then(|i| point(i + 1));
            Step::Fire(n(1)?, if n(2) == Some(2.) { 1 } else { 0 }, words.contains(&"crouch"), at.is_some() || words.contains(&"blind"), at)
        }
        "wary" => Step::Wary(n(1).unwrap_or(1500.)),
        "dodge" => Step::Dodge(n(1).unwrap_or(64.)),
        "weapon" => Step::Weapon(n(1)? as usize),
        "wait" => Step::Wait(n(1)?),
        "loop" => Step::Loop,
        "again" => Step::Again(words.get(1)?.to_string()),
        "off" => Step::Off(words.get(1)?.to_string()),
        "until" => Step::Until(words.get(1)?.to_lowercase(), point(2)?, n(5).unwrap_or(16.)),
        "fight" => Step::Fight(words.get(1)?.trim_start_matches('$').to_lowercase(), point(2)?, n(5).unwrap_or(16.)),
        "skip" => Step::Skip,
        "free" => Step::Free(n(1).unwrap_or(240.)),
        "level" => Step::Level(words.get(1)?.to_string()),
        "report" => Step::Report(n(1).map_or(12, |n| n as usize)),
        "save" => Step::Save(words.get(1)?.to_string()),
        "press" => Step::Press(words.get(1)?.to_string()),
        "thread" => Step::Thread(words.get(1)?.to_string()),
        _ => return None,
    })
}

/// The things there that a route means by a name: what they are called, in whatever case, or go by
/// besides; or the one that has none, by its number among the map's entities (`#12`) or its model's.
fn find<'a>(world: &'a super::script::world::World, name: &'a str) -> impl Iterator<Item = usize> + 'a {
    let number = name.strip_prefix('#').map(|n| n.parse::<usize>().ok());
    let also = world.all_named(name);
    let ids = world.ents.iter().enumerate();
    ids.filter(move |(id, e)| !e.removed && number.map_or_else(|| called(&e.name, e.model, name) || also.contains(id), |n| n.is_some() && e.map_index == n)).map(|(id, _)| id)
}

/// The one of these places nearest by.
fn nearest(places: impl Iterator<Item = Vec3>, feet: Vec3) -> Option<Vec3> {
    places.min_by(|a, b| a.distance_squared(feet).total_cmp(&b.distance_squared(feet)))
}

/// Whether a route's name for a thing is its own: its targetname, or the brush model it is.
fn called(own: &str, model: Option<usize>, name: &str) -> bool {
    match name.strip_prefix('*') {
        Some(number) => model.is_some() && number.parse().ok() == model,
        None => own == name,
    }
}

/// When, within two seconds, and where a thing thrown so comes down to that height.
fn lands(at: Vec3, velocity: Vec3, gravity: f32, floor: f32) -> Option<(f32, Vec2)> {
    let (up, over) = (velocity.z, at.z - floor);
    let time = (up + (up * up + 2. * gravity * over).max(0.).sqrt()) / gravity.max(1.);
    (over > 0. && time < 2.).then(|| (time, (at + velocity * time).truncate()))
}

/// A trip to a console: where to stand at it, where the walk was left, whether on the way back,
/// and how much longer this part may take.
struct Errand {
    console: usize,
    to: Vec2,
    from: Vec2,
    back: bool,
    left: f32,
}

/// What a console has for the player: one its definition describes, or one of the game's own.
fn station(world: &crate::arena::script::world::World, id: usize) -> Option<Refill> {
    match &world.ents.get(id)?.dispenser {
        Some(d) => Some(Refill { short: d.left >= 20. && wants(world, d, 80., 120), more: d.left > 0. && wants(world, d, 99., 390), running: d.running, by_touch: false }),
        None => world.rules.arms.and_then(|arms| (arms.refill)(world, id)),
    }
}

/// Whether the player has less than so much of what a console gives, and a use for it.
fn wants(world: &crate::arena::script::world::World, d: &crate::arena::script::arsenal::Dispenser, health: f32, rounds: i32) -> bool {
    let arsenal = &world.arsenal;
    match d.kind.as_str() {
        "ammo" => arsenal.weapons.iter().any(|w| w.modes[0].ammo == d.subtype) && arsenal.ammo.get(&d.subtype).copied().unwrap_or(0) < rounds,
        "health" => world.player_health < health,
        _ => false,
    }
}

/// Whether the player can walk straight there, with floor all the way.
fn walkable(seen: &Seen, feet: Vec3, to: Vec2) -> bool {
    let way = to - feet.truncate();
    let on = way.normalize_or_zero();
    (0..(way.length() / 24.).ceil() as usize).all(|i| {
        let gone = 24. * i as f32;
        room_for(seen, feet + (on * gone).extend(0.), on, (way.length() - gone).min(24.))
    })
}

/// From the nearest of those foes to someone there, if it is within reach and not a storey above or below.
fn away(from: Vec3, reach: f32, foes: impl Iterator<Item = Vec3>) -> Option<Vec2> {
    let off = foes.filter(|f| (f.z - from.z).abs() < 120.).map(|f| (from - f).truncate()).filter(|off| off.length() < reach);
    off.min_by(|a, b| a.length().total_cmp(&b.length()))
}

/// The way out of what harms there: of eight, the one that ends soonest, then nearest to `stand`.
fn way_out(feet: Vec2, stand: Vec2, harms: impl Fn(Vec2) -> bool, clear: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let ways = (0..8).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4)).filter(|&way| clear(way));
    let ends = ways.filter_map(|way| (1..=16).map(|i| i as f32 * 24.).find(|&far| !harms(feet + way * far)).map(|far| (far, (feet + way * far).distance(stand), way)));
    ends.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(_, _, way)| way)
}

/// Whether nothing solid is in the way of a step there.
fn clear(seen: &Seen, feet: Vec3, way: Vec2) -> bool {
    let (from, half) = (feet + Vec3::Z * 57., player_slice(37.));
    seen.solid.is_none_or(|solid| solid.sweep(from, from + (way * 24.).extend(0.), half).fraction >= 1.)
}

/// `room`, and floor as far on as the speed they have that way already carries them after letting go.
fn footing(seen: &Seen, feet: Vec3, way: Vec2) -> bool {
    room(seen, feet, way) && seen.solid.is_none_or(|solid| lasts(|from, to, half| solid.sweep(from, to, half).fraction, feet, way, seen.speed))
}

/// Whether there is floor under someone who steps that way and coasts (24 units from 170 a second; a
/// little more is allowed for), or a wall stops them first.
fn lasts(sweep: impl Fn(Vec3, Vec3, crate::collision::Size) -> f32, feet: Vec3, way: Vec2, speed: Vec2) -> bool {
    let (from, on, half) = (feet + Vec3::Z * 57., (way * (24. + speed.dot(way).max(0.) * 0.2)).extend(0.), player_slice(37.));
    let end = from + on * sweep(from, from + on, half);
    sweep(end, end - Vec3::Z * 60., half) < 1.
}

/// Whether there is room for the player to step that way, and floor to stand on there that does no harm.
fn room(seen: &Seen, feet: Vec3, way: Vec2) -> bool {
    room_for(seen, feet, way, 24.)
}

/// `room`, for a step so long.
fn room_for(seen: &Seen, feet: Vec3, way: Vec2, step: f32) -> bool {
    let to = feet + (way * step).extend(0.);
    seen.solid.is_none_or(|solid| {
        let (middle, half) = (Vec3::Z * 57., player_slice(37.));
        let clear = solid.sweep(feet + middle, to + middle, half).fraction >= 1.;
        let drop = solid.sweep(to + middle, to + middle - Vec3::Z * 60., half).fraction;
        clear && drop < 1. && !seen.world.harmful_at(to - Vec3::Z * 60. * drop)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_starts_at_a_hash_with_no_number_after_it() {
        assert_eq!(without_comment("shoot #18 60 # the fireflies"), "shoot #18 60 ");
        assert_eq!(without_comment("# all of it; and this"), "");
        assert_eq!(without_comment("wait 1"), "wait 1");
    }

    #[test]
    fn a_doorway_s_frame_is_gone_round_before_turning_for_the_goal() {
        // The lift of deck 7: an opening 64 wide in a wall across the way, and the goal beyond it
        // out of line with it. The player is 15 to each side here.
        let frame = [(Vec3::new(-300., 0., 0.), Vec3::new(-32., 16., 128.)), (Vec3::new(32., 0., 0.), Vec3::new(300., 16., 128.))];
        let floor = (Vec3::new(-300., -300., -16.), Vec3::new(300., 400., 0.));
        let (wall, hanging) = (crate::collision::World::fixture(&[frame[0], frame[1], floor]), crate::collision::World::fixture(&frame));
        let within = |world: &crate::collision::World, from: Vec3, to: Vec3, size| {
            let t = world.sweep(from, to, size);
            (if t.start_solid { 0. } else { t.fraction }, t.normal)
        };
        let sweep = |from: Vec3, to: Vec3, size| within(&wall, from, to, size);
        let feet = Vec3::new(-24., -15.1, 0.);
        let [aside, past] = way_past(&sweep, feet, vec2(-60., 300.), false).expect("a way through");
        assert!(aside.x > -17. && aside.x < -8. && (aside.y + 15.1).abs() < 0.1, "{aside}");
        assert!(past.y > 30. && past.x == aside.x, "{past}");
        // Not where there is no floor: held up on a bridge, they would step off it.
        let falls = |from: Vec3, to: Vec3, size| within(&hanging, from, to, size);
        assert_eq!(way_past(falls, feet, vec2(-60., 300.), false), None);
        // Nothing in the way, or no way through: neither gives one.
        assert_eq!(way_past(&sweep, Vec3::new(0., -200., 0.), vec2(0., -100.), false), None);
        assert_eq!(way_past(&sweep, Vec3::new(-200., -15.1, 0.), vec2(-200., 300.), false), None);
    }
    #[test]
    fn nobody_backs_off_where_they_would_coast_over_an_edge() {
        // Floor up to y 1952, as on m7l1b's sewer ledge, and a wall at x 100.
        let sweep = |from: Vec3, to: Vec3, size: crate::collision::Size| {
            let half = size.half;
            if to.z < from.z {
                let falls = from.y - half.y >= 1952. || from.z - half.z - (from.z - to.z) > 0.;
                return if falls { 1. } else { (from.z - half.z) / (from.z - to.z) };
            }
            if to.x + half.x > 100. { ((100. - half.x - from.x) / (to.x - from.x)).clamp(0., 1.) } else { 1. }
        };
        assert!(lasts(sweep, Vec3::new(0., 1880., 0.), Vec2::Y, Vec2::Y * 170.));
        assert!(!lasts(sweep, Vec3::new(0., 1920., 0.), Vec2::Y, Vec2::Y * 170.), "coasts off the edge");
        assert!(lasts(sweep, Vec3::new(0., 1920., 0.), Vec2::Y, Vec2::ZERO), "a step from standing is short");
        assert!(lasts(sweep, Vec3::new(0., 1940., 0.), -Vec2::Y, -Vec2::Y * 170.), "away from it");
        assert!(lasts(sweep, Vec3::new(60., 1940., 0.), Vec2::X, Vec2::X * 170.), "the wall stops them");
    }

    #[test]
    fn a_shell_is_known_by_where_it_comes_down() {
        let (time, at) = lands(Vec3::new(0., 0., 100.), Vec3::new(200., 0., 0.), 800., 0.).unwrap();
        assert!((time - 0.5).abs() < 1e-3 && at.distance(vec2(100., 0.)) < 0.1, "{time} {at}");
        assert!(lands(Vec3::new(0., 0., 100.), Vec3::new(0., 0., 1200.), 800., 0.).is_none(), "long in the air yet");
    }

    #[test]
    fn a_console_is_wanted_for_what_is_short() {
        use crate::arena::script::{arsenal::{Dispenser, Mode, PlayerWeapon}, world::World};
        let console = |kind: &str| Dispenser { kind: kind.into(), subtype: if kind == "ammo" { "plasma".into() } else { String::new() }, ..Default::default() };
        let mut world = World::default();
        world.player_health = 70.;
        assert!(wants(&world, &console("health"), 80., 120) && !wants(&world, &console("health"), 60., 120));
        assert!(!wants(&world, &console("ammo"), 80., 120), "no gun that uses it");
        let mut gun = PlayerWeapon::default();
        gun.modes[0] = Mode { ammo: "plasma".into(), ..Default::default() };
        world.arsenal.weapons.push(std::rc::Rc::new(gun));
        assert!(wants(&world, &console("ammo"), 80., 120));
        world.arsenal.ammo.insert("plasma".into(), 120);
        assert!(!wants(&world, &console("ammo"), 80., 120), "enough of it");
    }

    #[test]
    fn the_nearest_foe_in_reach_is_backed_away_from() {
        let at = |x: f32, z: f32| Vec3::new(x, 0., z);
        assert_eq!(away(at(0., 0.), 180., [at(150., 0.), at(-100., 0.)].into_iter()), Some(vec2(100., 0.)), "the nearer one");
        assert_eq!(away(at(0., 0.), 180., [at(200., 0.)].into_iter()), None, "out of reach");
        assert_eq!(away(at(0., 0.), 180., [at(50., 300.)].into_iter()), None, "on the floor above");
    }

    #[test]
    fn whoever_stands_in_fire_leaves_it_by_the_shortest_way() {
        // Fire from x -100 to 40: out to the east; with a wall there, out to the side of the stand.
        let fire = |at: Vec2| (-100. ..40.).contains(&at.x) && at.y.abs() < 100.;
        let east = way_out(Vec2::ZERO, vec2(0., 200.), fire, |_| true).unwrap();
        assert!(east.distance(Vec2::X) < 1e-3);
        let side = way_out(Vec2::ZERO, vec2(0., 200.), fire, |way| way.x < 0.5).unwrap();
        assert!(side.y > 0.5, "{side}");
        assert_eq!(way_out(Vec2::ZERO, Vec2::ZERO, |_| true, |_| true), None);
    }

    #[test]
    fn a_leap_steers_to_the_point_and_brakes_before_it() {
        assert!(steer(vec2(500., 0.), Vec2::ZERO).x > 0.99, "far off, push towards it");
        assert!(steer(vec2(100., 0.), vec2(300., 0.)).x < -0.9, "about to fly past, push back");
        // Carried on with a player's acceleration in the air, it settles on the point.
        let (mut at, mut speed) = (Vec2::ZERO, vec2(300., 0.));
        for _ in 0..600 {
            speed = (speed + steer(vec2(400., 60.) - at, speed) * 300. / 60.).clamp_length_max(320.);
            at += speed / 60.;
        }
        assert!(at.distance(vec2(400., 60.)) < 10., "{at}");
    }

    #[test]
    fn a_leap_reads_its_point_and_fire() {
        assert!(matches!(parse("leap 10 -20"), Some(Step::Leap(p, false)) if p == vec2(10., -20.)));
        assert!(matches!(parse("leap 10 -20 fire"), Some(Step::Leap(_, true))));
        assert!(parse("leap 10").is_none());
    }

    #[test]
    fn a_loop_ends_on_a_named_objective() {
        assert!(matches!(parse("loop"), Some(Step::Loop)));
        assert!(matches!(parse("again PreventBombs"), Some(Step::Again(o)) if o == "PreventBombs"));
        assert!(parse("again").is_none());
    }

    #[test]
    fn a_thing_without_a_name_goes_by_its_brush_model() {
        assert!(called("lift", Some(4), "lift") && called("", Some(4), "*4"));
        assert!(!called("", Some(4), "*5") && !called("", None, "*4") && !called("", None, "*x") && !called("lift", Some(4), "door"));
    }

    #[test]
    fn a_take_step_goes_to_the_nearest() {
        assert!(matches!(parse("take weapon_x"), Some(Step::Take(class)) if class == "weapon_x") && parse("take").is_none());
        assert_eq!(nearest([Vec3::X * 90., Vec3::Y * 40.].into_iter(), Vec3::ZERO), Some(Vec3::Y * 40.));
        assert_eq!(nearest([].into_iter(), Vec3::ZERO), None);
    }

    #[test]
    fn a_fight_step_reads_what_ends_it() {
        assert!(matches!(parse("fight $Tube_Door 1 2 3 8"), Some(Step::Fight(name, at, r)) if name == "tube_door" && at == Vec3::new(1., 2., 3.) && r == 8.));
        assert!(parse("fight door").is_none());
    }

    #[test]
    fn a_shot_about_to_hit_is_stepped_away_from() {
        let feet = Vec3::ZERO;
        let (time, way) = threat(Vec3::new(400., 10., 50.), Vec3::new(-800., 0., 0.), feet).unwrap();
        assert!((time - 0.5).abs() < 0.01 && way.y < -0.99, "away from its path: {time} {way}");
        assert!(threat(Vec3::new(400., 100., 50.), Vec3::new(-800., 0., 0.), feet).is_none(), "passes by");
        assert!(threat(Vec3::new(-400., 0., 50.), Vec3::new(-800., 0., 0.), feet).is_none(), "gone by");
        assert!(threat(Vec3::new(4000., 0., 50.), Vec3::new(-800., 0., 0.), feet).is_none(), "far off");
        assert!(matches!(parse("dodge"), Some(Step::Dodge(r)) if r == 64.) && matches!(parse("dodge 0"), Some(Step::Dodge(0.))));
        assert!(matches!(parse("wary"), Some(Step::Wary(r)) if r == 1500.));
    }

    #[test]
    fn a_shoot_step_reads_its_names_and_time() {
        assert!(matches!(parse("shoot $Weapons engines 90"), Some(Step::Shoot(names, s)) if names == ["weapons", "engines"] && s == 90.));
        assert!(matches!(parse("fire 2 at 1 2 3"), Some(Step::Fire(2., 0, false, true, Some(at))) if at == Vec3::new(1., 2., 3.)));
        assert!(matches!(parse("fire 2 2 crouch"), Some(Step::Fire(2., 1, true, false, None))));
        assert!(matches!(parse("shoot node2"), Some(Step::Shoot(names, s)) if names == ["node2"] && s == 60.));
        assert!(parse("shoot 90").is_none() && parse("shoot").is_none());
        assert!(matches!(parse("fell $Guard1 guard2 20"), Some(Step::Fell(names, s)) if names == ["guard1", "guard2"] && s == 20.));
    }
}
