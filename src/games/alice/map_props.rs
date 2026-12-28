//! Which of Alice's scripted props stand in a map as scenery.
use crate::decorations::{model_facts, read_model_clip, rotation, Baked, Catalog, Model, Placement, Surface};
use crate::{assets::Assets, bsp::{vector, Bsp}, skeletal::Transform, texture};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use std::{collections::{BTreeMap, BTreeSet, HashMap}, rc::Rc};

type Entity = BTreeMap<String, String>;

/// A map's placed models as its scripts leave them at the start: what they hide, move or take over
/// is left to the map's controller.
pub fn load(assets: &mut Assets, map: &Bsp, name: &str) -> Result<Catalog> {
    let script = format!("maps/{name}.scr");
    let calls = Calls::load(assets, &script)?;
    let mut baked = HashMap::from([(0, Baked::new(map, 0))]);
    let mut models = BTreeMap::<(String, String), Rc<Model>>::new();
    let mut result = Catalog {
        placements: vec![],
        parts: vec![],
        baked: 0,
        deferred: vec![],
    };
    for (id, e) in map.entities.iter().enumerate() {
        let Some(model) = model_name(e) else {
            continue;
        };
        let class = e
            .get("classname")
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !candidate(&class, &model) || owned(name, e, &model) {
            continue;
        }
        if e.get("make_static").is_some_and(|s| s == "1") {
            result.baked += 1;
            continue;
        }
        let flags = e
            .get("spawnflags")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        if !map.difficulty.allows(flags) {
            continue;
        }
        let target = e.get("targetname").map(String::as_str).unwrap_or("");
        let mut actions = calls.0.get(target).cloned().unwrap_or_default();
        // Funhouse_World_Init lays these six fixtures sideways on the mirror
        // wall. rotateZupto addresses the source angle vector's roll (X axis).
        // Their flame surfaces are already baked into the BSP at this pose.
        let entrance_lamp = name == "funhouse" && target == "begin_lamps";
        if entrance_lamp {
            actions.retain(|(method, args)| method != "rotatezupto" || args != "270");
        }
        let sky = model.contains("sky") || model == "bookstacks";
        // Existing sky presentations keep their established placement policy.
        let unsupported = flags & !0x700 != 0
            || (!sky
                && actions.iter().any(|(method, _)| {
                    ![
                        "anim",
                        "bind",
                        "notsolid",
                        "solid",
                        "stationary",
                        "rendereffects",
                        "noshadow",
                    ]
                    .contains(&method.as_str())
                }));
        if unsupported {
            result.deferred.push((
                id,
                "conditional visibility or unsupported scripted movement".into(),
            ));
            continue;
        }
        let Some(origin) = e.get("origin").and_then(|s| vector(s)) else {
            continue;
        };
        let mut pose = Transform {
            translation: origin,
            rotation: if entrance_lamp {
                Quat::from_rotation_x(270f32.to_radians())
            } else {
                rotation(e)
            },
        };
        let mut parent = None;
        let bindings: BTreeSet<_> = actions
            .iter()
            .filter(|(method, _)| method == "bind")
            .map(|(_, args)| args.trim().trim_start_matches('$'))
            .collect();
        if !bindings.is_empty() {
            let candidates: Vec<_> = map
                .entities
                .iter()
                .filter(|e| {
                    bindings.len() == 1
                        && e.get("targetname")
                            .is_some_and(|t| bindings.contains(t.as_str()))
                })
                .collect();
            if candidates.len() != 1 || !parent_supported(name, candidates[0]) {
                result
                    .deferred
                    .push((id, "binding requires its map controller".into()));
                continue;
            }
            let p = candidates[0];
            parent = p
                .get("model")
                .and_then(|s| s.strip_prefix('*'))
                .and_then(|s| s.parse().ok())
                .filter(|&i| i < map.models.len());
            if parent.is_none() {
                result
                    .deferred
                    .push((id, "binding is not an inline map model".into()));
                continue;
            }
            let base = p
                .get("origin")
                .and_then(|s| vector(s))
                .context("Missing decoration parent origin")?;
            pose = relative_pose(
                pose,
                Transform {
                    translation: base,
                    rotation: rotation(p),
                },
            );
        }
        let mut clip = crate::games::alice::ambient_animation::clip(name, e).map(str::to_owned);
        if clip.is_none() {
            let clips: BTreeSet<_> = actions
                .iter()
                .filter(|(m, _)| m == "anim")
                .map(|(_, a)| a.as_str())
                .collect();
            if clips.len() > 1 {
                result
                    .deferred
                    .push((id, "animation changes with scripted state".into()));
                continue;
            }
            clip = clips.first().map(|s| s.to_string());
        }
        let key = (model.clone(), clip.clone().unwrap_or_default());
        if !models.contains_key(&key) {
            let path = format!("models/{model}.tik");
            let meta = model_facts(&String::from_utf8_lossy(&assets.read(&path)?))?;
            if meta.invisible {
                result.deferred.push((id, "model initially hidden".into()));
                continue;
            }
            let (mut def, tan) = read_model_clip(
                assets,
                &model,
                clip.as_deref().or(meta.clip.as_deref()),
            )
            .with_context(|| format!("Decoration {name}/{id}: {model}"))?;
            // Root and kelp contain undeclared surface names in the original
            // mesh. A sole declared image is unambiguous; never guess between
            // different skins or replace an explicitly declared surface.
            if let Some(skin) = def.skins.values().next().cloned() {
                if def.skins.values().all(|s| s == &skin) {
                    def.skins.entry("all".into()).or_insert(skin);
                }
            }
            let surfaces = tan
                .surfaces
                .into_iter()
                .filter(|s| !meta.hidden.contains("all") && !meta.hidden.contains(&s.name))
                .map(|s| Surface {
                    detail: s.detail,
                    name: s.name,
                    uv: s.uv,
                    indices: s.indices,
                    frames: Rc::new(s.frames),
                })
                .collect();
            models.insert(
                key.clone(),
                Rc::new(Model {
                    def,
                    surfaces,
                    frame_time: tan.frame_time,
                    offset: meta.offset,
                }),
            );
        }
        let model_data = models[&key].clone();
        let scale = e
            .get("scale")
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(1.);
        ensure!(
            scale.is_finite() && scale > 0. && scale <= 100.,
            "Invalid decoration scale {name}/{id}"
        );
        pose.translation += pose.rotation * (model_data.offset * scale);
        let placement = Placement {
            entity: id,
            name: model,
            scale: scale * model_data.def.scale,
            pose,
            parent,
            sky,
            model: model_data,
            live: false,
        };
        let baked_model = parent.unwrap_or(0);
        if baked
            .entry(baked_model)
            .or_insert_with(|| Baked::new(map, baked_model))
            .contains(&placement)
        {
            result.baked += 1;
            continue;
        }
        result.placements.push(placement);
    }
    Ok(result)
}

