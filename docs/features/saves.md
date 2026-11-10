# Saves

## What

Saves and quick saves that restore a level as it was, running scripts included: F5 and F9, the
game's save and load screens, an `auto` save at every level change, and "load last save" after
death. Inventory and the game's `game.` variables carry from level to level.

## How

- **Saving** (`write_save` → `savestate::capture` → `savestate::write`): the player, the
  arsenal, objectives, both variable scopes, every script thread (`Vm::snapshot`), every entity
  and character, and every door, as JSON in `<home>/saves/<game>/<name>.json`, written to a
  `.tmp` file and renamed. Things in motion are saved where they were going.
- **Blocked during scenes**: while a script camera or a cinematic runs, a save is refused with a
  notice (`savestate::blocked`).
- **Loading** (`load_save` → `load_level` → `restore`): the saved map is loaded fresh from the
  discs, then `savestate::apply` puts the saved state into it, doors and the camera are restored,
  and the player stands at the saved feet. The freshly loaded level's arrival thread (its
  player start's `thread`, see [spawn spots](spawn-spots.md)) is dropped, so only the saved
  threads run.
- **Also saved** since `1bedc2a` and `360c147`: the secrets taken this game and the level's
  secret areas found ([secrets](secrets.md)), and the sounds entities loop. Since `33c204b`: a
  conversation choice still waiting for its answer, asked again on load
  ([branching dialogue](branching-dialogue.md)), and the tricorder view modes made available and
  the one in use ([tricorder view modes](tricorder-view-modes.md)), and since `7d1539a` whether
  [night vision](night-vision.md) is on. The `playerbody` entity of a fixed-camera level is left out, like the viewmodel.
- **Between levels** (`Carry`): health (at least 1), armour, weapons, the current weapon, ammunition
  pools, clips, `game.` variables and the secrets taken this game go with the player, on top of whatever the new level's
  script gives. See [game variables](game-variables.md).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/savestate.rs` | `Save`, `EntState`, `ActorState`, `VERSION`, `blocked`, `capture`, `apply`, `home`, `folder`, `write`, `read`, `list` |
| `src/arena/script/vm.rs` | `VmState`, `Vm::snapshot`, `Vm::restore` |
| `src/arena/script/world.rs` | `World::vars`, `game_vars`, `level_vars` |
| `src/arena/viewer.rs` | `write_save`, `load_save`, `restore`, `Carry`, `save_rows`; F5/F9; `ui_save`, `ui_load`, `ui_loadlastsave` |

## Why

- **State, not content.** A save holds names and numbers; the level's own data rebuilds the rest,
  so a save contains no game content and needs the player's discs to load.
- **Running scripts restored.** EF2's story lives in running script threads; a save that only
  kept positions would restart levels.
- **`game.` variables last the whole game** (`ce446af`). Scripts keep story state (mission
  number, visit number, choices) in `game.` variables; when every variable lived per level, the
  Enterprise visits and mission branches were lost at each level change. Older saves are sorted
  into the two scopes by name on load.
- **Atomic write.** A crash mid-save leaves the previous save intact.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --arena-save-check` | `N levels saved and restored; 0 differ` (part of the gate) |
| Unit tests `a_save_survives_being_written_out_and_read_back`, `game_variables_are_saved_and_old_saves_sort_theirs_by_name`, `with_no_camera_running_saving_is_allowed`, `a_waiting_choice_and_the_view_modes_are_saved` | Pass |
| Hand test: F5, move, F9 | Back where you saved, scripts carrying on |

Known gaps: no saving during scenes; a character's state machine restarts from its first state
on load; moving platforms and script motion in progress finish at once when loaded. Player-facing
description: `docs/games/ef2/SAVES.md` on the `arenavm` branch.
