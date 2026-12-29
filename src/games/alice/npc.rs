//! Placed, animated characters with bounded local reactions. No original AI/scripts run.
mod ambient;
pub(crate) mod attack_fx;
mod garden;
pub(crate) fn garden_check(a:&mut Assets)->Result<()> { garden::check(a) }
pub mod ant_check;
pub mod electric_check;
pub mod opening_check;
mod burrow_art;
pub mod burrow_check;
mod card_art;
mod card_check;
pub mod chess_check;
pub(crate) mod chess_spawns;
mod clock_art;
pub mod clock_check;
mod clock_spawns;
mod companions;
pub(crate) fn companion_check(a: &mut Assets) -> Result<()> { companions::check(a) }
pub mod imp_check;
mod imp_spawns;
mod magma_art;
mod magma_check;
mod route_threats;
mod resident;
pub mod resident_check;
mod resident_spawns;
mod snark_art;
mod snark_check;
mod wildlife_art;
pub mod wildlife_check;
pub fn chess_thread_supported(map: &str, thread: &str) -> bool {
    chess_spawns::thread_target(map, thread).is_some()
}
pub fn creature_thread_supported(map: &str, thread: &str) -> bool {
    matches!(
        (map, thread.trim_end_matches("()")),
        (
            "hatter1",
            "chairspiders"
                | "spider_wall12"
                | "spider_wall67"
                | "spider_wall5"
                | "spider_wall8"
                | "end_spider"
        ) | ("hedge1", "SeekStart" | "SeekEnd")
    )
}
use crate::{assets::Assets, bsp::{self, Bsp}, collision::World, environment::Atmosphere, skeletal::{Animation, Definition, Skeleton, Transform}, texture};
use crate::bsp::vector;
use crate::games::alice::{combat::{self, Guard, Timing}, weapons::Prop};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

