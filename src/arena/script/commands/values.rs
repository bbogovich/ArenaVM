//! The script's own values: variables, the settings it may read, and vector arithmetic.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, vector, Reply};
use super::movement::rotation_vectors;
use macroquad::prelude::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // Settings scripts read: only the skill level is known to them.
        "getcvarfloat" | "getcvarint" | "getcvar" => {
            let skill = text(a).eq_ignore_ascii_case("skill");
            Reply::Value(match name {
                "getcvar" => Value::Str(if skill { format!("{}", world.skill) } else { String::new() }),
                _ => Value::Float(if skill { world.skill } else { 0. }),
            })
        }
        "doesvarexist" => {
            let (vars, key) = world.vars(&text(a));
            Reply::Value(Value::Float(vars.contains_key(&key) as i32 as f32))
        }
        "sqrt" => Reply::Value(Value::Float(float(a).max(0.).sqrt())),
        "vectortostring" => Reply::Value(Value::Str(text(a))),
        "vectorforward" => {
            let angles = vector(a);
            Reply::Value(Value::Vector(angle_vectors(angles).0))
        }
        "vectorright" => Reply::Value(Value::Vector(angle_vectors(vector(a)).1)),
        "vectorup" => Reply::Value(Value::Vector(angle_vectors(vector(a)).2)),
        "vectorscale" => Reply::Value(Value::Vector(vector(a) * float(args.get(1)))),
        "vectornormalize" => Reply::Value(Value::Vector(vector(a).normalize_or_zero())),
        "vectorlength" => Reply::Value(Value::Float(vector(a).length())),
        "vectordot" => Reply::Value(Value::Float(vector(a).dot(vector(args.get(1))))),
        "vectorcross" => Reply::Value(Value::Vector(vector(a).cross(vector(args.get(1))))),
        "setfloatvar" | "setstringvar" | "setvectorvar" => {
            let (vars, key) = world.vars(&text(a));
            vars.insert(key, args.get(1).cloned().unwrap_or(Value::Null));
            done
        }
        "getfloatvar" | "getstringvar" | "getvectorvar" => {
            let fallback = match name {
                "getstringvar" => Value::Str(String::new()),
                "getvectorvar" => Value::Vector(Vec3::ZERO),
                _ => Value::Float(0.),
            };
            let (vars, key) = world.vars(&text(a));
            Reply::Value(vars.get(&key).cloned().unwrap_or(fallback))
        }
        "removevar" => {
            let (vars, key) = world.vars(&text(a));
            vars.remove(&key);
            done
        }
        // Nothing here runs out, so scripts needn't wait.
        "getnumfreereliableservercommands" => Reply::Value(Value::Float(128.)),
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "doesvarexist" => {
            Reply::Value(Value::Float(world.ents[id].vars.contains_key(&text(a).to_ascii_lowercase()) as i32 as f32))
        }
        "setfloatvar" | "setstringvar" | "setvectorvar" => {
            world.ents[id].vars.insert(text(a).to_ascii_lowercase(), args.get(1).cloned().unwrap_or(Value::Null));
            done
        }
        "getfloatvar" | "getstringvar" | "getvectorvar" => {
            let fallback = match name {
                "getstringvar" => Value::Str(String::new()),
                "getvectorvar" => Value::Vector(Vec3::ZERO),
                _ => Value::Float(0.),
            };
            // A variable not set by a script comes from the map's key of that name, as the
            // `uservar1`..`4` keys the scripts read (a lift door's direction, say).
            let key = text(a).to_ascii_lowercase();
            let from_map = world.ents[id].keys.get(&key).map(|v| match &fallback {
                Value::Str(_) => Value::Str(v.clone()),
                Value::Vector(_) => {
                    let n = v.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>();
                    Value::Vector(if n.len() == 3 { Vec3::new(n[0], n[1], n[2]) } else { Vec3::ZERO })
                }
                _ => Value::Float(v.trim().parse().unwrap_or(0.)),
            });
            Reply::Value(world.ents[id].vars.get(&key).cloned().or(from_map).unwrap_or(fallback))
        }
        _ => return None,
    })
}

/// Forward, right and up for pitch-yaw-roll angles, in the engine's Z-up convention.
fn angle_vectors(angles: Vec3) -> (Vec3, Vec3, Vec3) {
    rotation_vectors(
        Quat::from_rotation_z(angles.y.to_radians())
            * Quat::from_rotation_y(angles.x.to_radians())
            * Quat::from_rotation_x(angles.z.to_radians()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::world::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{world};

    #[test]
    fn game_and_level_variables_have_their_own_scopes() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let mut b = Binding { world: &mut w, assets: &mut assets };
        let name = |s: &str| Value::Str(s.into());
        b.command(None, None, "setfloatvar", &[name("game.IGM4HoloDeck"), Value::Float(2.)]);
        b.command(None, None, "setfloatvar", &[name("level.securityAccess"), Value::Float(1.)]);
        b.command(None, None, "setstringvar", &[name("plain"), name("x")]);
        let get = |b: &mut Binding<'_>, n: &str| match b.command(None, None, "getfloatvar", &[Value::Str(n.into())]) {
            Reply::Value(v) => v,
            Reply::Wait(_) => panic!(),
        };
        assert_eq!(get(&mut b, "GAME.igm4holodeck"), Value::Float(2.));
        assert_eq!(get(&mut b, "level.securityaccess"), Value::Float(1.));
        assert_eq!(get(&mut b, "game.securityAccess"), Value::Float(0.), "a level variable is not a game one");
        assert_eq!(w.game_vars.len(), 1);
        assert_eq!(w.level_vars.len(), 2);
        // A new level starts with none of this level's variables; the game's are carried.
        let mut next = World { game_vars: w.game_vars.clone(), ..Default::default() };
        let mut b = Binding { world: &mut next, assets: &mut assets };
        assert_eq!(get(&mut b, "game.IGM4HoloDeck"), Value::Float(2.));
        assert_eq!(get(&mut b, "level.securityAccess"), Value::Float(0.));
        b.command(None, None, "removevar", &[name("game.igm4holodeck")]);
        assert!(next.game_vars.is_empty());
    }
}
