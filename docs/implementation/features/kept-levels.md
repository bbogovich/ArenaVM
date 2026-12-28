# Levels kept across level changes

## What

Since `c0ccc52` a level that the scripts change away from is kept in memory, and changing back to
it brings it back as it was left: its characters, threads, doors, objectives and variables. The
player arrives at the arrival spot the level change names, that spot's thread runs, and the player
carries what they carry now, not what they carried when they left. Saves keep the kept levels.

Kept levels are dropped at a change of level made after the script command `noIntermission`
(since `814ec67`). EF2's scripts call it at every change from the Enterprise to a mission and at
none within a visit, so each visit sets its decks up afresh. That this is the rule is ArenaVM's,
**assumed**, and so is keeping levels at all: the original's way isn't documented.

Before `814ec67` a kept level was set up afresh when a `game.` variable its setup had read had
changed. That guess broke Enterprise visit 4 twice: a lesson moves the mission number on before
going back to the bridge, which then started an empty visit; and a save lost the note that a
lift's flag doesn't count, so riding back after a load started the visit again.

Before `c0ccc52`, every level change loaded the level fresh. On Enterprise visit 1, chained from
`m2l2`, the return from the holodeck lesson replayed deck 8's arrival scene and reset its step
counter to 0, so the visit could never reach its five steps.

## How

1. **Leaving a level.** When the script world asks for a level change (`World::next_level`, from a
   script or a fired `trigger_changelevel`), the loop marks the change as one that keeps
   (`keep_left`). If `World::no_intermission` isn't set, the level being left is captured as a
   save (`capture`, the same record a saved game uses) and put in `kept` under the map's name,
   unless a scene holds the camera (`savestate::blocked`), when nothing is kept. With
   `no_intermission` set, or on any other change of map (the menu, a developer key, the
   interface's `map` command), `kept` is cleared.
2. **`noIntermission`.** It may come well before the change it is for, so the flag is saved
   (`Save::no_intermission`).
3. **Coming back.** After the next level is loaded fresh, a kept entry for it is taken out of
   `kept` and `return_to` restores it: the arrival threads the fresh load queued are taken, the
   kept state is put in (`restore`), those threads are queued again, the arsenal is emptied (the
   carried inventory goes on top next), the camera is made from the arrival, and the player stands
   at the fresh arrival's feet. It prints `Back to <map> as it was left`.
4. **Saving.** The `auto` save written at each level change, and every other save, holds `kept`;
   loading a save restores it. A save also keeps the threads waiting to start
   (`World::start_threads`), so a save made on arriving still runs the arrival thread. Saves made
   before `814ec67` lose their kept levels.
5. **Turbolifts.** The script command `map` sets an entity's `map` key: a deck's turbolift points
   its `trigger_changelevel` at the next deck this way. Before `c0ccc52` it was ignored, so no
   Enterprise lift went anywhere.

```mermaid
flowchart TD
    N["World::next_level (script or trigger)"] --> I{"noIntermission called?"}
    I -->|yes| CL["kept cleared"]
    I -->|no| K{"scene holding the camera?"}
    K -->|no| C["capture → kept[map]"]
    K -->|yes| X["not kept"]
    O["menu, developer key, map command"] --> CL
    C & X & CL --> L["load the next level fresh"]
    L --> Q{"kept entry for it?"}
    Q -->|no| F["fresh setup"]
    Q -->|yes| R["return_to: kept state, arrival thread,<br/>arrival spot, inventory carried now"]
    F & R --> A["auto save (kept, start_threads)"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/viewer/level.rs`, `src/arena/viewer/saves.rs` | `run`: `kept`, `keep_left`; `return_to`; `capture`; `write_save` (writes `kept`) |
| `src/arena/script/world.rs` | `World::no_intermission` (the `nointermission` command); the `map` command in `commands/level.rs` |
| `src/arena/script/savestate.rs` | `Save::kept`, `no_intermission`, `start_threads`; `capture`, `apply` |

## Why

- **The decks are written for it.** Each Enterprise deck sets its visit up from scratch in
  `main` and handles a return only in its arrival thread, and scripts call `dontSaveOrientation`
  before leaving. Loaded fresh on every return, deck 8 replayed its arrival after the holodeck
  lesson.
- **The scripts say when a set of levels ends.** `noIntermission` marks every change from the
  Enterprise to a mission, so no list per level and no reading of variables is needed. Whether
  `EF2.exe` decides it this way is **assumed** (`814ec67`'s commit message).
- **Only script changes keep.** A developer jump, a menu choice or a loaded game is a new start,
  not a return.
- **Saves must hold it.** Without the kept levels in the `auto` save, loading it would lose deck
  8 as it was left.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_change_without_an_intermission_is_still_to_come_after_a_load` (`savestate.rs`) | Pass: the flag survives a save and load |
| Unit test `a_changelevel_names_its_spawn_spot_and_the_player_arrives_there` | Pass: a script's `map` points the level change at another map (`m3$fromM1`) |
| `ARENAVM_AIM=1`, `m2l2-sfa.drive` and `ent-deck8-visit1.drive` run as one drive from `--map m2l2-sfa`, no god mode | After the lesson, `Back to ent-deck8 as it was left`; the holodeck objective completes and the rifle is taken back; the lifts to deck 7a and the bridge; Picard's scene skipped; `m3l1a-forever` loads ([drive routes](drive-routes.md)) |
| `ARENAVM_LOAD=auto arenavm --data <discs> --frames N` after that run | Starts in `m3l1a-forever` from its arrival save, with the arrival thread kept, so the opening scenes play |
| `scripts/check.sh` | Passes (`c0ccc52`) |

Known gaps: the rules are assumed; a level left during a scene isn't kept; any change of map other
than one the scripts ask for drops every kept level. Only Enterprise visit 1 has been played
through this way. See [saves](saves.md), [game variables](game-variables.md) and
[spawn spots](spawn-spots.md).
