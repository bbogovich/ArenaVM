# Saves

Items: R-GEN-004, R-EF2-003 (C6 to C9, C11 to C13, C16 to C19), M-GEN-001.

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

Since issue #14 a save also holds what play gave a thing or a character: a character's size, the turn and clip
a script told it, collision boxes set by `setsize`, what an item gives when taken, fades, transporter beams, when a
trigger may fire again and who set it off, a camera's rig and path, `level_ai`'s hold, and the screen's fade,
letterbox and message (R-GEN-004). Before, a load gave eight characters and effects in five levels their first size
back, among them `m11l1a`'s commander (1.5 to 1) and `m1l3`'s Borg boss (1.4 to 1).

Since issue #19 the main menu's Load Game lists the saves too, in the same list as in a level, and a save is chosen with
Up, Down and Enter as well as the mouse and the controller (R-EF2-003 C8, C11 to C13). Before, the main menu's list was
empty, only the first twelve saves could be reached, and a pick on the main menu that failed to load started the first level instead.

Since issue #33 the screens' own Load, Save and Delete buttons work the current row (R-EF2-003 C16 to C19). Before, they
sent commands to the game's list widget, which isn't there. Delete asks first, on the game's own screen, to which
ArenaVM adds the save's name. With that, a click only makes a row current and a double click picks it; until then a row
became current as the mouse passed over it, which would have changed the choice on the way to a button.

## How

