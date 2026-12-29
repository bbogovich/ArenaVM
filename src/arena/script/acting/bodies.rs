//! Giving an entity a body: the model it wears and the parts that hang from it, what the map
//! places before the scripts start, and a body put on in play.
use crate::arena::actors::Actor;
use crate::arena::actors::rig::Rig;
use crate::arena::script::world::{Ent, World};
use crate::arena::script::{arsenal, brain, fx, quake, talk};
use crate::assets::Assets;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The body for a definition, from memory if anyone has used it this level.
pub fn rig_for(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<Rig>> {
    let key = path.replace('\\', "/").to_ascii_lowercase();
    let key = if key.starts_with("models/") { key } else { format!("models/{key}") };
    if let Some(found) = world.rigs.get(&key) {
        return found.clone();
    }
    let loaded = match Rig::load(assets, &key) {
        Ok(None) => Rig::load_effect(assets, &key),
        other => other,
    };
    let rig = match loaded {
        Ok(rig) => rig.map(Rc::new),
        Err(error) => {
            println!("Model {key}: {error:#}");
            None
        }
    };
    world.rigs.insert(key, rig.clone());
    rig
}

/// Make an entity a character, wearing `rig`, and ask for what its definition says on spawning.
pub fn give_body(world: &mut World, assets: &mut Assets, id: usize, rig: Rc<Rig>, scale: f32, clip: Option<&str>) {
    // The size it was given, by the map or a script's `scale`, holds for whatever model it takes.
    let given = world.ents[id].key("scale").and_then(|s| s.trim().parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0.);
    let mut actor = Actor::new(rig.clone(), given.unwrap_or(scale));
    let rotation = world.ents[id].rotation;
    let forward = rotation * Vec3::X;
    actor.facing = forward.y.atan2(forward.x).to_degrees();
    for (command, args) in &rig.server {
        let number = args.first().and_then(|a| a.parse::<f32>().ok());
        match command.as_str() {
            "health" => {
                if let Some(v) = number {
                    actor.health = v;
                    actor.max_health = v;
                }
            }
            "maxhealth" => actor.max_health = number.unwrap_or(actor.max_health),
            "maxbosshealth" => actor.boss_health = number.unwrap_or(0.),
            "updatebosshealth" => {
                actor.set_flag("updatebosshealth", number.unwrap_or(1.) != 0.);
                actor.set_flag("forceupdatebosshealth", args.get(1).is_some_and(|f| f != "0"));
            }
            "immortal" => actor.immortal = number.unwrap_or(1.) != 0.,
            "actortype" => actor.actor_type = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "masterstatemap" | "statemap" => {
                actor.statemap = args.first().cloned().unwrap_or_default().replace('\\', "/").to_ascii_lowercase();
            }
            "settendency" => {
                if let (Some(name), Some(v)) = (args.first(), args.get(1).and_then(|a| a.parse().ok())) {
                    actor.tendencies.insert(name.to_ascii_lowercase(), v);
                }
            }
            "giveactorweapon" => actor.weapons.extend(args.first().cloned()),
            "useactorweapon" => actor.weapon = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "bloodmodel" if !world.restoring => {
                world.ents[id].keys.insert("bloodmodel".into(), args.first().cloned().unwrap_or_default());
            }
            "sethatemodifier" if !world.restoring => {
                world.ents[id].keys.insert(brain::HATE.into(), args.first().cloned().unwrap_or_default());
            }
            "settargettype" if !world.restoring => {
                world.ents[id].keys.insert(brain::TARGETS.into(), args.first().cloned().unwrap_or_default());
            }
            other => {
                actor.flag_command(other, args);
            }
        }
    }
    // The gameplay database's entry for the definition's `archetype` overrides the definition's
    // own figures, which are often stale (the Stalker's says 40 where its archetype says 1800).
    // Map keys and scripts still have the last word.
    let archetype = rig.server.iter().rev().find(|(c, _)| c == "archetype").and_then(|(_, a)| a.first()).and_then(|a| world.gameplay.object(a)).cloned();
    if let Some(health) = archetype.as_ref().and_then(|o| o.number("health")).filter(|h| *h > 0.) {
        actor.health = health;
        actor.max_health = health;
    }
    if let Some(armour) = world.rules.adaptive.filter(|a| (a.wears)(&actor)) {
        (armour.appeared)(world);
    }
    let rest = clip.map(str::to_owned).filter(|c| rig.clips.contains_key(&c.to_ascii_lowercase()));
    let rest = rest.or_else(|| actor.rest_clip());
    actor.hold = None;
    if let Some(clip) = rest {
        actor.play(assets, &clip, !rig.once());
        if rig.once() {
            world.ents[id].over_at = Some(world.time + actor.clip_length(assets, &clip).unwrap_or(0.));
        }
    }
    if rig.effect {
        // It is no body: nothing walks into it, and shots pass.
        actor.invulnerable = true;
        world.ents[id].class = "effect".into();
        world.ents[id].solid = false;
        fx::add_emitters(world, assets, &rig.emitters, fx::Owner::Ent(id));
    }
    if rig.is_gauge() {
        // Its bar shows while its AI runs, and scripts turn that off first (m5l2c).
        actor.ai = true;
        world.ents[id].solid = false;
    }
    // A character's model that the map puts up as a `script_model` is a prop its scripts pose: the
    // dead of missions 3 and 4, and the lurkers in m5l2b's tubes. The class the map names is what it
    // is, whatever its model's definition says.
    if rig.is_actor() && !world.ents[id].is_script_object() && !actor.statemap.is_empty() {
        actor.ai = true;
        actor.brain = Some(Box::new(brain::Brain::new()));
        for (command, args) in &rig.server {
            let number = args.first().and_then(|a| a.parse::<f32>().ok());
            let brain = actor.brain.as_mut().expect("just made");
            match (command.as_str(), number) {
                ("followrange", Some(v)) => brain.follow_range.0 = v,
                ("followrangemin", Some(v)) => brain.follow_range.1 = v,
                ("visiondistance", Some(v)) => brain.vision = v,
                ("fov", Some(v)) => brain.fov = v,
                ("painthreshold", Some(v)) => brain.pain.threshold = v,
                ("setminpaintime", Some(v)) => brain.pain.least = v,
                ("setdamagethreshold", Some(v)) => brain.threshold = brain::Threshold::new(v, args.get(1).and_then(|a| a.parse().ok()).unwrap_or(-1.)),
                _ => {}
            }
        }
        if let Some(v) = archetype.as_ref().and_then(|o| o.number("visiondistance")) {
            actor.brain.as_mut().expect("just made").vision = v;
        }
        actor.brain.as_mut().expect("just made").pain.chances = archetype.as_ref().and_then(|o| world.gameplay.inner(o, "painchance"));
        if let Some(v) = archetype.as_ref().and_then(|o| o.number("fov")) {
            actor.brain.as_mut().expect("just made").fov = v;
        }
    }
    actor.skin(None, 0., false);
    world.ents[id].actor = Some(Box::new(actor));
    talk::from_model(world, id, &rig.server);
    world.new_bodies.push(id);
    if !world.restoring {
        attach_parts(world, assets, id, &rig);
    }
}

/// `attachactor model name bone`: characters of their own that hang from this one's bones, as the
/// Klingon boss rig's two arms do (gamex86.dll `0x100c5198`).
fn attach_parts(world: &mut World, assets: &mut Assets, id: usize, rig: &Rig) {
    for (_, args) in rig.server.iter().filter(|(command, _)| command == "attachactor") {
        let [model, name, bone, ..] = args.as_slice() else { continue };
        let Some(part) = rig_for(world, assets, &fx::model_path(model)) else { continue };
        let e = &world.ents[id];
        let (origin, rotation, hidden) = (e.origin, e.rotation, e.hidden);
        let child = world.add_named(Ent {
            name: name.to_ascii_lowercase(),
            class: "actor".into(),
            origin,
            start_origin: origin,
            rotation,
            hidden,
            solid: true,
            bound: Some((id, Vec3::ZERO)),
            bound_bone: Some(bone.clone()),
            ..Default::default()
        });
        give_body(world, assets, child, part, 1., None);
    }
}

/// Put every part where its bone is now, and show, hide or remove it with the whole.
pub(super) fn hang(world: &mut World) {
    for id in 0..world.ents.len() {
        let (Some(bone), Some((whole, _))) = (&world.ents[id].bound_bone, world.ents[id].bound) else { continue };
        let Some(e) = world.ents.get(whole) else { continue };
        let at = e.actor.as_ref().and_then(|a| a.bone(bone)).map(|b| (e.origin + e.rotation * b.translation, e.rotation * b.rotation));
        let (hidden, removed, alpha) = (e.hidden, e.removed, e.alpha);
        let part = &mut world.ents[id];
        part.hidden = hidden;
        part.removed |= removed;
        // The m7l1b crate creature is itself quite clear; its crates aren't.
        if part.class == "actor" {
            part.alpha = alpha;
        }
        if let Some((origin, rotation)) = at {
            (part.origin, part.rotation) = (origin, rotation);
        }
    }
}

/// A model whose definition makes it `ghost` or `notsolid` on spawning (effect emitters, most of
/// them) stops nothing: it gets no prop box.
fn ghost_model(assets: &mut Assets, path: &str) -> bool {
    let Ok(text) = crate::arena::models::expand(assets, path) else { return false };
    crate::arena::actors::rig::sections(&text).server.iter().any(|(command, _)| command.eq_ignore_ascii_case("ghost") || command.eq_ignore_ascii_case("notsolid"))
}

/// Everything the map places that lives by its skeleton gets a body before the scripts start.
pub fn place_cast(world: &mut World, assets: &mut Assets, map: &crate::bsp::Bsp) {
    let Ok(classes) = crate::arena::models::class_index(assets) else { return };
    let mut meshes = BTreeMap::<String, Option<Vec<[Vec3; 3]>>>::new();
    let mut dispensers = BTreeMap::<String, Option<arsenal::Dispenser>>::new();
    let mut names = BTreeMap::<String, Option<String>>::new();
    let mut pickups = BTreeMap::<String, Option<(arsenal::Pickup, String)>>::new();
    let mut ghosts = BTreeMap::<String, bool>::new();
    let mut explosives = BTreeMap::<String, Option<(quake::Explosive, f32)>>::new();
    let mut boneless = BTreeMap::<String, bool>::new();
    for (id, e) in map.entities.iter().enumerate() {
        if let Some(health) = e.get("health").and_then(|h| h.parse::<f32>().ok()) {
            if world.ents[id].model.is_some() {
                world.ents[id].durability = Some(health);
            }
        }
        // A trigger marked `destructible` or `triggerondamage` with no health goes at the first hit.
        let marked = |key: &str| e.iter().any(|(k, v)| k.eq_ignore_ascii_case(key) && v.trim() != "0");
        if world.ents[id].volume.is_some() && world.ents[id].durability.is_none() && (marked("destructible") || marked("triggerondamage")) {
            world.ents[id].durability = Some(f32::MIN_POSITIVE);
        }
        let Some(path) = crate::arena::models::entity_model(e, &classes) else { continue };
        if let Some(name) = names.entry(path.clone()).or_insert_with(|| super::super::display::name_of(assets, &path)) {
            world.ents[id].keys.entry("archetype".into()).or_insert_with(|| name.clone());
        }
        world.ents[id].dispenser = dispensers.entry(path.clone()).or_insert_with(|| arsenal::dispenser_of(assets, &path)).clone();
        if !crate::arena::models::baked_into_map(e) {
            if let Some((explosive, health)) = explosives.entry(path.clone()).or_insert_with(|| quake::explosive_of(assets, &path)) {
                let mut explosive = explosive.clone();
                if let Some(damage) = e.get("dmg").and_then(|d| d.trim().parse().ok()) {
                    explosive.damage = damage;
                }
                let own = e.get("health").and_then(|h| h.trim().parse::<f32>().ok());
                world.ents[id].durability = Some(own.unwrap_or(*health));
                world.ents[id].explosive = Some(explosive);
            }
        }
        let pickup = pickups.entry(path.clone()).or_insert_with(|| arsenal::pickup_of(assets, &path)).clone();
        // Items, and collectibles under any classname (`secret_goldenstarship_*`).
        if crate::arena::models::is_item_class(e) || pickup.as_ref().is_some_and(|p| matches!(p.0, arsenal::Pickup::Secret)) {
            world.ents[id].pickup = pickup;
        } else if !crate::arena::models::baked_into_map(e) && !e.contains_key("notsolid") && !*ghosts.entry(path.clone()).or_insert_with(|| ghost_model(assets, &path)) {
            // A prop stops people as the box around what it looks like. The definitions' own `setsize`
            // boxes don't all match their meshes, or the heights the map's triggers expect. Shots, and what sees
            // along them, meet only what is drawn: they test the mesh unless a definition says `usebbox`, and none
            // does (gamex86.dll's own help). One wrecked hall section of m6-deck8 has an enemy standing in it.
            let mesh = meshes.entry(path.clone()).or_insert_with(|| crate::arena::models::vertex_mesh(assets, &path));
            if let Some(mesh) = mesh {
                let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.).unwrap_or(1.);
                let turn = crate::decorations::rotation(e);
                let origin = world.ents[id].origin;
                let mesh = mesh.iter().map(|t| t.map(|p| origin + turn * (p * scale))).collect::<Vec<_>>();
                let Some((lo, hi)) = crate::arena::models::bounds_of(&mesh) else { continue };
                // Too thin or too tall to be something a person would be stopped by.
                if (hi - lo).min_element() >= 4. && (hi - lo).max_element() <= 512. {
                    world.ents[id].collider = Some(crate::collision::Collider::boxed_mesh(&mesh, lo, hi));
                    // Whether it is solid at the start was settled when it was made (spawn flag 1).
                    if std::env::var_os("ARENAVM_PROPS").is_some() {
                        println!("prop {id} {} {path}: {lo:.0} to {hi:.0}", world.ents[id].name);
                    }
                }
            }
        }
        if crate::arena::models::baked_into_map(e) || crate::arena::models::is_item_class(e) {
            continue;
        }
        // What the map places that lives: a body on a skeleton, or an effect (steam, sparks).
        let live = crate::arena::models::is_live(assets, &path, e);
        if !live && !*boneless.entry(path.clone()).or_insert_with(|| crate::arena::models::boneless(assets, &path)) {
            continue;
        }
        let Some(rig) = rig_for(world, assets, &path).filter(|r| live || r.effect || r.classname == "actor") else { continue };
        let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0. && *s <= 100.);
        world.ents[id].rotation = crate::decorations::rotation(e);
        give_body(world, assets, id, rig, scale.unwrap_or(1.), e.get("anim").map(String::as_str));
        // A map entity's keys may be commands to it, as if a script had said them on spawning.
        let on = |key: &str| e.iter().any(|(k, v)| k.eq_ignore_ascii_case(key) && v != "0");
        if on("hide") {
            world.ents[id].hidden = true;
        }
        if on("notsolid") {
            world.ents[id].solid = false;
        }
        if let Some(actor) = &mut world.ents[id].actor {
            if on("ai_off") {
                actor.ai = false;
            }
            for (key, value) in e {
                match key.to_ascii_lowercase().as_str() {
                    "health" => {
                        if let Ok(v) = value.parse() {
                            actor.health = v;
                            actor.max_health = v;
                        }
                    }
                    "actortype" => actor.actor_type = value.to_ascii_lowercase(),
                    "useactorweapon" => actor.weapon = value.to_ascii_lowercase(),
                    "statemap" | "masterstatemap" => actor.statemap = value.replace('\\', "/").to_ascii_lowercase(),
                    _ => {}
                }
            }
        }
    }
}

