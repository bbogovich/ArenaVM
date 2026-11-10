# Elite Force II: saves

## Saving and loading

| How | What happens |
|---|---|
| Save screen (game menu → Save) | Saves under the name chosen |
| F5 / F9 | Quick save, quick load (rebindable: `ui_quicksave`, `ui_quickload`) |
| A script asks (`ui_savegame`, `ui_autosavegame`) | Saves as `auto` |
| Load screen, or Load Last Save after dying | Loads |

Saves are refused during a scene ("Can't save during a scene").

Saves are JSON files in `~/Library/Application Support/ArenaVM/saves/ef2/` (or under
`$ARENAVM_HOME`). They hold names and numbers only, never game content, so a save works only with
the player's own discs.

## What a save holds

The map; the player's position, view, health, armour, weapons, ammunition and clips; objectives;
the level script's variables and every running script thread; each entity's position, visibility,
solidity and state; each character's body, clip, health, weapons and AI state; and each door's
position and lock.

`--arena-save-check` saves and restores every level part way through and compares the two.

## What carries from level to level

Only health, armour, weapons, ammunition and clips. The game's `game.` variables (the visit number
for the Enterprise, conversation choices, which branch of a mission was done) are **not** carried
yet, so the story can't follow the player between levels. See [KNOWN_ISSUES.md](KNOWN_ISSUES.md).

## Limits

- A character's AI restarts from the start of its state machine on load.
- Moving platforms and script-driven motion in progress finish at once on load.
- The save and load screens list saves in ArenaVM's own simple way, not with the game's
  thumbnails.

Source: `src/arena/script/savestate.rs`, `src/arena/viewer.rs`.
