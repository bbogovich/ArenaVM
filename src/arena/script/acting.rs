//! Commands that act on a character or an animated prop, and the running of them each frame:
//! clips, walking, facing, speech and faces, and armature cinematics.
mod bodies;
mod carrying;
mod cinematics;
mod clip_events;
mod commands;
mod harm;
pub(super) mod pushing;
mod speaking;
mod spawning;
#[cfg(test)]
mod minds_tests;
#[cfg(test)]
mod moving_tests;
#[cfg(test)]
mod testing;

use super::world::{Binding, World};
use crate::arena::actors::Actor;
use crate::arena::actors::rig::ClipEvent;
use crate::arena::actors;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::Host;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use bodies::hang;
use carrying::{carry_attached, carry_weapon, drop_loose};
use cinematics::tick_cinematic;
use clip_events::{apply_event, end_clip_loop, said_to_itself};
use pushing::{PERSONAL_SPACE, crowds, push_aside, pushed_by_triggers};
use spawning::run_spawners;
pub use bodies::{give_body, place_cast, rig_for, show_prop, spawned, spawned_by_file, change_body};
pub use carrying::{weapon_info, Weapon};
pub use cinematics::CinRun;
pub use commands::{busy, clip_wait, command};
pub(super) use harm::{NO_SCRIPT_HARM, WENT_OFF};
pub use speaking::say_from;
pub(super) use speaking::{call_out, say};
pub use spawning::{end_player_stand_in, make_player_stand_in, spawn_from, tick_player_body};

// The tests name these from where they stood.
#[cfg(test)]
use super::{arsenal, brain, vm};

/// Where a skinned character is checked against the floor.
const BODY_CENTER: Vec3 = vec3(0., 0., 40.);
const BODY_HALF: Vec3 = vec3(14., 14., 38.);

/// The box a character moves about in: its middle and half its size. One its definition makes lower
/// than a person (`setsize`, a lurker's 48) is that low, or it would be stuck under a ceiling it has
/// room below; the width, and the height of taller ones, stay a person's.
fn body_box(actor: &Actor) -> (Vec3, Vec3) {
    let gap = BODY_CENTER.z - BODY_HALF.z;
    let top = BODY_CENTER.z + BODY_HALF.z;
    let top = actor.height.map_or(top, |height| height.clamp(gap + 8., top));
    let half = 0.5 * (top - gap);
    (Vec3::Z * (gap + half), BODY_HALF.with_z(half))
}

/// How fast a character left in the air falls, units a second (assumed).
const FALL_SPEED: f32 = 600.;

/// Beyond this a character is not worth skinning.
const DRAW_DISTANCE: f32 = 6000.;

/// How a character keeps its `addcustomthread` threads, among its keys.
pub const CUSTOM_THREAD: &str = "customthread:";

/// How a spawner keeps the commands it will give what it spawns, among its keys.
pub const SPAWN_KEY: &str = "spawnkey:";

/// One line for each character near a point: for reading what the AI is doing.
pub fn report(world: &World, near: Vec3) -> Vec<String> {
    let mut lines = Vec::new();
    for (id, e) in world.ents.iter().enumerate() {
        let Some(actor) = &e.actor else { continue };
        if e.removed || !actor.rig.is_actor() || e.origin.distance(near) > 2000. {
            continue;
        }
        let clip = actor.body.as_ref().map_or("-", |t| t.name.as_str());
        let torso = actor.torso.as_ref().map_or("-", |t| t.name.as_str());
        let enemy = actor.brain.as_ref().and_then(|b| b.enemy);
        let state = actor.brain.as_ref().map_or(String::new(), |b| {
            let name = |l: &Option<super::brain::Layer>| -> String {
                l.as_ref().map_or("-".into(), |l| l.map.states[l.state].name.clone())
            };
            format!("{}/{} {}", name(&b.master), name(&b.package), b.behavior_name())
        });
        lines.push(format!(
            "{id:>4} {:<20} {:<8} hp {:>4.0} {} ai {} {:>6.0} {:>6.0} {:>5.0} body {clip} torso {torso} state {state} enemy {:?} weapon {}{}",
            e.name,
            actor.actor_type,
            actor.health,
            if e.hidden { "hidden" } else { "shown " },
            actor.ai,
            e.origin.x,
            e.origin.y,
            e.origin.z,
            enemy,
            actor.weapon,
            if actor.walk.is_some() { " walking" } else { "" },
        ));
    }
    lines
}

