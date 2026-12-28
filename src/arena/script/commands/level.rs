//! The level as a whole: weather, lights, view modes, earthquakes, path nodes and how it ends.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, vector, Reply};
use crate::arena::script::world::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        // The one console command of these with something to do in the world: m11l3b clears its
        // shots away before a scene.
        "stuffcmd" => {
            let command = text(a);
            if command.trim().eq_ignore_ascii_case("removeclass projectile") {
                world.flying.clear();
            }
            world.ui_commands.push(command);
            done
        }
        "removeclass" if text(a).eq_ignore_ascii_case("projectile") => {
            world.flying.clear();
            done
        }
        "connectpathnodes" | "disconnectpathnodes" => {
            world.nav.link(&text(a), &text(args.get(1)), name == "connectpathnodes");
            done
        }
        "nointermission" => {
            world.no_intermission = true;
            done
        }
        "missionfailed" => {
            world.mission_failed = true;
            done
        }
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "time_scale" => {
            world.time_scale = Some(float(a).clamp(0.05, 10.));
            done
        }
        "canshakecamera" => {
            world.camera_shakes = float(a) != 0.;
            done
        }
        "farplane" => {
            world.farplane.0 = float(a).max(0.);
            done
        }
        // Only gravity is set by the data (low gravity on the Dallas, none outside the
        // Enterprise); other physics variables are taken and ignored.
        "physicsvar" => {
            if text(a).eq_ignore_ascii_case("gravity") {
                world.gravity = Some(float(args.get(1)));
            }
            done
        }
        // Tricorder view modes: which the player may use, and what shows only in one.
        "addbroken" => {
            world.broken.insert(text(a).to_ascii_lowercase());
            done
        }
        "removebroken" => {
            world.broken.remove(&text(a).to_ascii_lowercase());
            done
        }
        "addavailableviewmode" => {
            let mode = text(a).to_ascii_lowercase();
            if !world.view_modes.contains(&mode) {
                world.view_modes.push(mode);
            }
            done
        }
        "removeavailableviewmode" => {
            let mode = text(a).to_ascii_lowercase();
            world.view_modes.retain(|m| *m != mode);
            done
        }
        "clearavailableviewmodes" => {
            world.view_modes.clear();
            done
        }
        "viewmode" if id != world.player => {
            let mode = text(a).to_ascii_lowercase();
            // Kept among its keys, where the map may have set it and a save keeps it.
            let e = &mut world.ents[id];
            e.keys.insert("viewmode".into(), mode);
            e.view_mode = view_mode_of(&e.keys);
            done
        }
        "weather" => {
            world.weather.set(&text(a), float(args.get(1)));
            done
        }
        "wind_direction" => {
            world.weather.wind = vector(a);
            done
        }
        "wind_intensity" => {
            world.weather.wind_speed = float(a);
            done
        }
        "farplane_color" => {
            world.farplane.1 = vector(a);
            done
        }
        "rendereffects" => {
            // Only the sky camera is acted on; other render effects are counted as later work.
            let effects = text(a).to_ascii_lowercase();
            if effects.contains("+skyorigin") {
                world.sky_origin = Some(id);
            } else if effects.contains("-skyorigin") && world.sky_origin == Some(id) {
                world.sky_origin = None;
            }
            if !effects.contains("skyorigin") {
                *world.deferred.entry(name.to_owned()).or_default() += 1;
            }
            done
        }
        // The map's light groups, by name; a name no light in the map has is ignored.
        "light_lightstyle" => {
            world.lights.set_style(&text(a), &text(args.get(1)), float(args.get(2)) != 0.);
            done
        }
        "light_intensity" => {
            world.lights.set_level(&text(a), float(args.get(1)));
            done
        }
        "light_fade" => {
            let now = world.time;
            world.lights.fade(&text(a), float(args.get(1)), float(args.get(2)), now);
            done
        }
        // `earthquake ( magnitude , duration [, distance] )` about this entity.
        "earthquake" => {
            let at = world.ents[id].origin;
            world.quake_at(at, float(a), float(args.get(1)), float(args.get(2)));
            done
        }
        "earthquake_deactivate" => {
            world.quakes.retain(|q| q.from != Some(id));
            done
        }
        "duration" | "magnitude" | "distance" if world.ents[id].class == "func_earthquake" => {
            world.ents[id].keys.insert(name.to_owned(), float(a).to_string());
            done
        }
        // A level change's map, set by a script (the turbolift points its deck's
        // `trigger_changelevel` at the next deck).
        "map" => {
            world.ents[id].keys.insert("map".into(), text(a));
            done
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::prelude::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{ent, world};

    #[test]
    fn a_changelevel_names_its_spawn_spot_and_the_player_arrives_there() {
        let mut w = world();
        let mut b = ent("out");
        b.class = "trigger_changelevel".into();
        b.keys.insert("map".into(), "m2".into());
        let b = w.add(b);
        let mut assets = crate::assets::Assets::fixture();
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(b), "spawnspot", &[Value::Str("fromM1".into())]);
        // A script can point it at another map, as a turbolift does.
        binding.command(None, Some(b), "map", &[Value::Str("m3".into())]);
        w.fire(b);
        assert_eq!(w.next_level.as_deref(), Some("m3$fromM1"));
        // The next level: two starts, the default one and a named one with its own thread.
        let mut next = world();
        for (name, z, thread) in [("", 0., "plain"), ("fromm1", 100., "arrived")] {
            let mut s = ent(name);
            s.class = "info_player_start".into();
            s.origin = Vec3::Z * z;
            s.thread = thread.into();
            s.keys.insert("angle".into(), "90".into());
            if !name.is_empty() {
                s.keys.insert("targetname".into(), name.into());
            }
            next.add(s);
        }
        let (eye, yaw) = next.arrive("fromM1").unwrap();
        assert_eq!(eye.z, 148.);
        assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert_eq!(next.take_threads().iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["arrived"]);
        assert_eq!(next.arrive("nowhere").unwrap().0.z, 48., "an unknown spot is the default start");
        assert_eq!(next.take_threads()[0].0, "plain");
    }
    #[test]
    fn physicsvar_sets_the_players_gravity() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let id = w.add(Ent { name: "world".into(), class: "worldspawn".into(), ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(id), "physicsvar", &[Value::Str("Gravity".into()), Value::Float(200.)]);
        assert_eq!(w.gravity, Some(200.));
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(id), "physicsvar", &[Value::Str("airaccelerate".into()), Value::Float(1.)]);
        assert_eq!(w.gravity, Some(200.), "other variables leave gravity alone");
    }
}
