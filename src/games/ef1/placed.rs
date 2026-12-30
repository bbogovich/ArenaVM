//! The models that stand in its maps, besides those the map compiler built into the world
//! (`misc_model`: the maps' own vertices are where the models would be).
use crate::{
    assets::Assets,
    bsp::{tokens, vector, Bsp},
    collision::World,
    decorations::{rotation, Catalog},
    parts::{Assembly, Model, Part, Placed, Skin},
    skeletal::Transform,
};
use super::fixtures;
use crate::arena::script::{fixtures::Version, turrets, world::PLACED_BASE};
use anyhow::Result;
use macroquad::prelude::*;
use std::{collections::BTreeMap, rc::Rc};

/// Frames a second of a model that goes round its frames by itself (assumed).
const CYCLE: f32 = 10.;
/// A `misc_model_breakable` with this spawn flag goes round its frames: of those whose models have
/// several, 108 have it and 81 don't.
const ANIMATED: u32 = 2;
/// Frames a second of one that only a script takes through its frames: it rests until then.
const SCRIPTED: f32 = 20.;
/// Whether scripts may take a thing through its model's frames: those with a name for scripts or a
/// script of their own, and that don't go round by themselves.
pub(super) fn scripted(e: &BTreeMap<String, String>) -> bool {
    let flags = e.get("spawnflags").and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0);
    e.get("classname").is_some_and(|c| c.eq_ignore_ascii_case(fixtures::BREAKABLE)) && flags & ANIMATED == 0 && ["targetname", "script_targetname", "usescript", "spawnscript"].iter().any(|key| e.contains_key(*key))
}
/// An item with this one hangs where it is, as in the stock format's game (assumed).
pub(super) const SUSPENDED: u32 = 1;

/// What the game's item list says about one that can lie on the floor.
#[derive(Debug, PartialEq)]
pub(super) struct Item {
    pub model: String,
    pub min: Vec3,
    pub max: Vec3,
}
/// `ext_data/items.dat`: blocks of a key and a value a line, by class name in lower case.
fn items(text: &str) -> Result<BTreeMap<String, Item>> {
    let mut out = BTreeMap::new();
    for block in text.split('{').skip(1) {
        let block = block.split('}').next().unwrap_or_default();
        let mut keys = BTreeMap::new();
        for line in block.lines() {
            let line = line.split("//").next().unwrap_or_default().trim();
            if let Some((key, value)) = line.split_once(char::is_whitespace) {
                keys.insert(key.to_ascii_lowercase(), value.trim());
            }
        }
        let (Some(class), Some(model)) = (keys.get("classname"), keys.get("worldmodel")) else { continue };
        let size = |key, or| keys.get(key).and_then(|v| vector(v)).unwrap_or(or);
        out.insert(
            class.to_ascii_lowercase(),
            Item { model: tokens(model)?.concat(), min: size("min", vec3(-16., -16., -2.)), max: size("max", Vec3::splat(16.)) },
        );
    }
    Ok(out)
}
/// The model an entity stands there as, apart from items.
fn model_of(e: &BTreeMap<String, String>) -> Option<&str> {
    // What a brush model wears besides its brushes comes second; what a replicator can make is
    // not there until it is asked for (assumed).
    let class = e.get("classname")?.to_ascii_lowercase();
    if class.starts_with("npc_") || class == "misc_replicator_item" {
        return None;
    }
    [e.get("model"), e.get("model2")].into_iter().flatten().map(|m| m.as_str()).find(|m| {
        let m = m.to_ascii_lowercase();
        m.ends_with(".md3") || m.ends_with(".mdr")
    })
}