fn relative_pose(child: Transform, parent: Transform) -> Transform {
    let inverse = parent.rotation.inverse();
    Transform {
        translation: inverse * (child.translation - parent.translation),
        rotation: inverse * child.rotation,
    }
}
fn model_name(e: &Entity) -> Option<String> {
    let name = e.get("model")?.replace('\\', "/").to_ascii_lowercase();
    Some(
        name.strip_prefix("models/")
            .unwrap_or(&name)
            .strip_suffix(".tik")?
            .to_owned(),
    )
}
fn candidate(class: &str, model: &str) -> bool {
    if ["c_", "w_", "prj_", "gb_", "alice"]
        .iter()
        .any(|p| model.starts_with(p))
        || ["null", "func_spline", "crying_alice", "mock_shell_alice"].contains(&model)
    {
        return false;
    }
    let effect = model.starts_with("fx_waterfall_") || model.starts_with("fx_wfall_face");
    if model.starts_with("fx_") {
        return effect;
    }
    [
        "ambient_",
        "lamp_",
        "bust_",
        "statue_",
        "skool_",
        "mushroom_",
        "garden_",
        "hedge_",
        "chess_",
        "tears_natural_",
        "utemple_kelp",
    ]
    .iter()
    .any(|p| class.starts_with(p))
        || [
            "script_model",
            "gnome_plant",
            "hatter_candle_huge",
            "hatter_teapot_huge",
            "tower_blowface",
            "tears_painting",
            "utemple_fountain02",
        ]
        .contains(&class)
}
fn owned(map: &str, e: &Entity, model: &str) -> bool {
    let name = e.get("targetname").map(String::as_str).unwrap_or("");
    [
        "lever",
        "key_skeleton",
        "leaf_ride",
        "lilypad",
        "globepuzzle",
        "obj_bitterbook",
        "beakerhand",
        "star",
        "tart",
        "taffy",
        "lollypop",
        "lolly_seed",
        "condenser",
        "altar_eyestaff_blade",
        "altar_eyestaff_eye",
        "altar_eyestaff_staff",
        "obj_door_machine01",
        "obj_door_machine02",
    ]
    .contains(&model)
        || (matches!(map, "pandemonium" | "fortress1") && model == "gnome_airship")
        || (map == "skool2"
            && [
                "floating_books1",
                "floating_cabinet1",
                "gym_light1",
                "gym_light2",
                "gym_light3",
                "jumbo_shelf1",
                "lolly_jg_beaker",
                "shrink_potion",
            ]
            .contains(&name))
        || (map == "potears3"
            && (name.ends_with("deco") || name == "turtleshellitem" || model == "table_button"))
}

