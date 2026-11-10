//! Keys for the game's own commands (`+forward`, `+use`, `warpinv 1`), which its controls screen
//! lists. Each command has a primary and an alternate key, and a controller button. They are
//! kept in `bindings.cfg` in ArenaVM's folder, one game apiece.
use crate::input::Input;
use std::collections::BTreeMap;

/// Slots: the primary key, the alternate key and the controller button.
pub const PRIMARY: usize = 0;
pub const ALTERNATE: usize = 1;
pub const PAD: usize = 2;

/// What a new player starts with: a key for every command on the controls screen's four lists.
/// The screen's Restore Defaults runs `global/defaultcontrols.cfg`, which isn't on the discs (their
/// defaults live in the executable), so every key here is ArenaVM's own choice (assumed). Keys the
/// game loop keeps for itself are left out: Esc, F1, F2, F6, V, T, Caps Lock, and in developer mode
/// backquote, `[`, `]` and Return; so are F1 to F4, which can't be bound. The controller follows
/// console shooters: sticks move and look (fixed), triggers fire, A/B/X/Y jump, crouch, use and
/// reload, bumpers change weapon, stick clicks run and aim, the d-pad picks the first two weapons,
/// night vision and holster. Start opens the game menu and can't be rebound; in menus the d-pad
/// and left stick move, A chooses and B goes back, whatever the bindings.
const DEFAULTS: &[(&str, [&str; 3])] = &[
    // Movement.
    ("+forward", ["W", "Up", ""]),
    ("+back", ["S", "Down", ""]),
    ("+left", ["Left", "", ""]),
    ("+right", ["Right", "", ""]),
    ("+speed", ["Shift", "", "L Stick"]),
    ("+moveleft", ["A", "", ""]),
    ("+moveright", ["D", "", ""]),
    ("+moveup", ["Space", "", "A"]),
    ("+leanleft", ["Q", "", ""]),
    ("+leanright", ["E", "", ""]),
    ("+movedown", ["C", "Ctrl", "B"]),
    ("+aim", ["Mouse 3", "Z", "R Stick"]),
    // Attack and look.
    ("+attackleft", ["Mouse 1", "", "RT"]),
    ("+attackright", ["Mouse 2", "", "LT"]),
    ("+use", ["F", "", "X"]),
    ("+holster", ["H", "", "D Down"]),
    ("+reload", ["R", "", "Y"]),
    ("+lookup", ["Page Up", "", ""]),
    ("+lookdown", ["Page Down", "", ""]),
    ("centerview", ["End", "", ""]),
    // Weapons.
    ("warpinv 1", ["1", "", "D Left"]),
    ("warpinv 2", ["2", "", "D Right"]),
    ("warpinv 3", ["3", "", ""]),
    ("warpinv 4", ["4", "", ""]),
    ("warpinv 5", ["5", "", ""]),
    ("warpinv 6", ["6", "", ""]),
    ("nextinv", ["Wheel Up", "", "RB"]),
    ("previnv", ["Wheel Down", "", "LB"]),
    // Gameplay. The chat, taunt, vote and rune commands are for multiplayer.
    ("+objectives_score", ["Tab", "", "Back"]),
    ("+droprune", ["J", "", ""]),
    ("messagemode", ["Y", "", ""]),
    ("teammessagemode", ["U", "", ""]),
    ("taunt 1", ["7", "", ""]),
    ("taunt 2", ["8", "", ""]),
    ("vote y", ["F10", "", ""]),
    ("vote n", ["F11", "", ""]),
    ("nightvision", ["N", "", "D Up"]),
    ("pause", ["P", "", ""]),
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
        assert_eq!(b.key("+use", ALTERNATE), "");
        let mut again = Bindings { keys: BTreeMap::new() };
        again.read(&b.write());
        assert_eq!(again, b);
        assert_eq!(b.label("+forward", PRIMARY), "---");
        assert_eq!(b.label("+moveup", PAD), "Pad A");
    }

    /// The commands on the controls screen's four lists (`ui/menu_controls.urc`).
    const SCREEN: &[&str] = &[
        "+forward", "+back", "+left", "+right", "+speed", "+moveleft", "+moveright", "+moveup", "+leanleft", "+leanright",
        "+movedown", "+aim", "+attackleft", "+attackright", "+use", "+holster", "+reload", "+lookup", "+lookdown",
        "centerview", "warpinv 1", "warpinv 2", "warpinv 3", "warpinv 4", "warpinv 5", "warpinv 6", "nextinv", "previnv",
        "+objectives_score", "+droprune", "messagemode", "teammessagemode", "taunt 1", "taunt 2", "vote y", "vote n",
        "nightvision", "pause", "ui_quicksave", "ui_quickload",
    ];

    #[test]
    fn every_command_on_the_screen_has_a_key_and_no_key_does_two_things() {
        let b = Bindings::default();
        for command in SCREEN {
            assert!(!b.key(command, PRIMARY).is_empty(), "{command} has no key");
        }
        let mut seen = std::collections::BTreeMap::new();
        for (command, keys) in &b.keys {
            for (slot, key) in keys.iter().enumerate().filter(|(_, k)| !k.is_empty()) {
                assert!(crate::input::valid_binding(key) || slot == PAD, "{command}: {key}");
                if let Some(other) = seen.insert(((slot == PAD), key.clone()), command.clone()) {
                    panic!("{key} is on both {other} and {command}");
                }
            }
        }
        // Every controller button but Start (kept for the game menu) does something.
        for (button, _) in crate::input::PAD_BUTTONS {
            assert!(seen.contains_key(&(true, (*button).to_owned())), "Pad {button} is unused");
        }
        // Keys the game loop keeps for itself.
        for reserved in ["F1", "F2", "F6", "V", "T", "[", "]", "Enter"] {
            assert!(!seen.contains_key(&(false, reserved.to_owned())), "{reserved} is reserved");
        }
    }

    #[test]
    fn an_old_file_keeps_its_keys_over_a_new_default() {
        let mut b = Bindings::default();
        b.read_over_defaults("+use\tF\tE\tX\n");
        assert_eq!(b.key("+use", ALTERNATE), "E");
        assert_eq!(b.key("+leanright", PRIMARY), "");
        assert_eq!(b.key("+leanleft", PRIMARY), "Q");
    }
}
