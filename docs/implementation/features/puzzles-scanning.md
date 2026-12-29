# Puzzles and tricorder scanning

## What

Since `425d449` the tricorder scans. Holding its fire on something within 640 units
(**assumed**) scans it: an unsolved puzzle in its sights first, otherwise the nearest thing with a
gameplay archetype, whose descriptions from the gameplay database are shown on screen in the
game's own words while the scan stays on it. A puzzle is solved by holding its item to it for its
time: holding Use within 128 units, as before, or holding the tricorder's scan on it.

Puzzles now read their settings and threads from the map's own keys as well as from script
commands, so placed puzzles work: before, only script commands set them, and a puzzle the map
set up (such as `m1l1a`'s forcefield panel) ran nothing when solved. Setting a puzzle's failed
thread no longer marks it solved, and a script's `puzzleobject_solved`, `_failed` and `_canceled`
run that thread.

Shots also changed with this work: a solid placed model is hit by its solid box, a hit just past
where the world sweep stopped counts, and shootable volumes set into a wall take shots that meet
the wall within 48 units of them (**assumed**). The `ent-training3` conduit and cracks break when
shot.

Since `6eead51`, while Use is held on a puzzle, the item it names (`puzzleobject_itemtouse`,
matched by the weapon's name or `typeName`, so either tricorder or the datapad) comes out and
scans, with its scan clips and sounds (**inferred**, not traced in the data); before, the hold
solved it with nothing in hand moving or heard ([clip sounds and the tricorder's
scan](clip-sounds.md)).

Since `74d477e` the tricorder's minigames (wave matching, power routing, keypads) run from the
game's own scripts and screens, played with the mouse while the level goes on. With "Play the
tricorder's puzzles" off in Game Options (`ARENAVM_PUZZLES=0`; the default for a drive) holding
solves them. One of each kind has been solved in the real loop by a drive pressing its buttons;
the others, the time limits and a controller haven't been tried. Saving waits until the puzzle is
over. Since `172a12e` a generator that puts up no puzzle on Easy (`m7l1b`,
`becomeModBarInSkill`) is solved by holding the tricorder on it for 2 seconds.

## How

1. **Puzzle keys.** `puzzleobject_itemtouse`, `_timetouse`, `_solvedthread`, `_itemusedthread`,
   `_canceledthread`, `_failedthread` and `_timerhudname` given by a script are stored under those
   same names in the entity's keys (replacing any of another case), so a map's keys and a
   script's commands read alike (`Ent::key` is case-insensitive). Before, script commands stored
   them under private names (`puzzle_time`, `puzzle_solved`, …) that map keys never reached.
2. **An open puzzle.** `World::puzzle_open` is true for a `puzzle_object` that is there, not hidden,
   not done (`puzzle_done`) and has been told its item (`puzzleobject_itemtouse` not empty).
   `puzzleobject_deactivate` marks it done; `_activate` and `_reset` open it again.
3. **What the scan is on.** Each frame the game loop sets `World::scanned` from
   `arsenal::scan_target`: nothing unless the weapon in hand has `hasscanner`
   (`PlayerWeapon::scanner`) and its primary fire is running. It looks along the aim from the eye,
   up to the first wall or `SCAN_RANGE` (640), at open puzzles and at things whose `archetype`
   names a gameplay object with a `Description1`. A thing's box is its `setsize` (`Ent::size`), its
   brush model, 32 units round its origin for a placed model, or, for a puzzle with neither, 16
   units round it (both **assumed**). A puzzle in the sights comes before anything else; otherwise
   the nearest.
4. **Solving.** `World::tick_puzzle(dt, feet, using, held, scanned)` starts a puzzle when the scan
   is on an open one, or when Use is pressed within 128 units of one, and runs its item-used
   thread. It goes on while Use is held or the scan stays on it; letting go runs the canceled
   thread. After `puzzleobject_timetouse` (3 s if none) it is marked done and the solved thread
   runs. The progress bar shows unless the puzzle's timer screen is `emptyhud`
   (`World::puzzle_shows_timer`). A minigame (`tri_keypad`, `tri_route`, `tri_mod`) has no such
   time: see below.
5. **A minigame's own end.** `puzzleobject_solved` marks the puzzle done and runs its solved
   thread; `puzzleobject_failed` and `puzzleobject_canceled` run theirs. Each ends the hold in
   progress.
6. **Captions.** `archetype` on a thing that isn't a character is kept as a key.
   `World::scan_lines(id)` gives the archetype's `Description1` to `3` as string-table keys; the
   game loop draws each through `Ui::say` (`$$key$$`), in a pale blue, while the scan is on it.
7. **Shots.** In `arsenal::trace`, a thing's box counts if the shot meets it within a margin past
   the world sweep's stopping point (2 units; 48 for a trigger volume), so a prop that stopped the
   sweep on its own collider is hit, and a crack 33 units behind its rock face is hit by a shot at
   the face. `World::damage_bounds_of` (in `src/arena/script/acting/harm.rs`) uses a solid placed model's collider extent when
   it has no model bounds.

```mermaid
flowchart TD
    F["tricorder fire held<br/>(hasscanner, firing MODE1)"] --> ST["arsenal::scan_target:<br/>open puzzle first, else archetype"]
    ST --> SC["World::scanned"]
    U["Use pressed within 128 / held"] --> TP
    SC --> TP["World::tick_puzzle"]
    TP -->|start| IU["itemused thread"]
    TP -->|let go| CA["canceled thread"]
    TP -->|timetouse reached| SO["puzzle_done; solved thread"]
    SC --> SL["World::scan_lines → Ui::say<br/>captions on screen"]
    SC --> DR["ARENAVM_DRIVE prints 'scan … on …'"]
    MK["map keys or script commands<br/>puzzleobject_*"] --> TP
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `PlayerWeapon::scanner` (`hasscanner` in `read_weapon`), `SCAN_RANGE`, `scan_target`, `trace` (the hit margins) |
| `src/arena/script/world.rs` | `World::scanned`, `tick_puzzle`, `puzzle_open`, `puzzle_shows_timer`, `puzzle_progress`, `scan_lines`, `trigger_spots` (open puzzles); `Ent::size`; `puzzleobject_*` in `commands/triggers.rs`; `setsize`, `archetype`, `getmins`/`getmaxs` in `commands/entities.rs` |
| `src/arena/script/acting/harm.rs` | `World::damage_bounds_of` (a solid prop's collider) |
| `src/arena/viewer/step.rs`, `src/arena/viewer/hud.rs` | `run`: `World::scanned` set each frame; the captions; the progress bar |
| `src/arena/script/mod.rs` | `visit_level`: open puzzles visited |

## Why

- **Keys under the map's names.** A puzzle can be set up by the map or by a script; keeping both
  under one set of names means `tick_puzzle` reads one place. `m1l1a`'s FindChell objective never
  completed because its panel's solved thread was a map key.
- **Not usable until told its item.** A script sets up a puzzle's item when the level reaches it;
  before then, holding Use near it does nothing.
- **Failed is not solved.** Setting `puzzleobject_failedthread` used to mark the puzzle done with
  nothing run, so `m1l2b`'s generators could never be modulated.
- **The scan finds puzzles first.** A puzzle panel often sits behind or inside something with its
  own description; the panel is what the player is aiming the tricorder for.
- **Scan range and boxes assumed.** The range and the boxes round things with no shape are in the
  game code, which is never read; 640, 32 and 16 are chosen to fit the levels checked.
- **A shot margin for volumes in walls.** Shootable cracks are volumes set into the rock behind a
  surface; the world sweep stops at the surface, so a shot would never reach them. 48 units is
  **assumed**, from `ent-training3`'s cracks sitting 33 units behind their rock.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training3.drive arenavm --data <discs> --map ent-training3 --frames 200000` | `scan … on …` lines for the crystal and the modulation console; their objectives done; the conduit and cracks broken by shots |
| In `m1l1a-borg_sphere`, in the real loop: stand by the forcefield panel, face it and hold the tricorder's fire (a drive's `go`, `face` and `fire` steps) | FindChell completes after the panel's 5 s (the level note gives the place) |
| `ARENAVM_VISIT_FIGHT=1 ARENAVM_VISIT_LEVELS=8 arenavm --data <discs> --arena-visit-check m1l1a-borg_sphere` | Every mission 1 map reaches its exit, the generators in `m1l2c` and `m1l2b` modulated, through `m1l3` to `m2l0-sfa` and `m2l1-sfa` |
| In `zoo1`, hold the tricorder's fire on a picture, with `--capture` | Its caption shown |
| `scripts/check.sh` | Passes |

`425d449` was checked this way. No unit test covers puzzles or the scan.

Since `74d477e` the minigames play on their own screens; a drive holds Use instead unless
`ARENAVM_PUZZLES=1`. Known gaps (`ARENAVM.md`, `KNOWN_ISSUES.md`): the screen skins (`surface all +skin1`) do nothing. The scan's words are drawn by the [tactical display](tactical-display.md). The view
modes of the tricorder's alternate fire are on [tricorder view modes](tricorder-view-modes.md).