/// `model` given to a character: it wears the new body where it stands, keeping its name and
/// whether its AI is on. False when the model gives no character.
pub fn change_body(world: &mut World, assets: &mut Assets, id: usize, model: &str) -> bool {
    let Some(rig) = rig_for(world, assets, model) else { return false };
    let ai = world.ents[id].actor.as_ref().map(|a| a.ai);
    // The new body draws a weapon of its own; what the old one held goes with it.
    if let Some(held) = world.ents[id].actor.as_mut().and_then(|a| a.carried.take()) {
        world.ents[held].removed = true;
    }
    world.ents[id].keys.insert("model".into(), model.to_owned());
    give_body(world, assets, id, rig, 1., None);
    if let (Some(ai), Some(actor)) = (ai, &mut world.ents[id].actor) {
        actor.ai = ai;
    }
    true
}

/// A script's `spawn` of something with a model gets a body too.
pub fn spawned(world: &mut World, assets: &mut Assets, id: usize) {
    let Some(model) = world.ents[id].keys.get("model").cloned() else { return };
    if !model.to_ascii_lowercase().ends_with(".tik") {
        return;
    }
    match rig_for(world, assets, &model) {
        Some(rig) => {
            give_body(world, assets, id, rig, 1., None);
        }
        None => show_prop(world, id),
    }
}

