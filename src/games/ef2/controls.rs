//! Elite Force II's commands and the keys they start with.

/// What a new player starts with: a key for every command on the controls screen's four lists.
/// The screen's Restore Defaults runs `global/defaultcontrols.cfg`, which isn't on the discs (their
/// defaults live in the executable), so every key here is ArenaVM's own choice (assumed). Keys the
/// game loop keeps for itself are left out: Esc, F1, F2, F6, V, T, Caps Lock, and in developer mode
/// backquote, `[`, `]` and Return; so are F1 to F4, which can't be bound. The controller follows
/// console shooters: sticks move and look (fixed), triggers fire, A/B/X/Y jump, crouch, use and
/// reload, bumpers change weapon, stick clicks run and aim, the d-pad picks the first two weapons,
/// night vision and holster. Start opens the game menu and can't be rebound; in menus the d-pad
/// and left stick move, A chooses and B goes back, whatever the bindings.
pub const DEFAULTS: &[(&str, [&str; 3])] = &[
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
