//! Elite Force's commands and the keys they start with.

/// The keys the game's own `default.cfg` binds (`pak2`'s, which overrides `pak0`'s), for the commands
/// ArenaVM acts on in a map. That the single-player game starts with that file is assumed. A command
/// has two places for keys, so `+forward` is without its third, the right mouse button. The file's
/// chat and vote commands are left out: there is nothing for them to do yet. So
/// are `[` and `]` for the weapons, which ArenaVM keeps for itself; the wheel does the same. The controller's buttons, and the keys of the last three, are ArenaVM's choice (assumed).
pub const DEFAULTS: &[(&str, [&str; 3])] = &[
    ("+forward", ["W", "Up", ""]),
    ("+back", ["S", "Down", ""]),
    ("+left", ["Left", "", ""]),
    ("+right", ["Right", "", ""]),
    ("+moveleft", ["A", ",", ""]),
    ("+moveright", ["D", ".", ""]),
    ("+speed", ["Shift", "", "L Stick"]),
    ("+moveup", ["X", "/", "A"]),
    ("+movedown", ["C", "", "B"]),
    ("+use", ["Space", "", "X"]),
    ("+lookup", ["Page Down", "", ""]),
    ("+lookdown", ["Delete", "", ""]),
    ("centerview", ["End", "", ""]),
    // The game's `+info`, its mission screen: here the list of objectives.
    ("+objectives_score", ["Tab", "", "Back"]),
    ("ui_quicksave", ["F5", "", ""]),
    ("ui_quickload", ["F9", "", ""]),
    ("+attack", ["Ctrl", "Mouse 1", "RT"]),
    ("+altattack", ["Alt", "", "LT"]),
    ("+zoom", ["Z", "Mouse 3", "R Stick"]),
    ("weapprev", ["Wheel Up", "", "LB"]),
    ("weapnext", ["Wheel Down", "", "RB"]),
    ("weapon 1", ["1", "", ""]),
    ("weapon 2", ["2", "", ""]),
    ("weapon 3", ["3", "", ""]),
    ("weapon 4", ["4", "", ""]),
    ("weapon 5", ["5", "", ""]),
    ("weapon 6", ["6", "", ""]),
    ("weapon 7", ["7", "", ""]),
    ("weapon 8", ["8", "", ""]),
    ("weapon 9", ["9", "", ""]),
    ("weapon 10", ["-", "", ""]),
    ("weapon 11", ["=", "", ""]),
    ("weapon 12", ["H", "", ""]),
    // Write the state of play to a text file, for debugging.
    ("arenavm_dump", ["F8", "", ""]),
];

/// Those of them that choose a weapon.
pub const WEAPONS: &[&str] = &["weapprev", "weapnext", "weapon 1", "weapon 2", "weapon 3", "weapon 4", "weapon 5", "weapon 6", "weapon 7", "weapon 8", "weapon 9", "weapon 10", "weapon 11", "weapon 12"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_real_and_none_does_two_things() {
        let mut seen = std::collections::BTreeSet::new();
        for (command, keys) in DEFAULTS {
            assert!(!keys[0].is_empty(), "{command} has no key");
            for (slot, key) in keys.iter().enumerate().filter(|(_, key)| !key.is_empty()) {
                // Slot 2 is the controller's button.
                let real = if slot == 2 { crate::input::PAD_BUTTONS.iter().any(|(b, _)| b == key) } else { crate::input::valid_binding(key) };
                assert!(real, "{command}: {key}");
                assert!(seen.insert((slot == 2, *key)), "{key} is on two commands");
            }
        }
        // Keys the game loop keeps for itself.
        for reserved in ["F1", "F2", "F6", "V", "T", "[", "]", "Enter"] {
            assert!(!seen.contains(&(false, reserved)), "{reserved} is reserved");
        }
    }
}
