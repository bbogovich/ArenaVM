//! Keys for the game's own commands (`+forward`, `+use`, `warpinv 1`), which its controls screen
//! lists. Each command has a primary and an alternate key, and a controller button. They are
//! kept in `bindings.cfg` in ArenaVM's folder, one game apiece.
use crate::input::Input;
use std::collections::BTreeMap;

/// Slots: the primary key, the alternate key and the controller button.
pub const PRIMARY: usize = 0;
pub const ALTERNATE: usize = 1;
pub const PAD: usize = 2;

/// What a new player starts with. The discs keep their defaults in the executable, so these are
/// ArenaVM's own, matching the keys it used before they could be changed.
const DEFAULTS: &[(&str, [&str; 3])] = &[
    ("+forward", ["W", "Up", ""]),
    ("+back", ["S", "Down", ""]),
    ("+moveleft", ["A", "", ""]),
    ("+moveright", ["D", "", ""]),
    ("+left", ["Left", "", ""]),
    ("+right", ["Right", "", ""]),
    ("+speed", ["Shift", "", ""]),
    ("+moveup", ["Space", "", "A"]),
    ("+movedown", ["C", "Ctrl", "B"]),
    ("+attackleft", ["Mouse 1", "", "RT"]),
    ("+attackright", ["Mouse 2", "", "LT"]),
    ("+use", ["F", "E", "X"]),
    ("+reload", ["R", "", "Y"]),
    ("+lookup", ["Page Up", "", ""]),
    ("+lookdown", ["Page Down", "", ""]),
    ("centerview", ["End", "", ""]),
    ("warpinv 1", ["1", "", ""]),
    ("warpinv 2", ["2", "", ""]),
    ("warpinv 3", ["3", "", ""]),
    ("warpinv 4", ["4", "", ""]),
    ("warpinv 5", ["5", "", ""]),
    ("warpinv 6", ["6", "", ""]),
    ("nextinv", ["Wheel Up", "", "RB"]),
    ("previnv", ["Wheel Down", "", "LB"]),
    ("+objectives_score", ["Tab", "", "Back"]),
    ("nightvision", ["N", "", ""]),
    ("ui_quicksave", ["F5", "", ""]),
    ("ui_quickload", ["F9", "", ""]),
    // ArenaVM's own: write the state of play to a text file, for debugging.
    ("arenavm_dump", ["F8", "", ""]),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Bindings {
    keys: BTreeMap<String, [String; 3]>,
}

impl Default for Bindings {
    fn default() -> Self {
        let keys = DEFAULTS.iter().map(|(c, k)| (c.to_string(), k.map(str::to_owned))).collect();
        Self { keys }
    }
}

impl Bindings {
    pub fn path() -> std::path::PathBuf {
        crate::arena::script::savestate::home().join(crate::games::active().slug).join("bindings.cfg")
    }
    /// The player's own, over the defaults.
    pub fn load() -> Self {
        let mut b = Self::default();
        if let Ok(text) = std::fs::read_to_string(Self::path()) {
            b.read(&text);
        }
        b
    }
    /// Lines of `command<TAB>primary<TAB>alternate<TAB>controller`.
    pub fn read(&mut self, text: &str) {
        for line in text.lines() {
            let mut parts = line.split('\t');
            let Some(command) = parts.next().filter(|c| !c.trim().is_empty()) else { continue };
            let slots = [0, 1, 2].map(|_| parts.next().unwrap_or("").trim().to_owned());
            self.keys.insert(command.trim().to_ascii_lowercase(), slots);
        }
    }
    pub fn write(&self) -> String {
        self.keys.iter().map(|(c, k)| format!("{c}\t{}\t{}\t{}\n", k[0], k[1], k[2])).collect()
    }
    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.write())?;
        Ok(())
    }
    pub fn key(&self, command: &str, slot: usize) -> &str {
        self.keys.get(&command.to_ascii_lowercase()).map_or("", |k| k[slot].as_str())
    }
    /// Give a key to a command. The key leaves whatever had it before, so one press does one thing.
    pub fn set(&mut self, command: &str, slot: usize, name: &str) {
        if !name.is_empty() {
            let pad = slot == PAD;
            for keys in self.keys.values_mut() {
                for (s, k) in keys.iter_mut().enumerate() {
                    if (s == PAD) == pad && k == name {
                        k.clear();
                    }
                }
            }
        }
        self.keys.entry(command.to_ascii_lowercase()).or_default()[slot] = name.to_owned();
    }
    fn active(&self, input: &Input, command: &str, edge: bool) -> bool {
        let Some(keys) = self.keys.get(command) else { return false };
        keys[..PAD].iter().any(|k| !k.is_empty() && input.named(k, edge))
            || (!keys[PAD].is_empty() && if edge { input.pad_pressed(&keys[PAD]) } else { input.pad_held(&keys[PAD]) })
    }
    pub fn held(&self, input: &Input, command: &str) -> bool {
        self.active(input, command, false)
    }
    pub fn pressed(&self, input: &Input, command: &str) -> bool {
        self.active(input, command, true)
    }
    /// -1, 0 or 1 from a pair of commands, such as forward and back.
    pub fn axis(&self, input: &Input, plus: &str, minus: &str) -> f32 {
        self.held(input, plus) as i32 as f32 - self.held(input, minus) as i32 as f32
    }
    /// What to show for a key: the controller's buttons say so.
    pub fn label(&self, command: &str, slot: usize) -> String {
        let key = self.key(command, slot);
        match (key.is_empty(), slot == PAD) {
            (true, _) => "---".to_owned(),
            (false, true) => format!("Pad {key}"),
            (false, false) => key.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_key_moves_to_its_new_command_and_survives_a_round_trip() {
        let mut b = Bindings::default();
        assert_eq!(b.key("+use", PRIMARY), "F");
        b.set("+use", PRIMARY, "W");
        assert_eq!(b.key("+use", PRIMARY), "W");
        assert_eq!(b.key("+forward", PRIMARY), "");
        // A controller button and a key with the same letter don't collide.
        b.set("+reload", PAD, "X");
        assert_eq!(b.key("+use", PAD), "");
        assert_eq!(b.key("+use", ALTERNATE), "E");
        let mut again = Bindings { keys: BTreeMap::new() };
        again.read(&b.write());
        assert_eq!(again, b);
        assert_eq!(b.label("+forward", PRIMARY), "---");
        assert_eq!(b.label("+moveup", PAD), "Pad A");
    }
}