/// Extract a small declarative subset. Calls are data, never an executable script.
#[derive(Default)]
struct Calls(BTreeMap<String, Vec<(String, String)>>);
impl Calls {
    fn load(assets: &mut Assets, path: &str) -> Result<Self> {
        Self::with_includes(path, |path| {
            if assets.contains(path) {
                Ok(Some(
                    String::from_utf8_lossy(&assets.read(path)?).into_owned(),
                ))
            } else {
                Ok(None)
            }
        })
    }
    fn with_includes(
        path: &str,
        mut read: impl FnMut(&str) -> Result<Option<String>>,
    ) -> Result<Self> {
        let mut out = Self::default();
        let mut pending = vec![path.to_owned()];
        let mut visited = BTreeSet::new();
        while let Some(path) = pending.pop() {
            let path = path.replace('\\', "/").to_ascii_lowercase();
            if !visited.insert(path.clone()) {
                continue;
            }
            ensure!(visited.len() <= 128, "Too many decoration script includes");
            let Some(text) = read(&path)? else {
                continue;
            };
            // Cinematic setup lives in included scripts, too. Its hidden or
            // attached props must not appear at their editor staging positions.
            for line in crate::materials::lines(&text) {
                if line.first().is_some_and(|s| s == "#include") && line.len() == 2 {
                    pending.push(line[1].clone());
                }
            }
            for (target, calls) in Self::parse(&text).0 {
                out.0.entry(target).or_default().extend(calls);
            }
        }
        Ok(out)
    }
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        for line in crate::materials::lines(text) {
            let line = line.join(" ");
            for statement in line.split(';') {
                let s = statement.trim();
                let Some(s) = s.strip_prefix('$') else {
                    continue;
                };
                let Some((target, call)) = s.split_once('.') else {
                    continue;
                };
                if target.is_empty()
                    || !target
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    continue;
                }
                let Some((method, args)) = call.split_once('(') else {
                    continue;
                };
                let Some((args, _)) = args.split_once(')') else {
                    continue;
                };
                out.0.entry(target.into()).or_default().push((
                    method.trim().to_ascii_lowercase(),
                    args.trim().trim_matches('"').into(),
                ));
            }
        }
        out
    }
}
fn parent_supported(map: &str, e: &Entity) -> bool {
    matches!(
        e.get("classname").map(String::as_str),
        Some("func_door" | "func_rotatingdoor")
    ) || crate::games::alice::moves_submodel(map, e)
}