/// Move, turn, animate and skin every character.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32) {
    if let Some(solid) = solid {
        solid.bodies_off.set(true);
        solid.for_characters(true);
    }
    tick_all(world, assets, solid, camera, dt);
    super::fighters::tick(world, assets, solid);
    super::following::tick(world);
    super::stepping_back::tick(world, solid);
    super::healing::tick(world, solid);
    super::yielding::tick(world, solid, dt);
    super::leaving::tick(world, camera);
    super::turrets::tick(world, assets, solid, dt);
    super::figures::tick(world, solid, dt);
    if let Some(solid) = solid {
        solid.bodies_off.set(false);
        solid.for_characters(false);
    }
}

fn tick_all(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32) {
    tick_cinematic(world, assets);
    for (effect, at) in std::mem::take(&mut world.bursts) {
        super::fx::burst(world, assets, &effect, at, Vec3::Z);
    }
    super::fx::wreck::tick(world, assets);
        super::fx::debris::tick(world, assets);
    for shield in std::mem::take(&mut world.shields) {
        super::fx::shield(world, shield);
    }
    for (means, at, toward) in std::mem::take(&mut world.reflections) {
        let start = world.rules.files.reflection;
        let named = |kind: &str| start.and_then(|start| world.gameplay.object(&format!("{start}{kind}"))).and_then(|o| o.text("ModelName")).map(str::to_owned);
        if let Some(effect) = named(&means).or_else(|| named("default")) {
            super::fx::burst(world, assets, &effect, at, toward);
        }
    }
    run_spawners(world, assets, solid);
    super::arsenal::tick_flying(world, assets, solid, dt);
    world.hear_noises();
    super::arsenal::tick_pickups(world, assets);
    for (id, clip) in std::mem::take(&mut world.deaths) {
        let mut length = 0.;
        if let (Some(actor), Some(clip)) = (&mut world.ents[id].actor, clip) {
            actor.play(assets, &clip, false);
            length = actor.clip_length(assets, &clip).unwrap_or(0.);
        }
        super::remains::begin(world, assets, id, length);
    }
    let now = world.time;
    world.tracers.retain(|t| t.2 > now);
    let asked = world.remark_for_all.take();
    for id in 0..world.ents.len() {
        let Some(mut actor) = world.ents[id].actor.take() else { continue };
        if world.ents[id].removed {
            // What it held goes with it.
            if let Some(held) = actor.carried.take() {
                world.ents[held].removed = true;
            }
            actor.attached.clear();
            continue;
        }
        if let Some(context) = asked.filter(|_| actor.health > 0.) {
            super::talk::remark(world, assets, id, &mut actor, context);
        }
        super::talk::tick(world, assets, id, &mut actor);
        super::brain::think(world, assets, solid, id, &mut actor);
        let events = think(world, assets, solid, id, &mut actor, dt);
        for event in &events {
            apply_event(world, assets, id, &mut actor, solid, event);
        }
        if actor.stream.is_some() {
            super::brain::stream(world, assets, solid, id, &mut actor);
        }
        end_clip_loop(world, id, &mut actor);
        let e = &world.ents[id];
        let (origin, rotation, hidden) = (e.origin, e.rotation, e.hidden);
        let look = actor.head_target.and_then(|t| world.ents.get(t)).map(|target| {
            let raise = if target.class == "player" { crate::games::active().eye } else { 64. };
            rotation.inverse() * (target.origin + Vec3::Z * raise - origin)
        });
        let draw = !hidden && origin.distance(camera) < DRAW_DISTANCE;
        // ARENAVM_TRACE_FACE=<targetname>: print that character's face shapes as they change.
        if std::env::var("ARENAVM_TRACE_FACE").is_ok_and(|n| n.eq_ignore_ascii_case(&world.ents[id].name)) {
            println!("face {:7.2} {} at {:.0} draw {draw} {}", world.time, world.ents[id].name, world.ents[id].origin, actor.face_report());
            if std::env::var_os("ARENAVM_TRACE_SHAPES").is_some() {
                actor.shape_report().iter().for_each(|line| println!("shape {line}"));
            }
        }
        actor.skin(look, dt, draw);
        carry_weapon(world, assets, id, &mut actor, origin, rotation, hidden, draw);
        carry_attached(world, assets, id, &mut actor, hidden || !draw);
        world.ents[id].actor = Some(actor);
    }
    for (id, command, args) in std::mem::take(&mut world.clip_commands) {
        let args = args.iter().map(|a| a.trim_matches('"')).map(|a| a.parse().map_or_else(|_| Value::Str(a.to_owned()), Value::Float)).collect::<Vec<_>>();
        let _ = Binding { world, assets }.command(None, Some(id), &command, &args);
    }
    for (effect, at, toward, size) in std::mem::take(&mut world.spurts) {
        super::fx::burst_sized(world, assets, &effect, at, toward, size);
    }
    for e in world.ents.iter_mut().filter(|e| e.over_at.is_some_and(|t| t < world.time)) {
        e.removed = true;
    }
    super::remains::tick(world, assets);
    drop_loose(world);
    hang(world);
    push_aside(world, solid, dt);
    pushed_by_triggers(world, solid, dt);
    measure_beams(world, solid);
    super::fx::tick(world, solid, dt);
}

