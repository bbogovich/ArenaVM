# Drive routes

## What

Since `425d449`, `ARENAVM_DRIVE` plays a level through the real game loop from a list of player
actions: walk to a point, face something, press or hold Use, crouch, jump, climb a ladder, fire,
change weapon, wait. The actions go through the same controls a player's keys do, so the level's
triggers, doors, lifts, ladders, puzzles and tricorder scans answer as they would to a player, and
the run prints each step, each objective shown or completed, and what the tricorder scan is on.
Routes for the first three training levels are kept in `scripts/drives/` on the code branch.

`--arena-floor-map` prints the floor's height over an area of a map, one character a cell, to plan
a route's points.

Before, the real loop could only be driven by the single-purpose hooks (`ARENAVM_TELEPORT`,
`ARENAVM_USE`, `ARENAVM_WALK`, `ARENAVM_FIRE`); a level could be played to its exit without hands
only by the staged visit check, which teleports to triggers and kills targets directly.

## How

1. **Reading the route.** `Drive::from_env` reads `ARENAVM_DRIVE`; a value starting with `@` is a
   file to read instead. Steps are separated by `;` or new lines, and `#` starts a comment. A step
   that can't be read is printed (`drive: can't read step '…'`) and left out.
2. **The steps.**

    | Step | Does |
    |---|---|
    | `go x y [z] [jump\|crouch]` | Walk to the point (within 20 units), facing it, and up or down to height z if given; with `jump` it jumps whenever on the ground, with `crouch` it stays crouched. Gives up after 30 s of free play |
    | `face x y z` | Turn to look at the point |
    | `climb x y z` | Push towards x y looking up (or down) until the feet are within 12 units of height z: ladders |
    | `tp x y z` | Put the player's feet there, at rest |
    | `use` | Press Use once |
    | `hold s` | Hold Use for s seconds |
    | `crouch s` | Hold crouch for s seconds |
    | `jump` | Press jump once |
    | `fire s [2]` | Hold fire (or, with `2`, the alternate fire) for s seconds |
    | `weapon n` | Change to the nth weapon carried, counting from 1 |
    | `wait s` | Do nothing for s seconds |
    | `free [s]` | Wait until no scene holds the player (at most s seconds, 240 by default) |
    | `level name` | Wait until that level has loaded (at most 300 s) |
    | `report` | Print the first twelve lines of the debug dump |

3. **Each frame.** While the game isn't paused, `run` hands `Drive::tick` what it can see
   (`Seen`: the map, the eye, the feet, whether the player is on the ground, whether a freeze, an
   immobile flag or a scene camera holds them, and the script world) and gets back `Controls`:
   a direction to walk, a yaw and pitch to look along, a teleport, jump, crouch, Use pressed and
   held, fire and a weapon slot. The loop adds them to the keys' own: the walk direction to the
   wished movement and to the ladder push, crouch and jump to the bindings' `+movedown` and
   `+moveup`, Use to `+use`, and fire to `+attackleft` or `+attackright`.
4. **Getting past what holds the player up.** In a plain `go`, every half second the drive checks
   how far the feet moved. Under 12 units, it tries, for 1.5 s each and in turn, what a player
   would: crouch under it, jump onto it, then jump and pull the legs up (a crouch jump). When a
   `go` gives up, it prints how far short it stopped and the solid entities just ahead
   (`World::solid_at`).
5. **What it prints.** `drive <time> <map> [<n>] <step>  (feet x y z)` as each step starts;
   `objective <time> <map> shown|done <name>` as objectives change; `scan <time> <map> on <class>
   <name> [<description keys>]` when the [tricorder scan](puzzles-scanning.md) moves to something;
   `drive <time> <map> finished` after the last step.
6. **Ending.** With `--frames`, a run whose drive has finished ends 4 s later with the usual last
   line, so a large frame count can be given and the drive decides when the run is over.
7. **The floor map.** `--arena-floor-map "map x0 y0 x1 y1 cell ztop"` loads the map with no
   window, runs its script for its first 5 s (scripts often add or remove clips), builds the
   collision with the doors and solid script entities, then sweeps a small box down from `ztop`
   at each cell. Each cell prints the floor's depth below `ztop` in steps of 32 units (`0`–`9`,
   then `a`–`z`), `#` where `ztop` is inside something, and `.` where there is nothing within
   1200 units. Rows run from y1 down to y0, columns from x0 to x1; a cell is at least 8 units.

