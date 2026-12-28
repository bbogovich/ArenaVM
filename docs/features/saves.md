# Saves

## What

Saves and quick saves that restore a level as it was, running scripts included: F5 and F9, the
game's save and load screens, an `auto` save at every level change, and "load last save" after
death. Inventory and the game's `game.` variables carry from level to level. Since `c0ccc52` a
save also holds the levels kept to come back to ([levels kept across level
changes](kept-levels.md)) and the threads waiting to start, and a check can start from a save
(`ARENAVM_LOAD`) or make one from a drive (`save <name>`).

Later commits save more: followed paths and unfinished scripted moves (`73b7b3e`), door `wait` and
`noise` (`1d6c61c`), damage modifiers (`d0652fc`), what characters have said (`d3a2029`), parted
path nodes (`ace958a`) and attached parts (`18e0295`). A loaded game reseeds its random numbers
(`ca01284`, **assumed** to count as a start).

## How

- **Saving** (`write_save` → `savestate::capture` → `savestate::write`): the player, the
  arsenal, objectives, both variable scopes, every script thread (`Vm::snapshot`), every entity
  and character, and every door, as JSON in `<home>/saves/<game>/<name>.json`, written to a
  `.tmp` file and renamed. Things in motion are saved where they were going; since `1863f06` so
  is a player standing on a moving platform (`World::ride_remaining`), where it will carry them.
  Before, a save made during `m4l1b`'s opening lift ride loaded with the player over the empty
  shaft. Since `eaeb098` characters' named flags and cone distance are saved, and since `2fc2c6c`
  an entity's `addrequireddamagemod` list; older saves load with none.
- **Blocked during scenes**: while a script camera or a cinematic runs, a save is refused with a
  notice (`savestate::blocked`).
- **Loading** (`load_save` → `load_level` → `restore`): the saved map is loaded fresh from the
  discs, then `savestate::apply` puts the saved state into it, doors and the camera are restored,
  and the player stands at the saved feet. The freshly loaded level's arrival thread (its
  player start's `thread`, see [spawn spots](spawn-spots.md)) is dropped, so only the saved
  threads run, with those the save was waiting to start (`Save::start_threads`, since
  `c0ccc52`; before, they were dropped too, so an `auto` save made on arriving lost the arrival
  thread).
- **Kept levels** (since `c0ccc52`): every save holds the levels left by a script level change and
  kept to come back to (`Save::kept`, each a `Save` itself), and since `814ec67` whether
  `noIntermission` was called (`Save::no_intermission`); loading a save restores them ([levels kept across level changes](kept-levels.md)).
- **For checks** (since `c0ccc52`): `ARENAVM_LOAD=<save>` (`auto`, `quick` or a slot name) starts
  the run from that save instead of `--map` or the menu; a drive's `save <name>` step saves the
  game under that name where the loop makes saves, so it is refused during a scene like any
  save ([drive routes](drive-routes.md)).
- **Gravity, vehicles, pushable** (since `ee84af6`, `7f46d71`, `7eb72a5`): a save holds the
  gravity a level's `physicsvar` set, the vehicle the player is in and each character's
  `pushable` flag ([level gravity](gravity.md), [turrets](turrets.md),
  [pushing characters aside](pushing-characters.md)). A save made before `4fb4bb2` keeps the door
  and clip state of its time ([doors](doors.md)).