- **Saving** (`write_save` → `savestate::capture` → `savestate::write`): the player, the
  arsenal, objectives, both variable scopes, every script thread (`Vm::snapshot`), every entity
  and character, and every door, as JSON in `<home>/saves/<game>/<name>.json`, written to a
  `.tmp` file and renamed. Since `73b7b3e` things in motion are saved where they are, with the rest of the move, and go
  on after a load; so does a player standing on one. Before, the move was finished in the save, and
  a save made during `m4l1b`'s opening lift ride loaded with the player over the empty shaft
  (`1863f06` had put them at the ride's end). Since `eaeb098` characters' named flags and cone distance are saved, and since `2fc2c6c`
  an entity's `addrequireddamagemod` list; older saves load with none.
- **Blocked during scenes**: while a script camera or a cinematic runs, a save is refused with a
  notice (`savestate::blocked`). A camera that a game's own level scripts hold
  (`World::scripts_look`, `src/arena/script/stage.rs`) doesn't block it, since their machine saves
  it: Elite Force's scenes can be saved and go on (since #56).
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
- **The list** (since issue #19): `save_rows` draws the names and passes the controls to `Rows::update` (`arena/rows.rs`),
  which keeps one current row whatever moved it last, goes round at the ends, scrolls to keep the row among the twelve
  showing, and returns the row picked. Since issue #33 a click takes the row and two within half a second pick it. `Ui::push` starts the list
  again at its first row, except when it opens the question about deleting.
- **The screens' buttons** (since issue #33): `Screens::saves` (`SaveScreens`) names the load, save and delete screens and
  the commands their buttons send. `Ui::run` turns them into `Rows::pressed` (pick the current row), `Rows::ask` and
  `Rows::agree`. `menu_pad` gives the keys to the list until Right goes to the buttons, and Left comes back. A button
  with nothing to act on is greyed and passed over (`Ui::idle`).
- **Deleting** (since issue #33): the name is held when the question is asked, so it is the save shown that goes.
  `save_screen` takes it once (`Rows::doomed`) and calls `savestate::delete`, which accepts a plain name only and removes
  `<name>.tmp`, then `<name>.json`, inside the saves folder. A link is removed, not followed, and a folder is refused. If the
  first file can't go, the save stays whole. The reason goes on the list, in short, and in full to the log.
- **A save that won't load** (since issue #19): `load_save` finds the map and reads the file before anything is changed. Its
  error is a short line for the screen (`Rows::said`, or the notice when no load screen is open) and the full reason
  goes to the log; the menu stays. The main menu returns `MenuChoice::Load` only with a save already read.
- **For checks** (since `c0ccc52`): `ARENAVM_LOAD=<save>` (`auto`, `quick` or a slot name) starts
  the run from that save instead of `--map` or the menu; a drive's `save <name>` step saves the
  game under that name where the loop makes saves, so it is refused during a scene like any
  save ([drive routes](drive-routes.md)).
- **Gravity, vehicles, pushable** (since `ee84af6`, `7f46d71`, `7eb72a5`): a save holds the
  gravity a level's `physicsvar` set, the vehicle the player is in and each character's
  `pushable` flag ([level gravity](gravity.md), [turrets](turrets.md),
  [pushing characters aside](pushing-characters.md)). A save made before `4fb4bb2` keeps the door
  and clip state of its time ([doors](doors.md)).
- **Walks that ended short** (since issue #92, `walks_end_on_goals`): a save from before walks ended on their goals may hold
  a scripted character up to a step short of its node. On loading, one with no mind of its own, moved since the level
  began, at rest and 4 to 16 units from a node goes there (`acting::finish_walks`; that it was sent there is
  **assumed**), as one the player kept off its node does ([AI movement](ai-movement.md)).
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
- **Names given in play** (since issue #107): `savestate::apply` puts a name a script gave with `targetname` back
  (`World::rename`), so that scripts find the entity by it after a load. Before, they found it by the map's name only.
- **Where a fighter keeps facing** (since issue #107): `figures::State::facing` is kept in the save. Before, a character who
  held a direction from a fight turned another way after a load. An older save has none, and its characters choose anew.
- **Between levels** (`Carry`): health (at least 1), armour, weapons, the current weapon, ammunition
  pools, clips, `game.` variables and the secrets taken this game go with the player, on top of whatever the new level's
  script gives. See [game variables](game-variables.md).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/savestate.rs` | `Save` (`kept`, `start_threads` since `c0ccc52`, `no_intermission` since `814ec67`), `EntState`, `ActorState`, `VERSION`, `blocked`, `capture`, `apply`, `differences` and `empty_hands` (the save check's comparison, since issue #14) (cinematic objects' files read again since `9060cfa`), `home`, `folder`, `write`, `read`, `list`, `delete` (since issue #33) |
| `src/arena/script/vm.rs` | `VmState`, `Vm::snapshot`, `Vm::restore` |
| `src/arena/script/world.rs` | `World::vars`, `game_vars`, `level_vars` |
| `src/arena/script/acting/cinematics.rs` | `World::create_cinematic`, `World::read_cinematic` (since `9060cfa`) |
| `src/arena/viewer/saves.rs`, `src/arena/viewer/level.rs` | `write_save` (with the kept levels and flags), `capture`, `load_save`, `restore`, `return_to`, `Carry`, `save_screen`, `save_rows`, `delete_save` (since issue #33), `enter_save`; F5/F9; `ui_save`, `ui_load`, `ui_loadlastsave`; `ARENAVM_LOAD`, the drive's `save` (`drive_save`) |
| `src/arena/rows.rs` | `Rows`, `Moves`, `SHOWN` (since issue #19) |
| `src/games/mod.rs`, `src/games/ef2/names.rs` | `SaveScreens`: the game's names for its save screens and their commands (since issue #33) |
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
| `arenavm --data <discs> --arena-save-check` | `N levels saved and restored; 0 differ` (84 levels of Elite Force II on 2026-12-28, 104 of the first on 2026-12-29), exit code 0. Each difference is named, and any makes it exit 1 and fail the gate ([testing](../testing.md)) |
| Unit tests `a_character_the_level_already_has_keeps_its_size_and_what_it_was_told`, `a_thing_keeps_what_play_gave_it`, `cameras_go_on_along_their_paths`, `what_a_load_loses_is_named`, `a_save_without_the_newer_fields_still_loads` (R-GEN-004) | Pass |
| Unit test `a_name_given_in_play_is_kept_in_a_save` (R-GEN-004) | Pass |
| Unit tests `a_save_survives_being_written_out_and_read_back`, `game_variables_are_saved_and_old_saves_sort_theirs_by_name`, `with_no_camera_running_saving_is_allowed`, `a_waiting_choice_and_the_view_modes_are_saved` | Pass |
| Unit tests in `src/arena/rows.rs` (eight: moving, scrolling, the wheel, a click, a double click, the screen's button, agreeing to a deletion, an empty list) | Pass |
| `ARENAVM_PRESS="1 Right, 1.5 Right, 2 PadA, 3 Down, 4 capture, 5 Enter" arenavm --data <discs> --capture out.png` with saves in `ARENAVM_HOME` | `out-menu-004.0.png` shows the list with its second row yellow; that save's level then starts where it was saved |
| Unit tests `deleting_a_save_takes_all_of_it_and_nothing_else`, `a_saves_name_leads_nowhere_else`, `a_link_among_the_saves_goes_without_what_it_leads_to`, `a_save_that_cant_be_deleted_whole_stays` in `savestate.rs`; `delete_asks_first_and_only_yes_deletes`, `the_lists_buttons_are_reached_with_right_and_act_on_the_current_row`, `with_nothing_chosen_the_buttons_do_nothing`, `the_last_save_is_the_newest_once_it_is_deleted` in `viewer/menus.rs` | Pass |
| Hand test: F5, move, F9 | Back where you saved, scripts carrying on |
| `ARENAVM_LOAD=auto arenavm --data <discs> --frames N` | Starts from the `auto` save; on an arrival save, the arrival thread runs (how `m3l1a-forever` was tried three times in `0af9468`, and driven to its exit in `23839b1`) |
| A drive with a `save check` step, then `ARENAVM_LOAD=check` | The second run starts where the first saved |
| A save made 3 s into `m4l1b`'s opening lift ride, then loaded | The player loads on the lift, which goes on up and passes the same heights as in a run that wasn't saved |
| In `m3l2-forever`, save outside the transporter room, load, and use the console | `m3l2-trans` plays to its end thread: `RescueCrew` done, `RescueChell` shown (how `9060cfa` was checked) |

Known gaps: saving over a save doesn't ask; no saving during scenes; a character's state machine restarts from its first state
on load; an upper-body clip, the blend between two clips, a character's drift and throw, and a weapon's grown
spread start afresh. Saves made before issue #14 don't hold what it added. Player-facing
description: `docs/games/ef2/SAVES.md` on the `arenavm` branch.