/// Measure the lines scripts ask about, and drop those they have stopped asking about.
fn measure_beams(world: &mut World, solid: Option<&Solid>) {
    let mut beams = std::mem::take(&mut world.beams);
    beams.retain(|(id, _), beam| world.time - beam.asked < 2. && !world.ents[*id].removed);
    for ((id, tag), beam) in &mut beams {
        let frame = super::fx::tag_frame(world, *id, world.ents[*id].actor.as_deref(), tag);
        let ahead = frame.axes * Vec3::X;
        beam.hits = super::arsenal::meets_first(world, solid, frame.at, ahead, beam.length, beam.target, *id);
    }
    world.beams = beams;
}

/// How far short of its goal a walk used to end, at most: a frame's step at a run, in the longest
/// frame there is.
const OLD_SHORTFALL: f32 = 16.;

/// For a game saved when a walk still ended up to a frame's step short of its goal. A character
/// that scripts move and that stands so near a node was sent there (assumed: a save doesn't tell),
/// and goes the rest of the way as one the player had kept off it does (`go_on`).
pub(super) fn finish_walks(world: &mut World) {
    let nodes: Vec<Vec3> = world.nav.nodes.iter().map(|n| n.origin).collect();
    for e in &mut world.ents {
        let (at, gone) = (e.origin, e.hidden || e.removed || !e.solid || e.bound.is_some());
        let Some(actor) = e.actor.as_mut().filter(|_| !gone && at != e.start_origin) else { continue };
        if actor.ai || actor.health <= 0. || actor.walk.is_some() || actor.short.is_some() || !actor.rig.is_actor() {
            continue;
        }
        let off = |n: &Vec3| (*n - at).truncate().length();
        let nearest = nodes.iter().filter(|n| (n.z - at.z).abs() <= 32.).min_by(|a, b| off(a).total_cmp(&off(b)));
        if let Some(end) = nearest.copied().filter(|n| off(n) > 4. && off(n) <= OLD_SHORTFALL) {
            actor.short = Some(actors::Short { end, clip: "walk".into(), at, facing: None });
        }
    }
}

