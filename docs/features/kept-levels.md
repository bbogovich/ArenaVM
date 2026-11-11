# Levels kept across level changes

## What

Since `c0ccc52` a level that the scripts change away from is kept in memory, and changing back to
it brings it back as it was left: its characters, threads, doors, objectives and variables. The
player arrives at the arrival spot the level change names, that spot's thread runs, and the player
carries what they carry now, not what they carried when they left. A kept level is set up afresh
instead when a `game.` variable its setup read (and didn't itself clear) has changed since, as the
mission number does between Enterprise visits. Saves keep the kept levels.

The rule for when a kept level is set up afresh is ArenaVM's, **assumed**, and marked so in
`ARENAVM.md` ("Levels come back as they were left (assumed)"). Whether and how the original keeps
levels isn't documented; the scripts expect it.

Before, every level change loaded the level fresh. On Enterprise visit 1, chained from `m2l2`, the
return from the holodeck lesson replayed deck 8's arrival scene and reset its step counter to 0,
so the visit could never reach its five steps.

## How

1. **Noting what the setup reads.** A freshly made `World` starts with `setup_reads` set. While
   it is, every `game.` variable a script reads (`getfloatvar`, `getstringvar`, `getvectorvar`,
   `doesvarexist`) is noted with the value it held at its first read, and every `game.` variable a
   script writes (`setfloatvar`, `setstringvar`, `setvectorvar`, `removevar`) is noted as written
   (`World::note_var`). Names are compared without the `game.` prefix and in lower case.
2. **The end of the setup.** `script::step` calls `World::end_setup` after each step of the
   script VM; the first call takes `setup_reads`, so the setup is the level's first script step
   (what `main` and the threads it starts run before they first wait). What is left are the
   variables the setup read and didn't write, with their values: `World::setup_vars`.
3. **Flags.** A variable the setup read while it held something (not unset, 0 or empty text) and
   then wrote is a flag one level raises for the next to act on, such as
   `game.globalTurboliftRide` for the lift ride. It goes into `World::setup_flags`; the game loop
   gathers every level's flags into one set as it leaves the level, and flags are never compared.
4. **Leaving a level.** When the script world asks for a level change (`World::next_level`, from a
   script or a fired `trigger_changelevel`), the loop marks the change as one that keeps
   (`keep_left`). As the change is made it captures the level being left as a save
   (`capture`, the same record a saved game uses) and puts it in `kept` under the map's name,
   unless a scene holds the camera (`savestate::blocked`), in which case nothing is kept. Any
   other change of map (the interface's `map` command, a level exit the loop's movers handle,
   the menu, a developer key) clears `kept` and the flags.
5. **Coming back.** After the next level is loaded fresh, a kept entry for it is taken out of
   `kept`. If `World::setup_holds` says every one of its `setup_vars` that isn't a flag still holds
   the same value among the `game.` variables carried in, `return_to` restores it: the arrival
   threads the fresh load queued are taken, the kept state is put in (`restore`), those threads are
   queued again, the arsenal is emptied (the carried inventory goes on top next), the camera is
   made from the arrival, and the player stands at the fresh arrival's feet. It prints `Back to
   <map> as it was left`. Otherwise the fresh level stays, set up from scratch.
6. **Saving.** The `auto` save written at each level change, and every other save, holds `kept`
   and the flags; loading a save restores both. A save also keeps the threads waiting to start
   (`World::start_threads`), so a save made on arriving still runs the arrival thread; before, they
   were dropped.
7. **Turbolifts.** The script command `map` sets an entity's `map` key: a deck's turbolift points
   its `trigger_changelevel` at the next deck this way. Before `c0ccc52` it was ignored, so no
   Enterprise lift went anywhere.

```mermaid
flowchart TD
    N["World::next_level (script or trigger)"] --> K{"scene holding the camera?"}
    K -->|no| C["capture → kept[map]"]
    K -->|yes| X["not kept"]
    O["map word, walked level exit,<br/>menu, developer key"] --> CL["kept and flags cleared"]
    C & X --> L["load the next level fresh"]
    CL --> L
    L --> Q{"kept entry for it?"}
    Q -->|no| F["fresh setup"]
    Q -->|yes| H{"setup_holds: its setup_vars<br/>(flags left out) unchanged?"}
    H -->|no| F
    H -->|yes| R["return_to: kept state, arrival thread,<br/>arrival spot, inventory carried now"]
    F & R --> A["auto save (kept, flags, start_threads)"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/viewer.rs` | `run`: `kept`, `flags`, `keep_left`; `return_to`; `capture` (split from `write_save`); `write_save` (writes `kept` and `flags`) |
| `src/arena/script/world.rs` | `World::setup_reads`, `setup_vars`, `setup_flags`; `note_var`, `end_setup`, `setup_holds`; `start_thread_public`; the `map` command in `Binding::command` |
| `src/arena/script/mod.rs` | `step` calls `World::end_setup` |
| `src/arena/script/savestate.rs` | `Save::setup_vars`, `kept`, `flags`, `start_threads` (all `#[serde(default)]`); `capture`, `apply` (restores `start_threads` and `setup_vars`) |

## Why

- **The decks are written for it.** Each Enterprise deck sets its visit up from scratch in
  `main` (the arrival scene, the step counter reset) and handles a return only in its arrival
  thread (`justLoadedDeckThread` on deck 8), and scripts call `dontSaveOrientation` before
  leaving. Loaded fresh on every return, deck 8 replayed its arrival after the holodeck lesson.
- **A rule for when a kept level is stale.** The same deck is visited again in later missions and
  must be set up for that visit. The mission number is read by the setup; the setup's own reads,
  less what it writes, name what the setup depends on, with no list per level. A flag the setup
  clears (the lift ride) says how the player arrived, not which visit it is, so it is left out.
- **Only script changes keep.** A developer jump, a menu choice or a loaded game is a new start,
  not a return.
- **Saves must hold it.** Without the kept levels in the `auto` save, loading it would lose deck
  8 as it was left. And on visit 1 an automatic save made on arriving dropped the arrival
  thread, as saves didn't keep threads waiting to start (`c0ccc52`'s commit message).

## How to test

| Test | Expect |
|---|---|
| Unit test `a_levels_setup_depends_on_the_game_variables_it_only_reads` | Pass: `game.Mission` read is a dependency, `game.liftRide` read and cleared is a flag, a `level.` variable isn't noted, a changed dependency fails `setup_holds`, a flag is left out |
| Unit test `a_changelevel_names_its_spawn_spot_and_the_player_arrives_there` | Pass: a script's `map` points the level change at another map (`m3$fromM1`) |
| `ARENAVM_AIM=1`, `m2l2-sfa.drive` and `ent-deck8-visit1.drive` run as one drive from `--map m2l2-sfa`, no god mode | After the lesson, `Back to ent-deck8 as it was left`; the holodeck objective completes and the rifle is taken back; the lifts to deck 7a and the bridge; Picard's scene skipped; `m3l1a-forever` loads ([drive routes](drive-routes.md)) |
| `ARENAVM_LOAD=auto arenavm --data <discs> --frames N` after that run | Starts in `m3l1a-forever` from its arrival save, with the arrival thread kept, so the opening scenes play |
| `scripts/check.sh` | Passes (`c0ccc52`) |

Known gaps: the rule is assumed; a level left during a scene isn't kept; any change of map other
than one the scripts ask for drops every kept level. Only Enterprise visit 1 has been played
through this way. See [saves](saves.md), [game variables](game-variables.md) and
[spawn spots](spawn-spots.md).
