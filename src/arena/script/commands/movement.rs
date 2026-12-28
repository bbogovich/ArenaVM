//! Moving and turning things: moves, rotations, warps, paths and binding.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, vector, Reply};
use crate::arena::script::world::*;
use macroquad::prelude::*;

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    let moves = |d: f32, axis: Vec3| axis * d;
    Some(match name {
        "endpath" => {
            world.ents[id].follow = None;
            done
        }
        "time" => {
            world.ents[id].move_time = float(a).max(0.);
            done
        }
        "moveup" | "movedown" | "movenorth" | "movesouth" | "moveeast" | "movewest" => {
            let axis = match name {
                "moveup" => Vec3::Z,
                "movedown" => -Vec3::Z,
                "movenorth" => Vec3::Y,
                "movesouth" => -Vec3::Y,
                "moveeast" => Vec3::X,
                _ => -Vec3::X,
            };
            let distance = float(a);
            world.take_pending(id).0 += moves(distance, axis);
            done
        }
        "moveforward" | "movebackward" | "moveleft" | "moveright" => {
            let (forward, right, _) = rotation_vectors(world.ents[id].rotation);
            let direction = match name {
                "moveforward" => forward,
                "movebackward" => -forward,
                "moveright" => right,
                _ => -right,
            };
            let distance = float(a);
            world.take_pending(id).0 += direction * distance;
            done
        }
        "speed" | "radius" | "maxspeed" if world.ents[id].class == GRAVITY_POINT => {
            let keys = &mut world.ents[id].keys;
            keys.insert(name.to_owned(), float(a).to_string());
            keys.entry(ACTIVE.into()).or_insert_with(|| "1".into());
            done
        }
        // With every point after it on the path (gamex86.dll `0x10238fe0`, `0x10239060`).
        "activate" | "deactivate" if world.ents[id].class == GRAVITY_POINT => {
            for point in world.gravity_chain(id) {
                world.ents[point].keys.insert(ACTIVE.into(), if name == "activate" { "1" } else { "0" }.into());
            }
            done
        }
        "speed" if world.ents[id].camera.is_some() => {
            world.ents[id].camera_speed = Some(float(a));
            done
        }
        "speed" => {
            // Sets a motion's duration from the distance it is about to cover.
            let speed = float(a).max(0.001);
            let distance = world.ents[id].pending.map_or(0., |p| p.0.length());
            if distance > 0. {
                world.ents[id].move_time = distance / speed;
            } else {
                world.ents[id].pending_speed = Some(speed);
            }
            done
        }
        "moveto" | "movetopos" => {
            let goal = match a {
                Some(Value::Entity(other)) => world.ents.get(*other).map_or(Vec3::ZERO, |e| e.origin),
                other => vector(other),
            };
            // From where any move under way ends: a lift told again to go where it is going
            // doesn't go past.
            let origin = world.ents[id].destination();
            world.take_pending(id).0 = goal - origin;
            done
        }
        "rotatexup" | "rotatexdown" | "rotateyup" | "rotateydown" | "rotatezup" | "rotatezdown" => {
            // The entity's own angles change, as its `angles` key would: pitch (x) and roll
            // (z) turn it about its own axes, not the world's.
            let degrees = float(a) * if name.ends_with("up") { 1. } else { -1. };
            let pending = world.take_pending(id);
            match &name[6..7] {
                "x" => pending.1.x += degrees,
                "y" => pending.1.y += degrees,
                _ => pending.1.z += degrees,
            }
            done
        }
        // To an angle, the short way round (assumed).
        "rotateyupto" | "rotateto" => {
            let now = script_angles(turned_by(world.ents[id].rotation, Vec3::ZERO));
            let goal = if name == "rotateto" { vector(a) } else { vec3(now.x, float(a), now.z) };
            let short = |d: f32| (d + 180.).rem_euclid(360.) - 180.;
            let by = goal - now;
            world.take_pending(id).1 += vec3(short(by.x), short(by.y), short(by.z));
            done
        }
        "rotatex" => {
            world.ents[id].spin.x = float(a);
            done
        }
        "rotatey" => {
            world.ents[id].spin.y = float(a);
            done
        }
        "rotatez" => {
            world.ents[id].spin.z = float(a);
            done
        }
        "origin" | "warp" => {
            if name == "origin" && args.is_empty() {
                return Some(Reply::Value(Value::Vector(world.ents[id].origin)));
            }
            let goal = vector(a);
            if id == world.player {
                world.player_warp = Some(goal);
            } else {
                world.ents[id].origin = goal;
                world.collision_dirty = true;
            }
            done
        }
        // At once, whatever move is under way (gamex86.dll `0x102e0388`). Only the tripwire
        // script asks for it, at the end of a track; the game's own tracks are all loops.
        "jumpto" => {
            let goal = match a {
                Some(Value::Vector(at)) => Some(*at),
                other => world.entity_arg(other).map(|e| world.ents[e].origin),
            };
            if let Some(goal) = goal {
                let ent = &mut world.ents[id];
                (ent.origin, ent.motion, ent.pending) = (goal, None, None);
                world.collision_dirty = true;
            }
            done
        }
        "warpto" => {
            if let Some(goal) = world.entity_arg(a).map(|other| world.ents[other].origin) {
                if id == world.player {
                    world.player_warp = Some(goal);
                } else {
                    world.ents[id].origin = goal;
                    world.collision_dirty = true;
                }
            }
            done
        }
        "angles" | "angle" => {
            let angles = if name == "angle" { vec3(0., float(a), 0.) } else { vector(a) };
            if !matches!(world.ents[id].class.as_str(), "player" | "cam") {
                world.ents[id].rotation = Quat::from_rotation_z(angles.y.to_radians())
                    * Quat::from_rotation_y(angles.x.to_radians())
                    * Quat::from_rotation_x(angles.z.to_radians());
            }
            if world.ents[id].class == "camera_path" {
                world.ents[id].keys.insert("angles".into(), format!("{} {} {}", angles.x, angles.y, angles.z));
            }
            done
        }
        "getorigin" => Reply::Value(Value::Vector(world.ents[id].origin)),
        // The player's body is turned as they look, but doesn't tilt.
        "getangles" if id == world.player => {
            let ahead = world.arsenal.forward;
            Reply::Value(Value::Vector(vec3(0., ahead.y.atan2(ahead.x).to_degrees().rem_euclid(360.), 0.)))
        }
        // `turn yaw time`: by this much. Every script gives no time, so it's done at once.
        "turn" if id == world.player => {
            let ahead = world.arsenal.forward;
            let pitch = -ahead.z.clamp(-1., 1.).asin().to_degrees();
            world.player_turn = Some((pitch, ahead.y.atan2(ahead.x).to_degrees() + float(a)));
            done
        }
        "getvelocity" => {
            let e = &world.ents[id];
            Reply::Value(Value::Vector(e.actor.as_ref().and_then(|a| a.thrown).unwrap_or(e.velocity)))
        }
        // A living character flies off at it until it lands.
        "setvelocity" => {
            if let Some(actor) = &mut world.ents[id].actor {
                actor.thrown = Some(vector(a));
            }
            done
        }
        "getangles" => Reply::Value(Value::Vector(script_angles(world.ents[id].rotation))),
        "bind" => {
            if let Some(parent) = world.entity_arg(a) {
                let offset = world.ents[parent].rotation.inverse() * (world.ents[id].origin - world.ents[parent].origin);
                world.ents[id].bound = Some((parent, offset));
                world.ents[id].bound_turn = world.ents[parent].rotation;
            }
            done
        }
        // `attach parent bone`: it hangs from the bone, turning with it, and shows only while the
        // parent does (gamex86.dll `0x101d66c0`; the offsets, which no script gives, aren't
        // read). It stops being solid.
        "attach" => {
            if let Some(parent) = world.entity_arg(a) {
                world.ents[id].bound = Some((parent, Vec3::ZERO));
                world.ents[id].bound_bone = Some(text(args.get(1)));
                world.ents[id].solid = false;
                world.collision_dirty = true;
            }
            done
        }
        "unbind" => {
            world.ents[id].bound = None;
            done
        }
        "followpath" if world.ents[id].on_rails() => {
            if let Some(path) = world.entity_arg(a) {
                if world.ents[path].path.is_empty() {
                    world.ents[path].path = world.chain_nodes(path);
                }
                // The other word it takes, a time to start from, no script gives.
                let said = |word: &str| args.iter().skip(1).any(|v| text(Some(v)).eq_ignore_ascii_case(word));
                let turning = if said("ignoreangles") {
                    Turning::Kept
                } else if said("normalangles") {
                    Turning::Ahead
                } else {
                    Turning::Path
                };
                world.ents[id].follow = Some(Following { rig: CameraRig::new(path), turning, round: said("loop") });
            }
            done
        }
        _ => return None,
    })
}