pub fn check(assets: &mut Assets) -> Result<()> {
    let specs = texture::read_materials(assets)?;
    let (mut total, mut baked, mut deferred, mut bound) = (0, 0, 0, 0);
    let mut textures = BTreeSet::new();
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let catalog = Catalog::load(assets, &map, &name)?;
        if name == "skool1" {
            let pipe = map
                .entities
                .iter()
                .position(|e| e.get("targetname").is_some_and(|n| n == "talk_gnome_pipe"))
                .context("Missing school pipe fixture")?;
            ensure!(
                catalog.deferred.iter().any(|(id, _)| *id == pipe)
                    && !catalog.placements.iter().any(|p| p.entity == pipe),
                "Cinematic pipe appeared at its unattached editor position"
            );
        }
        for p in &catalog.placements {
            for s in &p.model.surfaces {
                let skin = p
                    .model
                    .def
                    .skins
                    .get(&s.name)
                    .or_else(|| p.model.def.skins.get("all"))
                    .with_context(|| {
                        format!(
                            "Missing decoration skin {name}/{} {} surface {}",
                            p.entity, p.name, s.name
                        )
                    })?;
                let path =
                    texture::resolve(assets, &format!("{}/{skin}", p.model.def.path), &specs)
                        .or_else(|| texture::resolve(assets, skin, &specs))
                        .context("Unresolved decoration skin")?;
                if textures.insert(path.clone()) {
                    texture::decode(assets, &path)?;
                }
                ensure!(
                    s.frames.iter().flatten().all(|v| p.point(*v).is_finite()),
                    "Invalid decoration geometry"
                );
            }
            println!("PROP {name}/{} {} parent {:?}", p.entity, p.name, p.parent);
        }
        for (id, why) in &catalog.deferred {
            println!("DEFER {name}/{id}: {why}");
        }
        println!(
            "MAP {name}: {} props, {} baked, {} deferred",
            catalog.placements.len(),
            catalog.baked,
            catalog.deferred.len()
        );
        total += catalog.placements.len();
        baked += catalog.baked;
        deferred += catalog.deferred.len();
        bound += catalog
            .placements
            .iter()
            .filter(|p| p.parent.is_some())
            .count();
    }
    ensure!(
        total > 500 && bound > 0,
        "Missing decorative placement coverage"
    );
    println!("PASS decorations: {total} placements, {bound} bound to movers, {baked} baked duplicates avoided, {deferred} scripted placements deferred, {} textures", textures.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn included_cinematics_keep_attached_props_out_of_static_placements() {
        let files = BTreeMap::from([
            ("maps/school.scr", "#include \"maps/cinematics/school.scr\"\n$lamp.anim(\"idle\");"),
            ("maps/cinematics/school.scr", "#include \"MAPS/school.scr\"\n// #include \"missing.scr\"\n$pipe.hide(); $pipe.attach($gnome, \"tag_pipe\");"),
        ]);
        let mut reads = Vec::new();
        let calls = Calls::with_includes("maps/school.scr", |path| {
            reads.push(path.to_owned());
            Ok(files.get(path).map(|s| s.to_string()))
        })
        .unwrap();
        assert_eq!(reads, ["maps/school.scr", "maps/cinematics/school.scr"]);
        assert_eq!(
            calls.0["pipe"]
                .iter()
                .map(|(method, _)| method.as_str())
                .collect::<Vec<_>>(),
            ["hide", "attach"]
        );
        assert_eq!(calls.0["lamp"], [("anim".into(), "idle".into())]);
    }
    #[test]
    fn calls_ignore_comments_and_keep_group_bindings() {
        let c = Calls::parse(
            "// $lamp.hide();\n/* $lamp.remove(); */\n$lamp.bind( $room );\n$lamp.anim(\"idle\");",
        );
        assert_eq!(
            c.0["lamp"],
            [
                ("bind".into(), "$room".into()),
                ("anim".into(), "idle".into())
            ]
        );
    }
    #[test]
    fn gameplay_props_are_not_duplicated_as_decorations() {
        let e = Entity::from([("targetname".into(), "gym_light1".into())]);
        assert!(owned("skool2", &e, "lamp_hanging02"));
        assert!(!owned("hatter1", &Entity::new(), "lamp_hanging02"));
        assert!(!candidate("script_model", "c_madhatter"));
        assert!(candidate("lamp_hanging_lantern03", "lantern3"));
    }
    #[test]
    fn parent_rotation_preserves_authored_placement_and_carries_the_prop() {
        let parent = Transform {
            translation: vec3(100., 200., 300.),
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        };
        let child = Transform {
            translation: vec3(90., 200., 250.),
            rotation: Quat::IDENTITY,
        };
        let local = relative_pose(child, parent);
        for vertex in [Vec3::ZERO, Vec3::X, vec3(3., 2., -4.)] {
            assert!(
                parent
                    .point(local.point(vertex))
                    .distance(child.point(vertex))
                    < 0.0001
            );
        }
        let moved = Transform {
            translation: vec3(100., 200., 300.),
            rotation: Quat::IDENTITY,
        };
        assert!(
            moved
                .point(local.translation)
                .distance(vec3(100., 210., 250.))
                < 0.0001
        );
    }
}
