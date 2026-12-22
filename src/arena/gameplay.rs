//! Gameplay databases (`.gdb`, as `global/gameplay.gdb`): named objects of typed values, which a
//! model's definition joins with `archetype <name>`. An object is
//!
//! ```text
//! OBJECT <name> <category>
//! {
//!     float health 1800
//!     string InteractiveType Enemy
//!     OBJECT <child> <category> { ... }
//! }
//! ```
//!
//! Names and keys are matched without case. A value of `N/A` means none. A later object of the
//! same name adds to and overrides an earlier one.
use crate::assets::Assets;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object {
    pub category: String,
    pub values: BTreeMap<String, String>,
    pub children: BTreeMap<String, Object>,
}

impl Object {
    pub fn text(&self, key: &str) -> Option<&str> {
        self.values.get(&key.to_ascii_lowercase()).map(String::as_str).filter(|v| !v.eq_ignore_ascii_case("n/a"))
    }
    pub fn number(&self, key: &str) -> Option<f32> {
        self.text(key)?.parse().ok()
    }
    pub fn child(&self, name: &str) -> Option<&Object> {
        self.children.get(&name.to_ascii_lowercase())
    }
    fn merge(&mut self, other: Object) {
        self.category = other.category;
        self.values.extend(other.values);
        for (name, child) in other.children {
            self.children.entry(name).or_default().merge(child);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gameplay {
    pub objects: BTreeMap<String, Object>,
}

impl Gameplay {
    /// Every `.gdb` file under `global/`, in name order.
    pub fn load(assets: &mut Assets) -> Self {
        let mut out = Self::default();
        let files = assets.names().filter(|n| n.starts_with("global/") && n.ends_with(".gdb")).map(str::to_owned).collect::<Vec<_>>();
        for file in files {
            if let Ok(bytes) = assets.read(&file) {
                out.add(&String::from_utf8_lossy(&bytes));
            }
        }
        out
    }
    pub fn parse(text: &str) -> Self {
        let mut out = Self::default();
        out.add(text);
        out
    }
    pub fn add(&mut self, text: &str) {
        // Objects being read, innermost last, each with its name.
        let mut open: Vec<(String, Object)> = Vec::new();
        let mut pending: Option<(String, Object)> = None;
        for line in text.lines() {
            let line = line.split("//").next().unwrap_or("").trim();
            let mut words = line.split_whitespace();
            let Some(first) = words.next() else { continue };
            match first {
                "OBJECT" => {
                    let name = words.next().unwrap_or("").to_ascii_lowercase();
                    let category = words.next().unwrap_or("").to_owned();
                    pending = Some((name, Object { category, ..Object::default() }));
                }
                "{" => open.extend(pending.take()),
                "}" => {
                    let Some((name, object)) = open.pop() else { continue };
                    let into = match open.last_mut() {
                        Some((_, parent)) => &mut parent.children,
                        None => &mut self.objects,
                    };
                    into.entry(name).or_default().merge(object);
                }
                kind if kind.eq_ignore_ascii_case("float") || kind.eq_ignore_ascii_case("string") => {
                    let (Some(key), Some((_, object))) = (words.next(), open.last_mut()) else { continue };
                    let value = words.collect::<Vec<_>>().join(" ");
                    object.values.insert(key.to_ascii_lowercase(), value.trim_matches('"').to_owned());
                }
                _ => {}
            }
        }
    }
    /// An object's inner object, with what it doesn't give taken from the outermost object of the
    /// same name, as every character's `PainChance` is (gamex86.dll `0x10221cbc`, `0x102214d4`).
    pub fn inner(&self, object: &Object, name: &str) -> Option<Object> {
        let own = object.child(name)?.clone();
        let mut whole = self.object(name).cloned().unwrap_or_default();
        whole.merge(own);
        Some(whole)
    }
    pub fn object(&self, name: &str) -> Option<&Object> {
        self.objects.get(&name.trim_matches('"').to_ascii_lowercase())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_objects_children_and_later_overrides() {
        let g = Gameplay::parse(
            "// Gameplay File\nOBJECT Stalker\t\tAliens\n{\n    OBJECT PainChance\t\tDamageType\n    {\n        float phaser\t0.4\n    }\n\n    float health\t\t1800\n    string RadarDescription\t\tStalkerRadar\n    string startammo N/A\n}\nOBJECT Big Defines\n{\n    float value 1e+006\n}\nOBJECT stalker Aliens\n{\n    float fov 360\n}\n",
        );
        let s = g.object("STALKER").unwrap();
        assert_eq!(s.category, "Aliens");
        assert_eq!(s.number("Health"), Some(1800.));
        assert_eq!(s.number("fov"), Some(360.));
        assert_eq!(s.text("radardescription"), Some("StalkerRadar"));
        assert_eq!(s.text("startammo"), None);
        assert_eq!(s.child("painchance").unwrap().number("phaser"), Some(0.4));
        assert_eq!(g.object("\"Big\"").unwrap().number("value"), Some(1e6));
    }
}