- **Cinematics made in play** (since `9060cfa`): a cinematic object made by a script's
  `createcinematic` is saved by its name only (`cinematic:<name>`). `savestate::apply` now reads
  the `.cin` again from that name (`World::read_cinematic`, the same reader `createcinematic`
  uses), so `beginCinematic` on it plays after a load. Before, the restored object had no
  cinematic data, `beginCinematic` did nothing, and a scene that faded to black first held the
  player there for good: `m3l2`'s transporter room scene froze after a load.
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
| `src/arena/script/savestate.rs` | `Save` (`kept`, `start_threads` since `c0ccc52`, `no_intermission` since `814ec67`), `EntState`, `ActorState`, `VERSION`, `blocked`, `capture`, `apply` (cinematic objects' files read again since `9060cfa`), `home`, `folder`, `write`, `read`, `list` |
| `src/arena/script/vm.rs` | `VmState`, `Vm::snapshot`, `Vm::restore` |
| `src/arena/script/world.rs` | `World::vars`, `game_vars`, `level_vars`; `World::ride_remaining` (since `1863f06`) |
| `src/arena/script/acting.rs` | `World::create_cinematic`, `World::read_cinematic` (since `9060cfa`) |
| `src/arena/viewer.rs` | `write_save` (with the kept levels and flags), `capture`, `load_save`, `restore`, `return_to`, `Carry`, `save_rows`; F5/F9; `ui_save`, `ui_load`, `ui_loadlastsave`; `ARENAVM_LOAD`, the drive's `save` (`drive_save`) |
| `src/arena/drive.rs` | `Step::Save`, `Controls::save` |

## Why

- **State, not content.** A save holds names and numbers; the level's own data rebuilds the rest,
  so a save contains no game content and needs the player's discs to load.
- **Running scripts restored.** EF2's story lives in running script threads; a save that only
  kept positions would restart levels.
- **`game.` variables last the whole game** (`ce446af`). Scripts keep story state (mission
  number, visit number, choices) in `game.` variables; when every variable lived per level, the
  Enterprise visits and mission branches were lost at each level change. Older saves are sorted
  into the two scopes by name on load.
- **Threads waiting to start are part of the state.** A save made in the frame a level arrives
  (the `auto` save) holds the arrival thread not yet started; on visit 1 an automatic save made on
  arriving dropped it (`c0ccc52`'s commit message), so the arrival never ran.
- **Starting checks from a save.** A route late in a chain (`m3l1a` after `m2l2` and visit 1) can
  be tried again from its arrival save instead of replaying the levels before it.
- **Content read again, not stored.** A cinematic's `.cin` is game content, so the save keeps its
  name and the load reads the file from the discs, as the level's own data is (`9060cfa`).
- **Atomic write.** A crash mid-save leaves the previous save intact.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --arena-save-check` | `N levels saved and restored; 0 differ` (part of the gate) |
| Unit tests `a_save_survives_being_written_out_and_read_back`, `game_variables_are_saved_and_old_saves_sort_theirs_by_name`, `with_no_camera_running_saving_is_allowed`, `a_waiting_choice_and_the_view_modes_are_saved` | Pass |
| Hand test: F5, move, F9 | Back where you saved, scripts carrying on |
| `ARENAVM_LOAD=auto arenavm --data <discs> --frames N` | Starts from the `auto` save; on an arrival save, the arrival thread runs (how `m3l1a-forever` was tried three times in `0af9468`, and driven to its exit in `23839b1`) |
| A drive with a `save check` step, then `ARENAVM_LOAD=check` | The second run starts where the first saved |
| Unit test `a_rider_is_carried_to_where_its_moving_platform_is_going` (`src/arena/script/world.rs`, since `1863f06`) | Pass: a rider on a lift and on a cab bound to it |
| A save made 3 s into `m4l1b`'s opening lift ride, then loaded | The player loads at the top (z 2112), not over the shaft (how `1863f06` was checked) |
| In `m3l2-forever`, save outside the transporter room, load, and use the console | `m3l2-trans` plays to its end thread: `RescueCrew` done, `RescueChell` shown (how `9060cfa` was checked) |

Known gaps: no saving during scenes; a character's state machine restarts from its first state
on load; moving platforms and script motion in progress finish at once when loaded (the player
standing on one goes with it since `1863f06`). Player-facing
description: `docs/games/ef2/SAVES.md` on the `arenavm` branch.