pub(super) fn rotation_vectors(rotation: Quat) -> (Vec3, Vec3, Vec3) {
    (rotation * Vec3::X, rotation * -Vec3::Y, rotation * Vec3::Z)
}

/// A rotation as a script reads it with `getAngles`: pitch, yaw and roll in degrees from 0 to
/// 360. Scripts rely on the range: m4l1a's falling brace turns until its roll is below 350.
fn script_angles(rotation: Quat) -> Vec3 {
    let (z, y, x) = rotation.to_euler(EulerRot::ZYX);
    let wrap = |r: f32| {
        let d = r.to_degrees().rem_euclid(360.);
        if d >= 359.9995 { 0. } else { d }
    };
    vec3(wrap(y), wrap(z), wrap(x))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{ent, world};

    #[test]
    fn a_second_moveto_on_the_way_does_not_overshoot() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let lift = w.add(ent("lift"));
        w.ents[lift].move_time = 2.;
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(lift), "moveto", &[Value::Vector(vec3(0., 0., -100.))]);
        w.tick(0.1, Vec3::ZERO, false);
        w.tick(1., Vec3::ZERO, false);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(lift), "moveto", &[Value::Vector(vec3(0., 0., -100.))]);
        for _ in 0..50 {
            w.tick(0.1, Vec3::ZERO, false);
        }
        assert_eq!(w.ents[lift].origin, vec3(0., 0., -100.));
    }
    #[test]
    fn a_thing_told_to_jump_is_there_at_once_with_what_is_bound_to_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let track = w.add(ent("track"));
        let wire = w.add(ent("wire"));
        w.ents[wire].bound = Some((track, vec3(0., 0., 8.)));
        let start = w.add(ent("start"));
        w.ents[start].origin = vec3(100., 0., 0.);
        let mut run = |w: &mut World, name: &str, a: Value| {
            Binding { world: w, assets: &mut assets }.command(None, Some(track), name, &[a]);
            w.tick(0.05, Vec3::ZERO, false);
        };
        run(&mut w, "moveto", Value::Vector(vec3(-500., 0., 0.)));
        run(&mut w, "jumpto", Value::Str("$start".into()));
        assert_eq!((w.ents[track].origin, w.ents[wire].origin), (vec3(100., 0., 0.), vec3(100., 0., 8.)));
        assert!(!w.busy(track), "the move under way is over");
    }
    #[test]
    fn a_thing_follows_a_path_to_its_end_and_a_trigger_breaks_when_shot() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut a = ent("a");
        a.target = "b".into();
        let a = w.add(a);
        let mut b = ent("b");
        b.start_origin = vec3(100., 0., 0.);
        w.add(b);
        let skeet = w.add(ent("skeet"));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(skeet), "followpath", &[Value::Entity(a)]);
        w.tick(1.5, Vec3::ZERO, false);
        assert!((w.ents[skeet].origin.x - 50.).abs() < 1., "half way at 1.5 s: {}", w.ents[skeet].origin);
        assert!(w.busy(skeet));
        // It is done a step before the curve is, five sixths of the way into its last node.
        w.tick(0.55, Vec3::ZERO, false);
        assert!(!w.busy(skeet) && (w.ents[skeet].origin.x - 84.6).abs() < 2., "{}", w.ents[skeet].origin);
        // A crack: a trigger that goes off when destroyed, removing what it kills.
        let crack = w.add(ent("crack"));
        let mut t = ent("");
        t.class = "trigger_once".into();
        t.thread = "counted".into();
        t.volume = Some((Vec3::splat(-10.), Vec3::splat(10.)));
        t.durability = Some(25.);
        t.keys.insert("triggerondeath".into(), "1".into());
        t.keys.insert("killtarget".into(), "crack".into());
        let t = w.add(t);
        w.tick(0.1, Vec3::ZERO, false);
        assert!(w.take_threads().is_empty(), "standing in it does nothing");
        w.hurt(t, 30., Some(0));
        assert_eq!(w.take_threads()[0].0, "counted");
        assert!(w.ents[crack].removed && w.ents[t].removed);
    }
    #[test]
    fn a_thing_on_a_path_turns_as_its_script_asks() {
        let mut assets = crate::assets::Assets::fixture();
        // (words, heading half a second in and a second later, where it is after two and a half)
        for (words, first, later, end) in [(&[][..], 180., 180., 84.6), (&["normalangles"], 0., 0., 84.6), (&["ignoreangles"], 30., 30., 84.6), (&["loop", "normalangles"], 180., 0., 50.)] {
            let mut w = world();
            let mut nodes = [ent("a"), ent("b")];
            nodes[0].target = "b".into();
            nodes[1].start_origin = vec3(100., 0., 0.);
            nodes[1].keys.insert("thread".into(), "there".into());
            for n in &mut nodes {
                n.keys.insert("angles".into(), "0 180 0".into());
            }
            let [a, b] = nodes.map(|n| w.add(n));
            let mut ship = ent("ship");
            ship.class = "script_origin".into();
            ship.rotation = turn(vec3(0., 30., 0.));
            let ship = w.add(ship);
            let _ = b;
            let args = std::iter::once(Value::Entity(a)).chain(words.iter().map(|s| Value::Str((*s).into()))).collect::<Vec<_>>();
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(ship), "followpath", &args);
            let mut go = |w: &mut World, to: f32| {
                while w.time < to - 0.01 {
                    w.tick(0.05, Vec3::ZERO, false);
                }
                let ahead = w.ents[ship].rotation * Vec3::X;
                ahead.y.atan2(ahead.x).to_degrees()
            };
            let near = |a: f32, b: f32| ((a - b + 540.).rem_euclid(360.) - 180.).abs() < 1.;
            let (one, two) = (go(&mut w, 0.5), go(&mut w, 1.5));
            assert!(near(one, first) && near(two, later), "{words:?}: {one} {two}");
            go(&mut w, 2.5);
            assert!((w.ents[ship].origin.x - end).abs() < 6., "{words:?}: {}", w.ents[ship].origin);
            assert_eq!(w.take_threads().iter().filter(|t| t.0 == "there").count(), 1, "{words:?}");
        }
    }
    #[test]
    fn scripts_read_angles_from_0_to_360() {
        let a = script_angles(Quat::from_rotation_x(-5f32.to_radians()));
        assert!((a.z - 355.).abs() < 0.01 && a.x == 0. && a.y == 0., "{a}");
        let a = script_angles(Quat::from_rotation_z(-90f32.to_radians()));
        assert!((a.y - 270.).abs() < 0.01, "{a}");
    }
    #[test]
    fn a_gravity_point_draws_the_player_only_while_it_works() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut e = ent("sucker");
        e.class = GRAVITY_POINT.into();
        for (k, v) in [("spawnflags", "5"), ("speed", "100"), ("radius", "384")] {
            e.keys.insert(k.into(), v.into());
        }
        let hole = w.add(e);
        let empty = crate::collision::World::fixture(&[]);
        let pulled = |w: &World, from: f32| {
            let mut v = Vec3::ZERO;
            for _ in 0..20 {
                crate::traversal::current::draw(&w.gravity_paths(|_| false), &empty, vec3(from, 0., 0.), &mut v, 0.05);
            }
            v
        };
        let mut run = |w: &mut World, name: &str, a: &[Value]| {
            Binding { world: w, assets: &mut assets }.command(None, Some(hole), name, a);
        };
        assert_eq!(pulled(&w, 300.), vec3(-200., 0., 0.), "towards it, up to its top speed");
        assert_eq!(pulled(&w, 400.), Vec3::ZERO, "out of its reach");
        run(&mut w, "deactivate", &[]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "activate", &[]);
        run(&mut w, "radius", &[Value::Float(0.)]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "radius", &[Value::Float(1024.)]);
        assert_eq!(pulled(&w, 1000.), vec3(-200., 0., 0.));
        // As an older save has it, then as a script next sets it.
        w.ents[hole].keys.remove(ACTIVE);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
        run(&mut w, "radius", &[Value::Float(666.)]);
        assert_eq!(pulled(&w, 300.), vec3(-200., 0., 0.));
        run(&mut w, "remove", &[]);
        assert_eq!(pulled(&w, 300.), Vec3::ZERO);
    }
}
