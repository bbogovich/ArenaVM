//! Brush things that are there or not (`Classes::toggled`): solid and drawn while there, neither
//! once used away, and back at the next use. Spawn flag 1 starts one away; flag 8 keeps one as it
//! is, so that using it only sets off what it targets. The flags are read from the maps, which set
//! flag 1 on one of each pair of brushes that swap places, and from the game's program.

use super::world::World;
use crate::games::Classes;
use macroquad::prelude::Vec3;
use std::collections::BTreeMap;

const STARTS_AWAY: u32 = 1;
const ALWAYS_THERE: u32 = 8;

fn flags(keys: &BTreeMap<String, String>) -> u32 {
    keys.get("spawnflags").and_then(|f| f.trim().parse::<f32>().ok()).unwrap_or(0.) as u32
}
fn toggled(classes: &Classes, keys: &BTreeMap<String, String>) -> bool {
    keys.get("classname").is_some_and(|c| classes.toggled.contains(&c.as_str()))
}
/// Whether a map entity is not there when its map begins.
pub fn starts_away(classes: &Classes, keys: &BTreeMap<String, String>) -> bool {
    toggled(classes, keys) && flags(keys) & STARTS_AWAY != 0
}

impl World {
    /// Put an entity there or take it away: what is away is neither solid nor drawn. The one way
    /// to change a toggled brush's state.
    pub fn set_there(&mut self, id: usize, there: bool) {
        if let Some(e) = self.ents.get_mut(id) {
            e.hidden = !there;
            self.collision_dirty = true;
        }
    }
    /// How far along a line an entity's brushes are first met, if they are.
    pub fn met(&self, id: usize, from: Vec3, to: Vec3) -> Option<f32> {
        let shape = self.ents.get(id)?.solid_shape()?;
        Some(shape.trace(from, to, Vec3::ZERO).fraction).filter(|&far| far < 1.)
    }
    /// Where an entity sounds from: the middle of its brushes, if it is made of some.
    pub fn sounds_from(&self, id: usize) -> Vec3 {
        let Some(e) = self.ents.get(id) else { return Vec3::ZERO };
        self.box_at(id, e.origin).map_or(e.origin, |(low, high)| (low + high) * 0.5)
    }
    /// The box round its brushes, where it stands now.
    pub fn bounds_of(&self, id: usize) -> Option<(Vec3, Vec3)> {
        let e = self.ents.get(id)?;
        e.volume.or_else(|| e.model.and_then(|m| self.model_bounds.get(m)).map(|(low, high)| (e.origin + *low, e.origin + *high)))
    }
    /// What firing does to a toggled brush, whoever fires it.
    pub(super) fn use_toggled(&mut self, id: usize) {
        let Some(e) = self.ents.get(id) else { return };
        if toggled(self.rules.classes, &e.keys) && flags(&e.keys) & ALWAYS_THERE == 0 {
            let away = e.hidden;
            self.set_there(id, away);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bsp::Bsp, games::Rules};

    static CLASSES: Classes = Classes { toggled: &["func_usable", "func_wall"], ..Classes::NONE };
    static RULES: Rules = Rules { classes: &CLASSES, ..Rules::NONE };

    fn world(rules: &'static Rules, class: &str, spawnflags: &str) -> (World, usize) {
        let mut map = Bsp::two_boxes();
        map.entities = vec![[("classname", class), ("model", "*1"), ("targetname", "it"), ("spawnflags", spawnflags)]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into()];
        let world = World::new_by(&map, rules);
        let id = world.all_named("it")[0];
        (world, id)
    }

    /// TC-4 (R-EF-002.C2): a toggled brush is solid while it is there and not once used away, and
    /// flags say how one starts and whether a use moves it.
    #[test]
    fn a_toggled_brush_is_solid_while_it_is_there() {
        for (class, flags, at_first, after_one_use) in [("func_usable", "0", true, false), ("func_usable", "1", false, true), ("func_usable", "8", true, true), ("func_wall", "0", true, false), ("func_wall", "1", false, true)] {
            let (mut w, id) = world(&RULES, class, flags);
            assert_eq!(w.colliders().len() == 1, at_first, "{flags} at first");
            w.fire(id);
            assert_eq!(w.colliders().len() == 1, after_one_use, "{flags} after a use");
            assert_eq!(w.render_id(id).is_some(), after_one_use, "{flags} drawn");
            w.fire(id);
            assert_eq!(w.colliders().len() == 1, at_first, "{flags} after two");
        }
        // Another game's entity of that name, or another class, is left alone.
        for (rules, class) in [(&Rules::NONE, "func_usable"), (&Rules::NONE, "func_wall"), (&RULES, "func_static")] {
            let (mut w, id) = world(rules, class, "1");
            assert_eq!(w.colliders().len(), 1);
            w.fire(id);
            assert_eq!(w.colliders().len(), 1);
        }
    }
}