```mermaid
flowchart LR
    E["ARENAVM_DRIVE<br/>(steps, or @file)"] --> D["Drive::from_env"]
    D --> T["Drive::tick(dt, Seen)"]
    S["Seen: map, eye, feet, grounded,<br/>frozen, World"] --> T
    T --> C["drive::Controls: wish, face,<br/>teleport, jump, crouch, use, fire, weapon"]
    C --> L["run: added to keys and sticks"]
    L --> P["Player, ladders, tick_puzzle,<br/>scan_target, pull_trigger"]
    P --> W["World: triggers, doors, objectives, scan"]
    W --> O["prints: drive, objective, scan lines"]
    W --> S
```

## Where

| File | Symbols |
|---|---|
| `src/arena/drive.rs` | `Drive` (`from_env`, `tick`, `finished`, `unstick`, `watch_objectives`), `Step`, `Gait`, `Controls`, `Seen`, `parse` |
| `src/arena/viewer.rs` | `run`: the drive's controls merged with the keys; `drive_done_at` and the 4 s end |
| `src/arena/script/world.rs` | `World::solid_at` (what is in the way); `World::report` (the `report` step) |
| `src/arena/script/mod.rs` | `floor_map` |
| `src/arena/mod.rs` | `Args::floor_map`, `--arena-floor-map` |
| `scripts/drives/` | `ent-training1.drive`, `ent-training2.drive`, `ent-training3.drive` |

## Why

- **Real loop, player actions.** The visit check teleports to triggers and kills or damages
  targets directly, so it can reach an exit a player couldn't. A route of player actions shows
  whether the level can be played: `isplayeronground` was missing (every `ent-training3` lesson
  after the console waits on it) and a driven forward push didn't climb ladders, neither of which
  the visit check could see.
- **Through the controls, not around them.** The drive only adds to what the keys and sticks give,
  so movement, crouch, ladders, Use selection, puzzles and firing run the same code as for a
  player.
- **Teleports are marked as such.** Where a route couldn't be found, the drive uses `tp`, and the
  level notes say so: one in `ent-training1` (over the crouch-jump crates, cleared by hand on
  0.8.3, so the route is the likely fault) and one in `ent-training3` (across the night-vision
  chasm, whose walkway `--arena-floor-map` doesn't show; whether it is solid in ArenaVM isn't
  established). `ent-training2` needs none.
- **A floor map, not a viewer.** Planning points for a route needs the floor's heights over an
  area; printing them as text lets a route be planned from a terminal.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ent-training1.drive arenavm --data <discs> --map ent-training1 --frames 200000` | Every lesson's objective shown and done; the level changes to `ent-training2` (about 115 s in `425d449`'s run) |
| The same with `ent-training2` | No teleports; every objective done; the level changes to `ent-training3` (at 75 s) |
| The same with `ent-training3` | The console, the crystal scan, the modulation console, the conduit and the five cracks complete their objectives; the level changes to `ent-training4` |
| `arenavm --data <discs> --arena-floor-map "<map> x0 y0 x1 y1 32 ztop"` | A grid of depths, `#` and `.` |
| `scripts/check.sh` | Passes (the gate doesn't run the drives) |

`425d449` was checked this way: all three training routes reached the next level in one run each.
There is no unit test of `drive.rs`. Workflow: [playing a level through the real loop with a
drive route](../workflows/index.md#playing-a-level-through-the-real-loop-with-a-drive-route).
