//! Cameras and cinematics: what is looked through, the letterbox and fades.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, Reply};
use crate::arena::script::world::*;
use macroquad::prelude::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "cinematic" => {
            world.cinematic = true;
            done
        }
        "noncinematic" => {
            world.cinematic = false;
            done
        }
        "cuecamera" => {
            world.active_camera = world.entity_arg(a);
            done
        }
        "cueplayer" => {
            world.active_camera = None;
            done
        }
        "letterbox" => {
            world.letterbox = (world.letterbox(), 0.14, world.time, float(a));
            done
        }
        "clearletterbox" => {
            world.letterbox = (world.letterbox(), 0., world.time, float(a));
            done
        }
        "cam_fadeout" | "cam_fadein" => {
            let colour = vec3(float(args.get(1)), float(args.get(2)), float(args.get(3)));
            // How strong the colour is at its full: the fifth argument.
            let strength = args.get(4).map_or(1., |v| float(Some(v))).clamp(0., 1.);
            let current = world.fade().map_or(if name == "cam_fadein" { strength } else { 0. }, |f| f.0);
            let to = if name == "cam_fadeout" { strength } else { 0. };
            world.fade = Some(Fade { from: current, to, start: world.time, time: float(a), colour });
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
    let now = world.time;
    Some(match name {
        "load" if id == world.cam_object => {
            let file = text(a);
            let path = format!("cams/{}.cam", file.to_ascii_lowercase());
            let nodes = binding.assets
                .read(&path)
                .map(|b| parse_camera_path(&String::from_utf8_lossy(&b)))
                .unwrap_or_default();
            if nodes.is_empty() {
                *world.unknown.entry(format!("missing camera path {file}")).or_default() += 1;
            }
            for node in nodes {
                world.add(node);
            }
            done
        }
        "begincinematic" => {
            world.begin_cinematic(binding.assets, id, &text(a));
            done
        }
        "endcinematic" => {
            world.end_cinematic(false);
            done
        }
        "interpolatefov" => {
            world.ents[id].fov_blend = Some((world.ents[id].fov, float(a), now, float(args.get(1)).max(0.)));
            done
        }
        "watch" => {
            world.ents[id].watch = world.entity_arg(a);
            done
        }
        "follow" => {
            if let Some(path) = world.entity_arg(a) {
                if world.ents[path].path.is_empty() || world.ents[path].class == "camera_path" {
                    world.ents[path].path = world.chain_nodes(path);
                }
                world.ents[id].camera = Some(CameraRig::new(path));
                world.reach_camera_nodes(id);
            }
            done
        }
        // `orbit ( what [, watch] )`: round and round it. The ring is four points 128 units out, the
        // first ahead of what it watches, and 128 above unless `orbit_height` came before
        // (gamex86.dll `0x101914d8`, `0x1018f204`; both scripts that give a height give it
        // after, where it does nothing). (The game also keeps it from going through walls.)
        "orbit" => {
            const RING: f32 = 128.;
            if let Some(about) = world.entity_arg(a) {
                let watch = world.entity_arg(args.get(1));
                let facing = world.ents[watch.unwrap_or(about)].rotation;
                let up = Vec3::Z * world.ents[id].orbit_height.unwrap_or(RING);
                let node = |out: Vec3| PathNode { origin: facing * out * RING + up, angles: Vec3::ZERO, speed: 1., fov: 0., fade: None, thread: String::new(), watch: String::new() };
                let e = &mut world.ents[id];
                e.path = [Vec3::X, Vec3::Y, -Vec3::X, -Vec3::Y].map(node).to_vec();
                e.camera = Some(CameraRig { about: Some(about), ..CameraRig::new(id) });
                e.watch = watch;
            }
            done
        }
        "orbit_height" => {
            world.ents[id].orbit_height = Some(float(a));
            done
        }
        "cut" => {
            if let Some(rig) = &mut world.ents[id].camera {
                rig.at = PATH_START;
                rig.passed = rig.passed.min(1);
            }
            done
        }
        "fov" => {
            if let Some(brain) = world.ents[id].actor.as_mut().and_then(|a| a.brain.as_mut()) {
                brain.fov = float(a);
            }
            world.ents[id].fov = float(a);
            world.ents[id].fov_blend = None;
            done
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{world};

    /// m1l3's stage changes turn the boss's camera paths to face him before a camera follows them.
    #[test]
    fn a_camera_follows_a_path_where_the_script_moved_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let ids = parse_camera_path(
            "spawn SplinePath targetname a target b origin \"0 0 0\" angles \"0 0 0\" speed 2.0\nspawn SplinePath targetname b origin \"10 0 0\" angles \"0 0 0\" speed 1.0\nend\n",
        )
        .into_iter()
        .map(|n| w.add(n))
        .collect::<Vec<_>>();
        let cam = w.add(Ent { name: "cam1".into(), class: "func_camera".into(), ..Default::default() });
        let mut b = Binding { world: &mut w, assets: &mut assets };
        b.command(None, Some(ids[1]), "origin", &[Value::Vector(vec3(0., 50., 0.))]);
        b.command(None, Some(ids[1]), "angles", &[Value::Vector(vec3(0., 90., 0.))]);
        b.command(None, Some(cam), "follow", &[Value::Entity(ids[0])]);
        let end = &w.ents[ids[0]].path[1];
        assert_eq!((end.origin, end.angles), (vec3(0., 50., 0.), vec3(0., 90., 0.)));
    }
    #[test]
    fn a_camera_takes_on_each_nodes_tilt_zoom_and_target_as_it_reaches_it() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let ids = parse_camera_path(
            "spawn SplinePath targetname a target b origin \"0 0 0\" angles \"0 0 0\" speed 1.0 fov 45.0 fadetime -1.0\nspawn SplinePath targetname b origin \"10 0 0\" angles \"0 0 30\" speed 1.0 watch \"$thing\" fov 60.0 fadetime 1.0\nend\n",
        )
        .into_iter()
        .map(|n| w.add(n))
        .collect::<Vec<_>>();
        w.add(Ent { name: "thing".into(), origin: vec3(10., 50., 0.), ..Default::default() });
        let cam = w.add(Ent { name: "cam1".into(), class: "func_camera".into(), fov: 75., ..Default::default() });
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(cam), "follow", &[Value::Entity(ids[0])]);
        w.active_camera = Some(cam);
        assert_eq!(w.view().unwrap().fov, 45.);
        w.tick(0.5, Vec3::ZERO, false);
        let half = w.view().unwrap();
        // An eighth of a sixth of the way to the second node's tilt.
        assert!((half.roll.to_degrees() - 30. / 48.).abs() < 0.01 && half.yaw.abs() < 0.001 && half.fov == 45.);
        w.tick(0.5, Vec3::ZERO, false);
        w.tick(0.5, Vec3::ZERO, false);
        let end = w.view().unwrap();
        assert!((end.fov - 52.5).abs() < 0.1, "{}", end.fov);
        // Half way over, facing the thing from there.
        assert!((end.yaw - 50f32.atan2(5.)).abs() < 0.01 && end.roll == 0.);
    }
    #[test]
    fn a_camera_circles_what_it_orbits_wherever_that_goes() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let boss = w.add(Ent { name: "boss".into(), ..Default::default() });
        let cam = w.add(Ent { name: "cam1".into(), class: "camera".into(), ..Default::default() });
        for (name, args) in [("orbit", vec![Value::Entity(boss), Value::Entity(boss)]), ("orbit_height", vec![Value::Float(-32.)]), ("speed", vec![Value::Float(0.5)])] {
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(cam), name, &args);
        }
        w.active_camera = Some(cam);
        let from = |w: &World| w.view().unwrap().position - w.ents[boss].origin;
        let first = from(&w);
        // The height given afterwards does nothing.
        assert!((first.z - 128.).abs() < 0.01 && (first.truncate().length() - 128. * 2. / 3.).abs() < 0.1, "{first}");
        w.ents[boss].origin = vec3(500., 0., 0.);
        w.tick(4., Vec3::ZERO, false);
        assert!((from(&w).truncate() + first.truncate()).length() < 1., "half way round in 4 s: {}", from(&w));
        w.tick(4., Vec3::ZERO, false);
        assert!((from(&w) - first).length() < 1.);
    }

    /// The fifth argument of a fade is how strong it is at its darkest: lightning is faint.
    #[test]
    fn a_fade_goes_to_and_from_its_strength() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let fade = |w: &mut World, assets: &mut crate::assets::Assets, name: &str, strength: Option<f32>| {
            let mut args = vec![Value::Float(1.), Value::Float(1.), Value::Float(1.), Value::Float(1.)];
            args.extend(strength.map(Value::Float));
            Binding { world: w, assets }.command(None, None, name, &args);
        };
        // With nothing faded yet, a fade in starts from its strength.
        fade(&mut w, &mut assets, "cam_fadein", Some(0.2));
        assert_eq!(w.fade().unwrap().0, 0.2);
        w.time += 2.;
        assert_eq!(w.fade().unwrap().0, 0.);
        fade(&mut w, &mut assets, "cam_fadeout", Some(0.2));
        w.time += 0.5;
        assert!((w.fade().unwrap().0 - 0.1).abs() < 0.001);
        let save = crate::arena::script::savestate::capture(&w, None, "secret1", Vec3::ZERO, 0., 0., vec![]);
        let mut loaded = world();
        crate::arena::script::savestate::apply(&save, &mut loaded, None, &mut assets);
        loaded.time += 1.;
        assert_eq!(loaded.fade().unwrap().0, 0.2);
        w.time += 1.;
        assert_eq!(w.fade().unwrap().0, 0.2);
        fade(&mut w, &mut assets, "cam_fadein", Some(0.2));
        assert_eq!(w.fade().unwrap().0, 0.2);
        // Without one, a fade is solid, as with a strength of 1.
        for strength in [Some(1.), None] {
            let mut w = world();
            fade(&mut w, &mut assets, "cam_fadein", strength);
            assert_eq!(w.fade().unwrap().0, 1.);
            fade(&mut w, &mut assets, "cam_fadeout", strength);
            w.time += 2.;
            assert_eq!(w.fade().unwrap().0, 1.);
        }
    }
}
