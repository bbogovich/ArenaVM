//! What a weapon's, projectile's or explosion's definition plays when it goes off: the sounds and
//! effects on its clips, read from the definition's own events.
use super::world::{sound_path, Event, World};
use crate::arena::actors::rig::{sections, ClipEvent, Sections, When};
use crate::assets::Assets;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Default)]
pub struct Fx {
    /// Definitions with no skeleton of their own (projectiles, explosions), by path.
    models: BTreeMap<String, Option<Rc<Sections>>>,
}

/// `models/` in front of a definition's path, as the data often leaves it out.
pub fn model_path(path: &str) -> String {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    if path.starts_with("models/") {
        path
    } else {
        format!("models/{path}")
    }
}

/// A definition's sections, read once.
pub fn model(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<Sections>> {
    let path = model_path(path);
    if let Some(found) = world.fx.models.get(&path) {
        return found.clone();
    }
    let found = crate::arena::models::expand(assets, &path).ok().map(|text| Rc::new(sections(&text)));
    world.fx.models.insert(path, found.clone());
    found
}

/// The sound file a `sound` event names: a path, or an alias. An alias with no entry of its own
/// picks at random among those that add a number to it (`snd_wrist` among `snd_wrist1`..`3`).
pub fn alias(aliases: &BTreeMap<String, Vec<String>>, name: &str) -> Option<String> {
    let key = name.to_ascii_lowercase();
    let pick = |list: &[String]| (!list.is_empty()).then(|| list[macroquad::rand::gen_range(0, list.len())].clone());
    if let Some(list) = aliases.get(&key) {
        return pick(list);
    }
    let numbered = aliases
        .iter()
        .filter(|(k, _)| k.strip_prefix(key.as_str()).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())))
        .flat_map(|(_, v)| v.iter().cloned())
        .collect::<Vec<_>>();
    if let Some(found) = pick(&numbered) {
        return Some(found);
    }
    key.contains('/').then_some(key)
}

/// A `sound` or `loopsound` event at a place. Sounds don't loop yet, so a loop plays once.
pub fn sound_event(world: &mut World, aliases: &BTreeMap<String, Vec<String>>, event: &ClipEvent, at: Vec3) {
    let Some(name) = event.args.first() else { return };
    if let Some(path) = alias(aliases, name) {
        world.events.push(Event::Sound(sound_path(&path), at));
    }
}

/// A projectile or explosion goes off at `at`: what its resting clip does as it starts.
pub fn burst(world: &mut World, assets: &mut Assets, path: &str, at: Vec3) {
    let Some(model) = model(world, assets, path) else { return };
    let Some(clip) = model.clips.get("idle").or_else(|| model.clips.values().next()) else { return };
    for event in &clip.events {
        if !matches!(event.when, When::First | When::Entry | When::Frame(0)) {
            continue;
        }
        if matches!(event.command.as_str(), "sound" | "loopsound") {
            sound_event(world, &model.aliases, event, at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_alias_with_no_entry_picks_among_its_numbered_ones() {
        let mut aliases = BTreeMap::new();
        aliases.insert("snd_wrist1".to_owned(), vec!["a.wav".to_owned()]);
        aliases.insert("snd_wrist2".to_owned(), vec!["a.wav".to_owned()]);
        aliases.insert("snd_wristx".to_owned(), vec!["b.wav".to_owned()]);
        assert_eq!(alias(&aliases, "snd_wrist").as_deref(), Some("a.wav"));
        assert_eq!(alias(&aliases, "sound/x.wav").as_deref(), Some("sound/x.wav"));
        assert_eq!(alias(&aliases, "snd_none"), None);
    }
}
