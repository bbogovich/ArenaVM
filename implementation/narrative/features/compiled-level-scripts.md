# Compiled level scripts

## What

The first Elite Force's levels are run by compiled scripts (`real_scripts/**/*.ibi`). ArenaVM reads every one
and runs them as the level is played: tasks, waits, signals, loops, conditions and random choices, on the
entities they name. Movers, switches, sounds, cameras, fades, the player and
[characters](elite-force-characters.md) follow them. What isn't done yet is counted and said once, and the script goes on. This is another language
than Elite Force II's [level scripts](../architecture/level-scripts.md), and shares no interpreter with them.

Items: R-EF-004; A-EF-001.

## How

1. **Reading.** `ibi::Script::read` turns a file's blocks into a flat list of commands (`Op`). An unknown command, or members
   that don't fit it, is an error. `--arena-level-script-check` reads every script of the data and counts the commands and the
   keys `set` is given, and makes every kind of character the maps place; the gate runs it. A script may write a key
   without its `SET_`, and shorten a few further (`navgoal`, `bState`): `icarus::full_name` gives the one name used from there on.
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
6. **The camera.** `level/camera.rs` keeps where it is, which way it is turned and how wide it sees, and moves it a little each frame:
    - *Move, pan, zoom* go evenly from one value to the next in the time given. A move takes the camera off its track or flight;
      a pan ends the following.
    - *Track* leads it along `path_corner` entities, each naming the next as its target. It heads for its corner little by little
      (a tenth of a second is the measure), so it rounds the corners, and looks every tenth of a second whether it is within
      16 units. A track's speed is in units per tenth of a second, a corner's own `speed` in units a second; a corner's `radius`
      sets the distance. What else a corner names goes off as the camera passes. At the last corner the camera stays.
    - *Follow* turns it to the middle of a camera group, at once or little by little: at speed *s* it covers a share
      of *s*/10 of what is left each second (continuously).
    - *Distance* counts only on a track with a group followed: the camera is put that far from them, and while they move its
      speed along the track is raised or lowered to keep it so.
    - *Path* flies it as recorded. If it follows a group, the flight moves it and the group turns it.
7. **Recorded flights.** `level/flight.rs` reads `real_scripts/<name>.rof`: the letters `ROFF`, the version 1 and the number of steps
   (a float), then for each step six floats, how far it moves (x, y, z) and turns (pitch, yaw, roll). There are ten steps a second, and
   it goes evenly between them. `play` flies a thing from where it stands, and the script's task ends with the flight.
8. **Not done yet.** Each such command or key is counted in `World::deferred` and printed once.
9. **Saving.** `Save::level_scripts` holds the machine, the delays, the camera with its track or flight, the things in flight and what has been set off. A script goes on in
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
| `src/games/ef1/level/camera.rs` | `Camera`, `Track`, `Follow`, `Distance`; `Scene::camera`, `show` |
| `src/games/ef1/level/flight.rs` | `Recording`, `Flight`; `Scene::play`, `fly` |
| `src/games/ef1/characters.rs` | `is`, `act`, `undone` |
| `src/games/mod.rs` | `LevelScripts`, `Rules::level_scripts` |
| `src/arena/script/stage.rs` | `Stage`; `World::fire_named`, `fire_plainly`, `send`, `look_from`, `fade_over`, `say_sound` |
| `src/arena/script/savestate.rs` | `Save::level_scripts` |

## Why

- **The queue in between.** Shared code fires targets from many places. Noting them and working them off in one place gives the game its own
  classes without naming them in shared code, and keeps a chain that sets itself off from recursing.
- **One narrow way to characters.** Issue #42 put characters behind it and changed no caller.
- **Not Elite Force II's camera path.** That one passes through its nodes on a smooth curve, at speeds counted in nodes. This one
  chases corners with a heading that lags, and its way depends on its speed, so the two share no code.
- **Small fixed steps.** The heading is worked out in steps of at most a hundredth of a second, so the way hardly depends on the frame rate.
- **`start.rs` still reads the opening scripts.** Where a map opened from the list begins is needed before anything runs, by the walk
  check too, so it stays.

## Assumed

- Medium skill: entities not meant for it are left out.
- Spawn flag 128 keeps a trigger off until something turns it on.
- `target_change_parm` gives its values to whoever set it off.
- A pan's direction counts by its sign.
- Characters' eyes are as high as the player's when a camera follows them.
- Whom a camera follows stands still below 3 units a second; its distance is then left as it is.
- A flight that turns the camera adds its turns to the way the camera faced.
- A camera's shake is felt at full strength for its whole time, as many degrees either way as its number.
- One script names a `set` key by asking for its value; the key itself is meant.

## How to test

| Test | Expect |
|---|---|
| Unit tests in `src/games/ef1/ibi.rs`, `icarus.rs`, `level.rs` and `level/` | Pass |
| `arenavm --data <BaseEF> --arena-level-script-check` | Last line `1918 of 1918 level scripts read whole`, the number of commands, and `122 of 125 kinds of characters whole` |
| The same data, `ARENAVM_TRACE_SCRIPTS=1`, `--map tutorial` | Each command as it runs, with its time and entity |
| The same with `borg1` and `voy5` (their scenes begin by themselves; `borg1`'s track comes 105 s in) | `the camera reaches …` for `intro_path1` to `6`, and `camera1_t1` to `4`; captures show the shot going along |
| The same with a drive that puts the player at 904 -1144 -30 in `dn4`, or at 638 -382 240 in `forge2` | `dn4`: the track, then a recorded flight at 13.7 s; `forge2`: `endtrack` at 60 s |
| The same with a drive to 785 -730 150 and `use` in `holodeck` | Its cuts, then at 53 s the track that keeps 64 units off two characters. It stands still until they can walk (#42); only a unit test shows it moving |
| `save` in a drive on `voy5`'s track or in `dn4`'s flight, then `ARENAVM_LOAD` | The camera goes on from where it was: at the same moments it is within a unit of the unbroken run |