type Entity = BTreeMap<String, String>;
mod actor;
mod cast;
mod cast_draw;
mod cast_load;
mod cast_save;
mod checks;
mod loading;
mod model;
mod placement;
mod puppet;
mod rigs;
use actor::*;
use loading::*;
use model::*;
use placement::*;
pub use actor::talk_reachable;
pub use cast::Npcs;
pub use cast_save::Snapshot;
pub use checks::{check, check_combat, check_placement, render_placement};
pub use placement::placed_guards;
pub use puppet::{guard_timing, CardRig, Puppet};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maze_precache_upgrade_accepts_only_the_reviewed_hidden_flag() {
        let mut current = actor().spawn;
        current.origin = vec3(0., 6500., 968.);
        current.hidden = true;
        let mut old = current.clone();
        old.hidden = false;
        assert!(current.saved_identity(&old, true));
        assert!(!current.saved_identity(&old, false));
        old.origin.x += 1.;
        assert!(!current.saved_identity(&old, true));
        old = current.clone();
        old.model.push('x');
        assert!(!current.saved_identity(&old, true));
        current.origin.y = 4288.;
        old = current.clone();
        old.hidden = false;
        assert!(!current.saved_identity(&old, true));
    }
    #[test]
    fn off_norm_tag_allow_list_names_unique_models_with_tag_bones_and_a_reason() {
        let models: BTreeSet<_> = OFF_NORM_TAGS.iter().map(|e| e.0).collect();
        assert_eq!(models.len(), OFF_NORM_TAGS.len());
        for (model, tags, reason) in OFF_NORM_TAGS {
            assert!(model.starts_with("c_") && !tags.is_empty() && !reason.is_empty());
            assert!(tags.iter().all(|t| t.starts_with("tag_")));
        }
    }
    #[test]
    fn idle_alias_uses_same_posture_variants_and_talk_excludes_script_gestures() {
        let def = Definition {
            path: String::new(),
            model: String::new(),
            scale: 1.,
            skins: BTreeMap::new(),
            animations: [
                ("idle", "sit1.ska"),
                ("sit_idle1", "sit1.ska"),
                ("sit_idle2", "sit2.ska"),
                ("stand_idle1", "stand.ska"),
                ("sit_talk1", "talk1.ska"),
                ("sit_talk2", "talk2.ska"),
                ("sit_talk_goaway", "goaway.ska"),
            ]
            .into_iter()
            .map(|(n, f)| (n.into(), f.into()))
            .collect(),
        };
        assert_eq!(family(&def, "idle"), ["sit_idle1", "sit_idle2"]);
        assert_eq!(family(&def, "sit_talk1"), ["sit_talk1", "sit_talk2"]);
    }
    pub(super) fn actor() -> Actor {
        Actor {
            electric: 0.,
            walk: None,
            guide: None,
            watch: Default::default(),
            story_visible: false,
            speaking: false,
            ending_talk: false,
            mouth: 0.,
            model: 0,
            spawn: Spawn {
                resident_spawn: None,
                clock_spawn: None,
                imp_spawn: None,
                chess_spawn: None,
                difficulty_variant: false,
                name: String::new(),
                hidden: false,
                model: "test".into(),
                origin: Vec3::ZERO,
                yaw: 0.,
                scale: 1.,
                animation: None,
            },
            yaw: 0.,
            time: 1.,
            greeting: 2.,
            cooldown: 0.,
            guard: None,
            ant: None,
            chess: None,
            imp: None,
            resident: None,
            clock: None,
            footing: None,
            falling: 0.,
        }
    }
    fn map(entities: Vec<Entity>) -> Bsp {
        Bsp {
            visibility: Default::default(),
            difficulty: Default::default(),
            entities,
            models: vec![],
            fogs: vec![],
            shaders: vec![],
            vertices: vec![],
            indices: vec![],
            surfaces: vec![],
            lightmaps: vec![],
            light_groups: Default::default(),
            light_grid: None,
            world_surfaces: 0..0,
            planes: vec![],
            side_planes: vec![],
            brushes: vec![],
            world_brushes: 0..0,
            world_min: Vec3::ZERO,
            world_max: Vec3::ZERO,
        }
    }
    fn entity(target: &str) -> Entity {
        Entity::from([
            ("classname".into(), "Characters_Test".into()),
            ("model".into(), "c_gnomeold.tik".into()),
            ("origin".into(), "0 0 0".into()),
            ("targetname".into(), target.into()),
        ])
    }
    #[test]
    fn greeting_requires_reach_facing_clear_sight_and_cooldown() {
        let open = World::fixture(&[]);
        let mut a = actor();
        let eye = vec3(100., 0., 32.);
        assert!(a.can_greet(&open, eye, -Vec3::X));
        assert!(!a.can_greet(&open, eye, Vec3::X));
        assert!(!a.can_greet(&open, eye + Vec3::X * 100., -Vec3::X));
        let wall = World::fixture(&[(vec3(40., -50., 0.), vec3(60., 50., 100.))]);
        assert!(!a.can_greet(&wall, eye, -Vec3::X));
        a.cooldown = 1.;
        assert!(!a.can_greet(&open, eye, -Vec3::X));
    }
    #[test]
    fn talk_geometry_keeps_exact_distance_and_facing_boundaries() {
        let open = World::fixture(&[]);
        assert!(!talk_reachable(&open, Vec3::X * 140., -Vec3::X, Vec3::ZERO));
        assert!(talk_reachable(&open, Vec3::X * 139.9, -Vec3::X, Vec3::ZERO));
        assert!(talk_reachable(&open, Vec3::X * 19.9, Vec3::X, Vec3::ZERO));
        assert!(!talk_reachable(&open, Vec3::X * 20., Vec3::X, Vec3::ZERO));
        assert!(!talk_reachable(
            &open,
            Vec3::X * 100.,
            vec3(-0.75, 0.6614378, 0.),
            Vec3::ZERO
        ));
        assert!(talk_reachable(
            &open,
            Vec3::X * 100.,
            vec3(-0.7501, 0.6613, 0.),
            Vec3::ZERO
        ));
        let solid = World::fixture(&[(vec3(-1., -1., -1.), vec3(1., 1., 1.))]);
        assert!(!talk_reachable(&solid, Vec3::ZERO, Vec3::X, Vec3::X * 10.));
    }
    #[test]
    fn pause_freezes_reaction_and_wall_blocks_tracking() {
        let mut a = actor();
        a.cooldown = 4.;
        let eye = vec3(0., 100., 32.);
        let wall = World::fixture(&[(vec3(-50., 40., 0.), vec3(50., 60., 100.))]);
        a.tick(0., &World::fixture(&[]), eye);
        assert_eq!((a.time, a.greeting, a.cooldown, a.yaw), (1., 2., 4., 0.));
        a.tick(0.1, &wall, eye);
        assert_eq!(a.yaw, 0.);
        a.tick(0.1, &World::fixture(&[]), eye);
        assert!((a.yaw - 0.18).abs() < 0.001);
        assert!((a.cooldown - 3.8).abs() < 0.001);
    }
    #[test]
    fn server_metadata_excludes_animation_events_and_client_commands() {
        let m = metadata(
            r#"TIKI
          init { server { friend name "Test Person" surface cap +nodraw
            attachmodel hat.tik tag_head 0.5 "" 0
            // attachmodel fake.tik tag_head 1
          } client { surface face +nodraw attachmodel fake.tik tag_head 1 } }
          animations { idle pose.ska { server { first surface body +nodraw } } }
        "#,
        )
        .unwrap();
        assert!(m.friendly);
        assert_eq!(m.name, "Test Person");
        assert_eq!(m.hidden, BTreeSet::from(["cap".into()]));
        assert_eq!(m.attachments, vec![("hat".into(), "tag_head".into(), 0.5)]);
        assert!(model_name("../outside.tik").is_none());
        assert!(model_name("C:/outside.tik").is_none());
    }
    #[test]
    fn school_start_hides_scripted_cast_and_return_removes_first_visit_cast() {
        let mut marker = Entity::new();
        marker.insert("targetname".into(), "gnome_start".into());
        marker.insert("origin".into(), "1 2 3".into());
        let scene = map(vec![
            entity("book_cat"),
            entity("return_insane2"),
            entity("talk_gnome1"),
            entity("library_guard1"),
            entity("ordinary"),
            marker,
        ]);
        let first = placements(&scene, "skool1", None, false);
        assert_eq!(first.len(), 5);
        assert!(first[0].hidden);
        assert_eq!(first[2].origin, vec3(1., 2., 3.));
        let returning = placements(&scene, "skool1", Some("skool1_start2"), false);
        assert_eq!(returning.len(), 2);
        assert!(returning[0].hidden);
        assert_eq!(placements(&scene, "skool1", None, true).len(), 4);
        assert_eq!(
            placements(&scene, "skool1", Some("skool1_start2"), true).len(),
            2
        );
    }
    #[test]
    fn malformed_and_activation_gated_placements_are_deferred() {
        let mut flagged = entity("flagged");
        flagged.insert("spawnflags".into(), "1".into());
        let mut bad_model = entity("bad_model");
        bad_model.insert("model".into(), "../x.tik".into());
        let mut bad_origin = entity("bad_origin");
        bad_origin.insert("origin".into(), "NaN 0 0".into());
        let mut bad_scale = entity("bad_scale");
        bad_scale.insert("scale".into(), "-1".into());
        let scene = map(vec![
            flagged,
            bad_model,
            bad_origin,
            bad_scale,
            entity("normal"),
        ]);
        assert_eq!(placements(&scene, "test", None, false).len(), 1);
    }
    #[test]
    fn grounded_actors_use_scaled_bounds_preserve_identity_and_airborne_poses() {
        let world = World::fixture(&[(vec3(-100., -100., -20.), vec3(100., 100., 0.))]);
        let meta = metadata("init { server { setsize \"-8 -8 -4\" \"8 8 28\" } }").unwrap();
        let mut a = actor();
        a.spawn.origin.z = 100.;
        a.spawn.scale = 2.;
        let identity = a.spawn.clone();
        a.ground(0., &world, &meta);
        assert!((a.position().z - 8. - crate::collision::SKIN).abs() < 0.001);
        assert_eq!(a.spawn, identity);
        let landed = a.position();
        a.ground(0., &World::fixture(&[]), &meta);
        assert_eq!(a.position(), landed);
        a.ground(0.1, &World::fixture(&[]), &meta);
        assert!(a.position().z < landed.z);
        for command in ["fly", "swim", "gravity 0"] {
            let meta = metadata(&format!("init {{ server {{ {command} }} }}")).unwrap();
            let mut a = actor();
            a.spawn.origin.z = 100.;
            a.ground(1., &world, &meta);
            assert_eq!(a.position().z, 100.);
        }
    }
    #[test]
    fn support_uses_dynamic_platforms_and_cannot_cross_walls_or_ceilings() {
        let mut world = World::fixture(&[(vec3(-100., -100., -20.), vec3(100., 100., 0.))]);
        world.set_dynamic(vec![crate::collision::Collider::fixture(
            vec3(-50., -50., 25.),
            vec3(50., 50., 30.),
        )]);
        let center = Vec3::Z * 20.;
        let half = vec3(8., 8., 20.);
        let p = world
            .actor_footing(Vec3::Z * 100., center, half, 200.)
            .unwrap();
        assert!((p.z - 30. - crate::collision::SKIN).abs() < 0.001);
        assert!(world
            .actor_footing(Vec3::Z * 100., center, half, 10.)
            .is_none());
        let blocked = World::fixture(&[(vec3(-100., -100., 0.), vec3(100., 100., 80.))]);
        assert!(blocked
            .actor_footing(Vec3::ZERO, center, half, 200.)
            .is_none());
        let p = world
            .actor_footing(Vec3::new(70., 0., -1.), center, half, 20.)
            .unwrap();
        assert!((0. ..=crate::collision::SKIN + 0.001).contains(&p.z));
    }
    #[test]
    fn attentive_facing_turns_toward_alice_during_dialogue_without_advancing_ai() {
        let mut a = actor();
        a.yaw = 179_f32.to_radians();
        let eye = vec3(-600., -10., 32.);
        let open = World::fixture(&[]);
        let clock = (a.time, a.greeting, a.cooldown);
        for _ in 0..60 {
            a.face(1. / 60., &open, eye, true);
        }
        let forward = vec2(a.yaw.cos(), a.yaw.sin());
        assert!(forward.dot((eye - a.target()).truncate().normalize()) > 0.999);
        assert_eq!((a.time, a.greeting, a.cooldown), clock);
        let yaw = a.yaw;
        a.face(0., &open, Vec3::Y * 100., true);
        assert_eq!(a.yaw, yaw);
        a.face(1., &open, a.target() + Vec3::Z * 100., true);
        assert_eq!(a.yaw, yaw);
    }
    #[test]
    fn actor_support_roundtrips_and_old_saves_keep_authored_identity() {
        let mut a = actor();
        a.footing = Some(vec3(0., 0., -25.));
        a.falling = 16.;
        let mut encoded = serde_json::to_value(&a).unwrap();
        let restored: Actor = serde_json::from_value(encoded.clone()).unwrap();
        assert_eq!(restored.position(), a.position());
        assert_eq!(restored.falling, a.falling);
        encoded.as_object_mut().unwrap().remove("footing");
        encoded.as_object_mut().unwrap().remove("falling");
        let old: Actor = serde_json::from_value(encoded).unwrap();
        assert_eq!(old.spawn, a.spawn);
        assert_eq!(old.position(), old.spawn.origin);
    }
    /// A synthetic cast: `(name, model, origin x, greeting)` per actor.
    fn cast(actors: &[(&str, &str, f32, f32)]) -> Snapshot {
        Snapshot {
            actors: actors
                .iter()
                .enumerate()
                .map(|(model, &(name, kind, x, greeting))| {
                    let mut a = actor();
                    a.model = model;
                    a.spawn.name = name.into();
                    a.spawn.model = kind.into();
                    a.spawn.origin = vec3(x, 0., 0.);
                    a.greeting = greeting;
                    a
                })
                .collect(),
            greetings: 3,
            garden: None,
        }
    }
    fn names(s: &Snapshot) -> Vec<(String, f32, usize)> {
        s.actors
            .iter()
            .map(|a| (a.spawn.name.clone(), a.greeting, a.model))
            .collect()
    }
    #[test]
    fn a_saved_cast_is_owned_when_a_registered_controller_claims_any_actor() {
        use crate::games::alice::levels::synthetic::REGISTRATION;
        let older = cast(&[
            ("gnome", "c_gnome", 0., 5.),
            ("synthetic_guard", "c_guard", 64., 7.),
        ]);
        assert!(older.owned_by(&[&REGISTRATION]));
        assert!(!older.owned_by(&[]));
        let unowned = cast(&[("gnome", "c_gnome", 0., 5.)]);
        assert!(!unowned.owned_by(&[&REGISTRATION]));
        assert!(!cast(&[]).owned_by(&[&REGISTRATION]));
    }
    #[test]
    fn adopting_a_regenerated_cast_resets_owned_actors_and_keeps_the_rest() {
        use crate::games::alice::levels::synthetic::REGISTRATION;
        // The save: two ordinary actors that greeted Alice, the controller's guard, and one
        // actor that no longer exists in the map.
        let older = cast(&[
            ("gnome", "c_gnome", 0., 5.),
            ("synthetic_guard", "c_guard", 64., 7.),
            ("elder", "c_elder", 128., 9.),
            ("gone", "c_gone", 192., 11.),
        ]);
        // What a fresh visit spawns: the same authored actors (in another model order), and
        // a difficulty variant the save never had.
        let mut fresh = cast(&[
            ("elder", "c_elder", 128., 2.),
            ("synthetic_guard", "c_guard", 64., 2.),
            ("gnome", "c_gnome", 0., 2.),
            ("variant", "c_variant", 256., 2.),
        ]);
        fresh.greetings = 0;
        let adopted = older.adopt(fresh, &[&REGISTRATION]);
        // Saved state survives for the actors the generic cast still simulates, the owned actor
        // starts fresh, and model indices come from the fresh load.
        assert_eq!(
            names(&adopted),
            [
                ("elder".to_string(), 9., 0),
                ("synthetic_guard".to_string(), 2., 1),
                ("gnome".to_string(), 5., 2),
                ("variant".to_string(), 2., 3),
            ]
        );
        // The greeting count is saved state, not something a regeneration resets.
        assert_eq!(adopted.greetings, 3);
        // With nothing owned the same merge keeps every saved actor.
        let again = older.adopt(cast(&[("gnome", "c_gnome", 0., 2.)]), &[]);
        assert_eq!(names(&again), [("gnome".to_string(), 5., 0)]);
    }
    #[test]
    fn duplicate_placements_adopt_one_saved_actor_each() {
        let older = cast(&[("guard", "c_guard", 0., 1.), ("guard", "c_guard", 0., 2.)]);
        let fresh = cast(&[
            ("guard", "c_guard", 0., 0.),
            ("guard", "c_guard", 0., 0.),
            ("guard", "c_guard", 0., 0.),
        ]);
        let adopted = older.adopt(fresh, &[]);
        assert_eq!(
            adopted
                .actors
                .iter()
                .map(|a| a.greeting)
                .collect::<Vec<_>>(),
            [1., 2., 0.]
        );
    }
}
