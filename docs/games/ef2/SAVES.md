# Elite Force II: saves

## Saving and loading

| How | What happens |
|---|---|
| Save screen (game menu → Save) | Saves under the name chosen |
| F5 / F9 | Quick save, quick load (rebindable: `ui_quicksave`, `ui_quickload`) |
| A script asks (`ui_savegame`, `ui_autosavegame`) | Saves as `auto` |
| Load screen (main menu → Load Game, or game menu → Load), or Load Last Save after dying | Loads |

Both screens show the same list, newest first. Up, Down and Enter choose a save, as do the mouse and the
controller; the current row is yellow. Twelve show at a time, and the list scrolls to the rest with the
keys or the mouse wheel. If a save can't be read, or its level isn't in the game, the screen says so and
stays open.

Saves are refused during a scene ("Can't save during a scene").

Saves are JSON files in `~/Library/Application Support/ArenaVM/saves/ef2/` (or under
`$ARENAVM_HOME`). They hold names and numbers only, never game content, so a save works only with
the player's own discs.

## What a save holds

The map; the player's position, view, health, armour, weapons, ammunition and clips; objectives;
the level's and the game's script variables and every running script thread; each entity's position, visibility,
solidity and state, with any move, path or fade under way; each character's body, size, clip, health,
weapons and AI state; each door's position and lock; and the view's fade and letterbox.

`--arena-save-check` saves every level part way through, restores each save into a freshly loaded copy and
compares the two. It names what differs, and fails (exit code 1) when any level does. On 28 December 2026
it reported 84 levels and 0 differences. Until then it reported 11 of them as differing, because it still
expected moving things to be restored where they were going, and it didn't look at the sizes, fades and
boxes that a load did lose (see below).

## What carries from level to level

Health, armour, weapons, ammunition and clips, and the game's `game.` variables (the visit number
for the Enterprise, conversation choices, which branch of a mission was done). Those variables are
also kept in saves. Variables named `level.`, or with no prefix, belong to the level and start
empty on each one. Starting a new game from the menu clears them all.

## Limits

- A character's AI restarts from the start of its state machine on load.
- Moving platforms and scripted moves go on from where they were (since December 2026; before, they finished
  at once).
- Small things start afresh: a character's upper-body clip and the blend between two clips, its drift, and how
  far a weapon's spread had grown.
- Saves made before 28 December 2026 don't hold characters' sizes, scripted collision boxes, pickups dropped
  in play, transporter beams, trigger states or fades in progress, so those are still missing after loading one.
- The save and load screens list saves in ArenaVM's own simple way, not with the game's
  thumbnails.

Source: `src/arena/script/savestate.rs`, `src/arena/viewer/saves.rs`, `src/arena/rows.rs`.