/// A character the player kept off a node goes the rest of the way once they are out of it: when
/// it is at rest where it stopped, and nothing else has it move. Then it stands as it stood.
fn go_on(world: &World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor) {
    let Some(mut short) = actor.short.take() else { return };
    let e = &world.ents[id];
    if let Some(walk) = &actor.walk {
        // Its own way there, or another it has since been sent, which ends this one.
        if short.facing.is_none() || walk.path.back() != Some(&short.end) {
            return;
        }
        if !walk.failed {
            actor.short = Some(actors::Short { at: e.origin, ..short });
            return;
        }
        actor.walk = None;
        actor.rest(assets);
        actor.turn = short.facing;
        return;
    }
    if let Some(facing) = short.facing.take() {
        actor.turn = actor.turn.or(Some(facing));
    }
    let left = (short.end - e.origin).truncate();
    if actor.health <= 0. || left.length() <= 4. || e.origin.truncate().distance(short.at.truncate()) > 1. {
        return;
    }
    let rest = actor.hold.clone().or_else(|| actor.rest_clip()).map(|clip| clip.to_ascii_lowercase());
    let resting = !actor.held() && actor.body.as_ref().is_some_and(|t| t.looping && Some(&t.name) == rest.as_ref());
    let sent = actor.brain.as_ref().is_some_and(|b| b.on_its_way());
    let held = e.hidden || e.bound.is_some() || world.moved_by_script(id) || actor.thrown.is_some() || actor.drift.is_some() || actor.turn.is_some();
    // Where the way there comes nearest the player.
    let player = world.ents[world.player].origin;
    let along = (player - e.origin).truncate().dot(left) / left.length_squared();
    let nearest = e.origin + (left * along.clamp(0., 1.)).extend(0.);
    if resting && !sent && !held && !crowds(e.origin, nearest, player) && solid.is_none_or(|s| actors::nav::Nav::clear(s, e.origin, short.end)) {
        short.facing = Some(actor.facing);
        actor.walk = Some(actors::Walk { path: [short.end].into(), clip: short.clip.clone(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
    }
    actor.short = Some(short);
}

fn think(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor, dt: f32) -> Vec<ClipEvent> {
    // A hidden character's clips run on, or a machine waiting for one to end would wait for ever.
    // Of its events only those that say what becomes of it count, as a lurker blown apart hides at
    // once and is removed a frame on, and m9l2's scene shows a character its clip hid; what would be
    // seen or heard is dropped (assumed).
    let mut events = actor.advance(dt);
    if world.ents[id].hidden {
        events.retain(|e| said_to_itself(&e.command));
    }
    let origin = world.ents[id].origin;
    let (body_middle, body_half) = body_box(actor);
    let mut arrived = false;
    let speed = actor.body.as_ref().map_or(0., |t| actors::rig::travel_speed(&t.animation));
    if let Some(walk) = &mut actor.walk {
        let speed = if speed > 1. { speed } else { 90. };
        let step = speed * dt;
        let careful = walk.careful;
        // It passes the places on its way within a step, and ends on the last one itself, however
        // long the frame: stopped a step short of the panel beside his door, 11 units in a slow
        // frame, m6-deck8's Tuvok left the player too little room to pass, and he can't be pushed.
        let near = step.max(4.);
        while walk.path.len() > 1 && (walk.path[0] - origin).truncate().length() <= near {
            walk.path.pop_front();
        }
        match walk.path.front() {
            Some(next) => {
                let d = (*next - origin).truncate();
                let enemy = actor.brain.as_ref().and_then(|b| b.enemy).filter(|_| walk.faces_enemy);
                let ahead = enemy.map_or(d, |e| (world.stance(e) - origin).truncate());
                // Its last step, when that is what this is; the last little way doesn't turn it.
                let left = d.length();
                let last = walk.path.len() == 1 && left <= near;
                if left > 4. {
                    let want = ahead.y.atan2(ahead.x).to_degrees();
                    actor.facing = actors::turn_towards(actor.facing, want, actors::turn_rate_for(actor.turn_speed) * dt);
                }
                let mut moved = if left <= step { origin + d.extend(0.) } else { origin + (d.normalize_or_zero() * step).extend(0.) };
                let mut there = last && left <= step;
                if careful {
                    // Doors take a moment to open, so stop and wait before calling it blocked.
                    let blocked = solid.is_some_and(|s| {
                        let (middle, half) = actors::nav::STEP_BODY;
                        s.sweep(origin + middle, moved + middle, half).fraction < 1.
                    });
                    // The player is a body in the way too: a character's own walk never takes it
                    // into the player. One walking to where the player stands (following, closing
                    // in, a node the player is on) is there; anyone else waits for the way to clear.
                    let player = world.ents[world.player].origin;
                    let crowding = crowds(origin, moved, player);
                    if crowding && walk.path.back().is_some_and(|end| end.truncate().distance(player.truncate()) < PERSONAL_SPACE * 2.) {
                        arrived = true;
                        // Short of a node, it goes the rest of the way once the player lets it:
                        // m6-deck8's Tuvok stood for good in the doorway he was to stand beside.
                        let end = walk.path.back().copied().filter(|end| world.nav.nodes.iter().any(|n| n.origin == *end));
                        let facing = actor.short.as_ref().and_then(|s| s.facing);
                        actor.short = end.map(|end| actors::Short { end, clip: walk.clip.clone(), at: origin, facing });
                        moved = origin;
                    } else if blocked && last {
                        // As near as it can come.
                        there = true;
                        moved = origin;
                    } else if blocked || crowding {
                        // ARENAVM_TRACE_WALK: print what holds a walker up, once it has for a second.
                        if walk.stalled < 1. && walk.stalled + dt >= 1. && std::env::var_os("ARENAVM_TRACE_WALK").is_some() {
                            let ahead = d.normalize_or_zero().extend(0.) * 16.;
                            let points = (24..80).step_by(8).flat_map(|z| [0., 1.].map(|n| origin + ahead * n + Vec3::Z * z as f32)).collect::<Vec<_>>();
                            let (middle, half) = actors::nav::STEP_BODY;
                            let inside = solid.is_some_and(|s| s.sweep(origin + middle, origin + middle, half).start_solid);
                            println!("walk {:7.2} #{id} {} held at {origin:.0} going to {next:.0}: {} in the way: {:?}", world.time, world.ents[id].name, if crowding { "the player" } else if inside { "something solid it stands in" } else { "something solid" }, world.solid_at(&points));
                        }
                        walk.stalled += dt;
                        walk.failed = walk.stalled > 2.;
                        moved = origin;
                    } else {
                        walk.stalled = 0.;
                    }
                }
                // Scripted walks are trusted to be clear; they only follow the floor.
                match solid.and_then(|s| s.actor_footing(moved, body_middle, body_half, 32.)) {
                    Some(feet) => moved = feet,
                    None => moved.z += (next.z - moved.z).clamp(-step, step),
                }
                world.ents[id].origin = moved;
                if there && !arrived {
                    arrived = true;
                    // The rest of the way to a node it was kept off is behind it: it stands as it did.
                    if let Some(facing) = actor.short.take().and_then(|s| s.facing) {
                        actor.turn = Some(facing);
                    }
                }
            }
            None => arrived = true,
        }
    }
    if arrived {
        actor.walk = None;
        actor.rest(assets);
    }
    go_on(world, assets, solid, id, actor);
    let held = world.ents[id].bound.is_some() || world.moved_by_script(id);
    if let (Some(drift), None, Some(track), false) = (actor.drift, &actor.walk, &actor.body, held) {
        let way = match drift {
            actors::Drift::Clip if track.done() && !track.looping => Vec2::ZERO,
            actors::Drift::Clip => Vec2::from_angle(actor.facing.to_radians()).rotate(actors::rig::travel(&track.animation).truncate()),
            actors::Drift::Heading(heading) => Vec2::from_angle(heading.to_radians()) * speed,
        };
        let to = origin + (way * dt).extend(0.);
        let (middle, half) = actors::nav::STEP_BODY;
        let blocked = solid.is_some_and(|s| s.sweep(origin + middle, to + middle, half).fraction < 1.) || crowds(origin, to, world.ents[world.player].origin);
        if !blocked {
            // Not off an edge: only where there is floor within a step.
            let feet = solid.map_or(Some(to), |s| s.actor_footing(to, body_middle, body_half, 32.));
            if let Some(feet) = feet {
                world.ents[id].origin = feet;
            }
        }
    }
    // A walker held up stands still rather than walking on the spot, and walks again when it can.
    if let Some(walk) = &actor.walk {
        let clip = walk.clip.to_ascii_lowercase();
        let walking = actor.body.as_ref().is_some_and(|t| t.name == clip);
        let waiting = walk.careful && walk.stalled > 0.;
        if waiting && walking {
            actor.rest(assets);
        } else if !waiting && !walking && walk.careful {
            let clip = walk.clip.clone();
            actor.play(assets, &clip, true);
        }
    }
    // A character left in the air with its AI on, as a flying creature that lands where its
    // flight ended (m4l1a's swarm), falls to the floor at FALL_SPEED (assumed); one a script
    // holds (bound, moving, walking) or with its AI off stays where it is put, and so does one that can `fly` (m11l3b's serpent).
    // One still standing where it started, on a brush that isn't solid, keeps that footing: see `held_since_the_start`.
    let e = &world.ents[id];
    if actor.ai && !actor.flag("fly") && actor.brain.is_some() && actor.walk.is_none() && actor.thrown.is_none() && e.bound.is_none() && !world.moved_by_script(id) && !e.hidden && actor.health > 0. {
        if let Some(solid) = solid {
            let drop = FALL_SPEED * dt;
            // Only towards a floor: with none below (a void, a test's open space) it stays.
            let floor = solid.sweep(origin + body_middle, origin + body_middle - Vec3::Z * 4096., body_half).fraction < 1.;
            if floor && solid.actor_footing(origin, body_middle, body_half, 2.).is_none() && !world.held_since_the_start(id) {
                let below = origin - Vec3::Z * drop;
                let trace = solid.sweep(origin + body_middle, below + body_middle, body_half);
                if !trace.start_solid {
                    world.ents[id].origin = origin.lerp(below, trace.fraction);
                }
            }
        }
    }
    if let Some(want) = actor.turn {
        actor.facing = actors::turn_towards(actor.facing, want, actors::turn_rate_for(actor.turn_speed) * dt);
        // Angles past 180 (`turntoangle 280`) are the same heading as their negative.
        let off = (actors::turn_towards(actor.facing, want, 1.) - want).rem_euclid(360.);
        if off.min(360. - off) < 0.5 {
            actor.facing = want;
            actor.turn = None;
        }
    }
    if actor.walk.is_some() || actor.turn.is_some() {
        world.ents[id].rotation = Quat::from_rotation_z(actor.facing.to_radians());
    }
    events
}
