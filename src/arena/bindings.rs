//! Keys for the game's own commands (`+forward`, `+use`, `warpinv 1`), which its controls screen
//! lists. Each command has a primary and an alternate key, and a controller button. They are
//! kept in `bindings.cfg` in ArenaVM's folder, one game apiece.
use crate::input::Input;
use std::collections::BTreeMap;

/// Slots: the primary key, the alternate key and the controller button.
pub const PRIMARY: usize = 0;
pub const ALTERNATE: usize = 1;
pub const PAD: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Bindings {
    keys: BTreeMap<String, [String; 3]>,
}

impl Default for Bindings {
    fn default() -> Self {
        Self::with_defaults(crate::games::active().rules.keys)
    }
}

impl Bindings {
    fn with_defaults(defaults: &[(&str, [&str; 3])]) -> Self {
        Self { keys: defaults.iter().map(|(c, k)| (c.to_string(), k.map(str::to_owned))).collect() }
    }
    pub fn path() -> std::path::PathBuf {
        crate::arena::script::savestate::home().join(crate::games::active().slug).join("bindings.cfg")
    }
    /// The player's own, over the defaults.
    pub fn load() -> Self {
        let mut b = Self::default();
        if let Ok(text) = std::fs::read_to_string(Self::path()) {
            b.read_over_defaults(&text);
        }
        b
    }
    /// A saved file over the defaults. A file from before a command had a default keeps its keys:
    /// the new default gives up any key the file has given another command.
    fn read_over_defaults(&mut self, text: &str) {
        let mut saved = Self { keys: BTreeMap::new() };
        saved.read(text);
        for (command, keys) in &mut self.keys {
            if saved.keys.contains_key(command) {
                continue;
            }
            for (slot, key) in keys.iter_mut().enumerate() {
                let taken = saved.keys.values().any(|k| k.iter().enumerate().any(|(s, other)| (s == PAD) == (slot == PAD) && other == key));
                if taken {
                    key.clear();
                }
            }
        }
        self.keys.extend(saved.keys);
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
    /// A few commands, one of them with no key.
    const KEYS: &[(&str, [&str; 3])] = &[
        ("+forward", ["W", "Up", ""]),
        ("+use", ["F", "", "X"]),
        ("+reload", ["R", "", "Y"]),
        ("+moveup", ["Space", "", "A"]),
        ("+leanleft", ["Q", "", ""]),
        ("+leanright", ["E", "", ""]),
    ];

    #[test]
    fn a_key_moves_to_its_new_command_and_survives_a_round_trip() {
        let mut b = Bindings::with_defaults(KEYS);
        assert_eq!(b.key("+use", PRIMARY), "F");
        b.set("+use", PRIMARY, "W");
        assert_eq!(b.key("+use", PRIMARY), "W");
        assert_eq!(b.key("+forward", PRIMARY), "");
        // A controller button and a key with the same letter don't collide.
        b.set("+reload", PAD, "X");
        assert_eq!(b.key("+use", PAD), "");
        assert_eq!(b.key("+use", ALTERNATE), "");
        let mut again = Bindings { keys: BTreeMap::new() };
        again.read(&b.write());
        assert_eq!(again, b);
        assert_eq!(b.label("+forward", PRIMARY), "---");
        assert_eq!(b.label("+moveup", PAD), "Pad A");
    }

    #[test]
    fn an_old_file_keeps_its_keys_over_a_new_default() {
        let mut b = Bindings::with_defaults(KEYS);
        b.read_over_defaults("+use\tF\tE\tX\n");
        assert_eq!(b.key("+use", ALTERNATE), "E");
        assert_eq!(b.key("+leanright", PRIMARY), "");
        assert_eq!(b.key("+leanleft", PRIMARY), "Q");
    }
}