pub fn load(assets: &mut Assets, map: &Bsp, _name: &str) -> Result<Catalog> {
    let list = if assets.contains("ext_data/items.dat") { items(&String::from_utf8_lossy(&assets.read("ext_data/items.dat")?))? } else { BTreeMap::new() };
    let mut out = Catalog { placements: vec![], parts: vec![], baked: 0, deferred: vec![] };
    let mut models = BTreeMap::<String, Option<Rc<Model>>>::new();
    let mut world = None;
    for (id, e) in map.entities.iter().enumerate() {
        let class = e.get("classname").map(|c| c.to_ascii_lowercase()).unwrap_or_default();
        if class == "misc_model" {
            out.baked += 1;
            continue;
        }
        let flags = e.get("spawnflags").and_then(|s| s.trim().parse::<u32>().ok()).unwrap_or(0);
        let Some(mut origin) = e.get("origin").and_then(|o| vector(o)).filter(|_| map.difficulty.allows(flags)) else { continue };
        let item = list.get(&class);
        let mut load = |name: &str| {
            let model = models.entry(name.to_ascii_lowercase()).or_insert_with(|| Model::load(assets, name).map_err(|error| println!("Placed model {name}: {error:#}")).ok());
            model.clone()
        };
        let fixture = fixtures::fixture(e);
        let changes = fixture.is_some_and(|f| f.changes());
        let moves = changes || e.contains_key("targetname");
        let turret = super::turrets::is_turret(e);
        for (nth, (name, off)) in fixtures::models(e, id).into_iter().enumerate() {
            let Some(model) = load(&name) else {
                out.deferred.push((id, name));
                continue;
            };
            let turn = rotation(e);
            let at = Transform { translation: origin + turn * off, rotation: turn };
            // A turret's arm and head turn by themselves, and go as it breaks.
            let parent = match nth {
                1 if turret => Some(PLACED_BASE * turrets::ARM + id),
                2 if turret => Some(PLACED_BASE * turrets::HEAD + id),
                _ => moves.then_some(Version::Whole.drawn_as(id)),
            };
            let mut place = |model, parent, cycles: Option<f32>| out.parts.push(Placed { entity: id, assembly: Assembly::single(Part::new(model, Skin::default())), at, parent, cycles, once: cycles.is_some() });
            // A head's own frames are its barrels', gone through once for each round of firing.
            place(model, parent, (turret && nth == 2).then_some(super::turrets::BARREL_FRAMES));
            if turret && nth == 0 {
                if let Some(model) = load(super::turrets::models(e)[3]) {
                    place(model, Some(Version::Broken.drawn_as(id)), None);
                }
            }
        }
        if fixtures::names_none(e) {
            continue;
        }
        let Some(name) = item.map(|i| i.model.as_str()).or_else(|| model_of(e)) else { continue };
        let Some(model) = load(name) else {
            out.deferred.push((id, name.to_owned()));
            continue;
        };
        if let Some(item) = item.filter(|_| flags & SUSPENDED == 0) {
            if world.is_none() {
                world = Some(World::from_bsp(map)?);
            }
            origin = dropped(world.as_ref().unwrap(), origin, item);
        }
        let cycles = (class == fixtures::BREAKABLE && flags & ANIMATED != 0 && model.frames() > 1).then_some(CYCLE);
        let told = scripted(e) && model.frames() > 1;
        let at = Transform { translation: origin, rotation: rotation(e) };
        // Named ones can be hidden and moved by scripts, items are picked up and some change, so
        // these take a transform.
        let own = (item.is_some() || moves || told) && !e.get("model").is_some_and(|m| m.starts_with('*'));
        let mut place = |model, version: Version, cycles, once| {
            out.parts.push(Placed { entity: id, assembly: Assembly::single(Part::new(model, Skin::default())), at, parent: own.then_some(version.drawn_as(id)), cycles, once });
        };
        place(model, Version::Whole, cycles.or(told.then_some(SCRIPTED)), told);
        // One whose other version the packs lack shows nothing then (assumed).
        for (version, name) in fixtures::versions(e, name) {
            if let Some(model) = load(&name) {
                place(model, version, None, false);
            }
        }
    }
    Ok(out)
}
/// Where an item let go at `from` comes to lie; where it is if there is no floor or no room.
pub(super) fn dropped(world: &World, from: Vec3, item: &Item) -> Vec3 {
    let (middle, half) = ((item.min + item.max) * 0.5, (item.max - item.min) * 0.5);
    let start = from + middle;
    let trace = world.sweep(start, start - Vec3::Z * 4096., half);
    if trace.start_solid || trace.fraction >= 1. { from } else { from - Vec3::Z * (4096. * trace.fraction) }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A block as in the game's list, made up.
    const LIST: &str = "// fields\n//min VECTOR\n{\nitemname A\nclassname Weapon_A // it\nworldmodel models/a/a_w.md3\n}\n{ \nclassname\tammo_b\nworldmodel \"models/b.md3\"\nmin -8 -8 -4\nmax 8 8 4\n}\n{\nclassname nothing\n}\n";

    #[test]
    fn items_name_what_lies_on_the_floor() {
        let list = items(LIST).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list["weapon_a"], Item { model: "models/a/a_w.md3".into(), min: vec3(-16., -16., -2.), max: Vec3::splat(16.) });
        assert_eq!((list["ammo_b"].model.as_str(), list["ammo_b"].min), ("models/b.md3", vec3(-8., -8., -4.)));
    }
    #[test]
    fn an_item_falls_to_the_floor() {
        let world = World::from_bsp(&Bsp::two_boxes()).unwrap();
        let item = Item { model: String::new(), min: vec3(-16., -16., -2.), max: Vec3::splat(16.) };
        assert!((dropped(&world, vec3(200., 200., 60.), &item).z - 2.).abs() < 0.1);
        assert_eq!(dropped(&world, vec3(2000., 0., 60.), &item).z, 60., "no floor");
    }
    #[test]
    fn an_entity_names_its_model() {
        let entity = |keys: &[(&str, &str)]| keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        assert_eq!(model_of(&entity(&[("classname", "misc_model_breakable"), ("model", "models/A.MD3")])), Some("models/A.MD3"));
        assert_eq!(model_of(&entity(&[("classname", "func_usable"), ("model", "*4"), ("model2", "models/b.md3")])), Some("models/b.md3"));
        assert_eq!(model_of(&entity(&[("classname", "func_door"), ("model", "*4")])), None);
        assert_eq!(model_of(&entity(&[("classname", "misc_replicator_item"), ("model", "models/b.md3")])), None);
    }
}