/// A character spawned by its model file is a live one. One spawned as a `script_model` is only
/// its likeness, flown along a path by its script (`globalFlyin_SpawnLaunch`).
pub fn spawned_by_file(world: &mut World, id: usize) {
    if world.ents[id].actor.as_ref().is_some_and(|a| a.rig.is_actor()) {
        world.ents[id].class = "actor".into();
    }
}

/// A model with no skeleton, made in play, is drawn as the map's own props are, by the renderer.
pub fn show_prop(world: &mut World, id: usize) {
    if !world.ents[id].prop {
        world.ents[id].prop = true;
        world.new_props.push(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn the_skin_follows_the_character_scale() {
        let rig = Rc::new(Rig::fixture(&[("idle", 4)]));
        let mut actor = Actor::new(rig, 2.);
        let handle = Rc::new(std::cell::RefCell::new(actors::LiveSurface { positions: vec![], colors: vec![], min: Vec3::ZERO, max: Vec3::ZERO }));
        actor.live = vec![handle.clone()];
        actor.skin(None, 0., true);
        let surface = handle.borrow();
        assert_eq!(surface.positions, [vec3(0., 0., 2.), vec3(2., 0., 2.), vec3(4., 0., 2.)]);
        assert_eq!((surface.min, surface.max), (vec3(0., 0., 2.), vec3(4., 0., 2.)));
    }

    #[test]
    fn a_characters_likeness_is_a_prop_and_one_spawned_by_file_is_live() {
        let (mut w, mut assets) = world();
        let mut rig = Rig::fixture(&[("idle", 4)]);
        rig.classname = "actor".into();
        w.rigs.insert("models/char/lurker.tik".into(), Some(Rc::new(rig)));
        let mut spawn = |words: &[&str]| {
            let words = words.iter().map(|word| Value::Str((*word).into())).collect::<Vec<_>>();
            let Reply::Value(Value::Entity(id)) = (Binding { world: &mut w, assets: &mut assets }).command(None, None, "spawn", &words) else { panic!("an entity") };
            (w.ents[id].class.clone(), w.ents[id].on_rails())
        };
        assert_eq!(spawn(&["script_model", "model", "char/lurker.tik"]), ("script_model".to_owned(), true));
        assert_eq!(spawn(&["char/lurker.tik"]), ("actor".to_owned(), false));
    }

    #[test]
    fn a_model_can_be_spawned_by_its_file() {
        let (mut w, mut assets) = world();
        w.rigs.insert("models/char/snake.tik".into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let words = ["char/Snake.tik", "origin", "10 20 30", "angles", "0 90 0", "scale", "1.7"].map(|word| Value::Str(word.into()));
        let reply = Binding { world: &mut w, assets: &mut assets }.command(None, None, "spawn", &words);
        let Reply::Value(Value::Entity(id)) = reply else { panic!("an entity") };
        let e = &w.ents[id];
        assert_eq!(e.origin, vec3(10., 20., 30.));
        let actor = e.actor.as_ref().expect("a body");
        assert!((actor.facing - 90.).abs() < 0.01);
        assert_eq!(e.key("scale"), Some("1.7"));
        // Scripts stand an empty model where something can be scanned (`globalArchetype_Setup`).
        let mut thing = Rig::fixture(&[("idle", 1)]);
        thing.classname = "script_model".into();
        w.rigs.insert("models/fx/fx-dummy.tik".into(), Some(Rc::new(thing)));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let Reply::Value(Value::Entity(id)) = binding.command(None, None, "spawn", &[Value::Str("fx/fx-dummy.tik".into())]) else { panic!("an entity") };
        binding.command(None, Some(id), "archetype", &[Value::Str("DoorPanel".into())]);
        assert_eq!(w.ents[id].key("archetype"), Some("DoorPanel"));
    }

    #[test]
    fn a_part_hangs_from_its_bone_and_one_bodys_shots_pass_its_parts() {
        let mut w = World::default();
        let mut assets = crate::assets::Assets::fixture();
        let boss = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let other = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let bone = w.ents[boss].actor.as_ref().unwrap().rig.skeleton.bones[0].name.clone();
        let arms = ["left_arm", "right_arm"].map(|name| {
            let arm = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            let e = &mut w.ents[arm];
            (e.name, e.bound, e.bound_bone) = (name.into(), Some((boss, Vec3::ZERO)), Some(bone.clone()));
            arm
        });
        w.ents[boss].origin = vec3(100., 20., 0.);
        w.ents[boss].hidden = true;
        hang(&mut w);
        let there = w.ents[boss].actor.as_ref().unwrap().bone(&bone).unwrap().translation;
        assert!(w.ents[arms[0]].origin.distance(vec3(100., 20., 0.) + w.ents[boss].rotation * there) < 0.01);
        assert!(w.ents[arms[0]].hidden, "unseen while the whole is");
        assert_eq!((w.part_of(boss, "Left_Arm"), w.part_of(boss, "right_arm"), w.part_of(other, "left_arm")), (Some(arms[0]), Some(arms[1]), None));
        assert!(w.one_body(boss, arms[0]) && w.one_body(arms[0], arms[1]) && !w.one_body(other, arms[0]) && !w.one_body(other, boss));
        w.ents[boss].removed = true;
        hang(&mut w);
        assert!(w.ents[arms[1]].removed);
    }

    #[test]
    fn a_character_warped_to_a_node_faces_its_way_and_a_new_body_leaves_no_old_gun() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "", None);
        let rotation = Quat::from_rotation_z(135f32.to_radians());
        // As a map gives it: the direction is only a key.
        let mark = w.add_named(Ent { name: "mark".into(), class: "info_pathnode".into(), origin: vec3(28., 1488., 0.), ..Default::default() });
        w.ents[mark].keys.insert("angle".into(), "135".into());
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "warpto", &[Value::Str("mark".into())]);
        run(&mut w, &mut assets, None, 0.2);
        assert!((w.ents[id].actor.as_ref().unwrap().facing - 135.).abs() < 0.1);
        assert!((w.ents[id].rotation * Vec3::X).distance(rotation * Vec3::X) < 0.01);
        assert_eq!(w.ents[id].origin.truncate(), glam::vec2(28., 1488.));

        let held = w.add_named(Ent { name: "gun".into(), class: "weapon".into(), ..Default::default() });
        w.ents[id].actor.as_mut().unwrap().carried = Some(held);
        let other = Rc::new(Rig::fixture(&[("idle", 4)]));
        w.rigs.insert("models/other.tik".into(), Some(other));
        assert!(change_body(&mut w, &mut assets, id, "other.tik"));
        assert!(w.ents[held].removed);
    }
}
