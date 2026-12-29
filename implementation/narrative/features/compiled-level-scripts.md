# Compiled level scripts

## What

The first Elite Force's levels are run by compiled scripts (`real_scripts/**/*.ibi`). ArenaVM reads every one
and runs them as the level is played: tasks, waits, signals, loops, conditions and random choices, on the
entities they name. Movers, switches, sounds, cameras, fades and the player follow them. Characters don't exist yet
(#42), so what a script asks of one is counted and said once, and the script goes on. This is another language
than Elite Force II's [level scripts](../architecture/level-scripts.md), and shares no interpreter with them.

Items: R-EF-004; A-EF-001.

## How

1. **Reading.** `ibi::Script::read` turns a file's blocks into a flat list of commands (`Op`). An unknown command, or members
   that don't fit it, is an error. `--arena-level-script-check` reads every script of the data and counts the commands and the
   keys `set` is given; the gate runs it.
2. **Running.** `icarus::Machine` holds the sequencers, one for each entity that has a script, and their
   tasks, signals and variables. It knows no level: it asks a `Host` for names, values and time, and to do an `Act`.
   Everything it keeps can be saved.
3. **The level.** `level::Scene` is that host. It starts the scripts the map names: the world's `spawnscript` first, then what the
   player's start sets off, then those of triggers and `target_scriptrunner`.
4. **What goes off.** With `Rules::level_scripts` declared, `World::fire` only notes what goes off (`World::stage`). `level.rs`
   decides what its class does, and hands movers and plain chains of targets back to the shared code (`fire_plainly`).
   At most 512 things go off in a tick.
5. **Characters.** `characters::act` is the only way to [them](elite-force-characters.md). A walk lasts until the character is there
   (`Machine::arrived`); what isn't done yet counts as over at once, so no script hangs. A character's lines are heard, and waited for as
   long as they last.
6. **Not done yet.** Each such command or key is counted in `World::deferred` and printed once.
7. **Saving.** `Save::level_scripts` holds the machine, the delays, the camera and what has been set off. A script goes on in
   the middle of a wait or a line. A save from before this has none, and its level starts its scripts anew.

```mermaid
flowchart LR
    M["map: triggers, targets, start"] -->|World::fire| Q["World::stage.fired"]
    Q --> L["level::Scene::set_off"]
    L -->|usescript, spawnscript| I["icarus::Machine"]
    I -->|Act| H["level::Scene (Host)"]
    H --> W["World: movers, camera, fade, sound, player"]
    H --> C["characters::act"]
    H -->|use| Q
    L -->|fire_plainly| W
```

## Where

| File | Symbols |
|---|---|
| `src/games/ef1/ibi.rs` | `Script`, `Op`, `Shot`, `path_of`, `census` |
| `src/games/ef1/icarus.rs` | `Machine`, `Host`, `Act`, `Value` |
| `src/games/ef1/level.rs` | `SCRIPTS`, `Scene`, `USED_TRIGGER` |
| `src/games/ef1/characters.rs` | `is`, `act`, `undone` |
| `src/games/mod.rs` | `LevelScripts`, `Rules::level_scripts` |
| `src/arena/script/stage.rs` | `Stage`; `World::fire_named`, `fire_plainly`, `send`, `look_from`, `fade_over`, `say_sound` |
| `src/arena/script/savestate.rs` | `Save::level_scripts` |

## Why

- **The queue in between.** Shared code fires targets from many places. Noting them and working them off in one place gives the game its own
  classes without naming them in shared code, and keeps a chain that sets itself off from recursing.
- **One narrow way to characters.** Issue #42 put characters behind it and changed no caller.
- **`start.rs` still reads the opening scripts.** Where a map opened from the list begins is needed before anything runs, by the walk
  check too, so it stays.

## Assumed

- Medium skill: entities not meant for it are left out.
- Spawn flag 128 keeps a trigger off until something turns it on.
- `target_change_parm` gives its values to whoever set it off.
- A camera that follows a group turns at most its speed in degrees a second; a pan's direction counts by its sign.
- A camera's shake is felt at full strength for its whole time, as many degrees either way as its number.
- One script names a `set` key by asking for its value; the key itself is meant.

## How to test

| Test | Expect |
|---|---|
| Unit tests in `src/games/ef1/ibi.rs`, `icarus.rs` and `level.rs` | Pass |
| `arenavm --data <BaseEF> --arena-level-script-check` | Last line `1918 of 1918 level scripts read whole` and the number of commands |
| The same data, `ARENAVM_TRACE_SCRIPTS=1`, `--map tutorial` | Each command as it runs, with its time and entity |
