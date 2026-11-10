# Drive routes

## What

Since `425d449`, `ARENAVM_DRIVE` plays a level through the real game loop from a list of player
actions: walk to a point, face something, press or hold Use, crouch, jump, climb a ladder, fire,
change weapon, wait, skip a scene. The actions go through the same controls a player's keys do, so the level's
triggers, doors, lifts, ladders, puzzles and tricorder scans answer as they would to a player, and
the run prints each step, each objective shown or completed, and what the tricorder scan is on.
Routes for the first three training levels, and since `ce059f9` for `m1l1a-borg_sphere` up to
where it is blocked, are kept in `scripts/drives/` on the code branch. Since `ae0249c` none of them
teleports.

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
    | `skip` | Skip the scene, as Esc does, once its script has given a `skipthread` and a scene holds the player; after 60 s with nothing to skip, prints so and goes on (since `e212c35`; [scene skipping](scene-skipping.md)) |
    | `free [s]` | Wait until no scene holds the player (at most s seconds, 240 by default) |
    | `level name` | Wait until that level has loaded (at most 300 s) |
    | `report` | Print the first twelve lines of the debug dump |

3. **Each frame.** While the game isn't paused, `run` hands `Drive::tick` what it can see
   (`Seen`: the map, the eye, the feet, whether the player is on the ground, whether a freeze, an
   immobile flag or a scene camera holds them, and the script world) and gets back `Controls`:
   a direction to walk, a yaw and pitch to look along, a teleport, jump, crouch, Use pressed and
   held, fire, a weapon slot and, since `e212c35`, a skip (`World::skip_scene`). The loop adds them to the keys' own: the walk direction to the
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
   The collision includes clip brushes, so a clip shows as floor or `#` though nothing is drawn
   there. Cells of about 20 units show narrow beams and walkways that 50-unit cells step over.

```mermaid
flowchart LR
    E["ARENAVM_DRIVE<br/>(steps, or @file)"] --> D["Drive::from_env"]
    D --> T["Drive::tick(dt, Seen)"]
    S["Seen: map, eye, feet, grounded,<br/>frozen, World"] --> T
    T --> C["drive::Controls: wish, face,<br/>teleport, jump, crouch, use, fire, weapon, skip"]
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
| `src/arena/viewer.rs` | `run`: the drive's controls merged with the keys; `driven.skip` to `World::skip_scene`; `drive_done_at` and the 4 s end |
| `src/arena/script/world.rs` | `World::solid_at` (what is in the way); `World::report` (the `report` step); `World::skip_thread`, `skip_scene` (the `skip` step) |
| `src/arena/script/mod.rs` | `floor_map` |
| `src/arena/mod.rs` | `Args::floor_map`, `--arena-floor-map` |
| `scripts/drives/` | `ent-training1.drive`, `ent-training2.drive`, `ent-training3.drive`; `m1l1a-borg_sphere.drive` (since `ce059f9`) |

## Why

- **Real loop, player actions.** The visit check teleports to triggers and kills or damages
  targets directly, so it can reach an exit a player couldn't. A route of player actions shows
  whether the level can be played: `isplayeronground` was missing (every `ent-training3` lesson
  after the console waits on it) and a driven forward push didn't climb ladders, neither of which
  the visit check could see.
- **Through the controls, not around them.** The drive only adds to what the keys and sticks give,
  so movement, crouch, ladders, Use selection, puzzles and firing run the same code as for a
  player.
- **No teleports.** `425d449`'s routes teleported twice where no route was found. Both were the
  route's fault, not the engine's, and are now played as a player would:
    - `ent-training1`'s crouch-jump crates (`f8f4d3a`): the route had gone straight from the near
      stack at the far one, a wall about 220 units high from the pit floor. The level's way is to
      drop into the pit, whose floor trigger removes a player clip, and climb the crates on the
      far side. Collision and movement were checked rather than assumed: the crates' boxes match
      the clip brushes round them, standing heights on them are right, and a crouch-jump
      (`sv_jumpvelocity` 325 from `game.cfg`, plus `sv_crouchjumpvelocity` 45) rises 85 units,
      enough for the 72-unit step a standing jump (66) can't make.
    - `ent-training3`'s night-vision cave (`ae0249c`): the way over the chasm is ordinary world
      brushes, a walkway of narrow beams, a platform and strips with one gap to jump. A straight
      line stuck on a pillar and fell, and the floor map at 50 units a cell was too coarse to show
      the beams (20 shows them).
- **Stop rather than teleport where the cause isn't known.** The `m1l1a` route (`ce059f9`) skips
  the opening, shoots a distribution node and a power coupling (which drops a forcefield), rides
  the lift and frees Chell with the tricorder, then ends:
  the power coupling that drops the next forcefield wasn't found in sight of anywhere a player
  can stand. Whether ArenaVM misses an opening or the coupling is meant to be destroyed some
  other way isn't established, so the route stops there and the level note says so. Getting this
  far needed two engine fixes, each in its own commit: shots stopping on clip brushes
  (`3b6cc31`; [shots and clip brushes](../architecture/collision-movement.md#shots-and-clip-brushes))
  and scenes that couldn't be skipped (`e212c35`).
- **A floor map, not a viewer.** Planning points for a route needs the floor's heights over an
  area; printing them as text lets a route be planned from a terminal.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ent-training1.drive arenavm --data <discs> --map ent-training1 --frames 200000` | No teleports and no step given up; every lesson's objective shown and done, `crouchjumpt1` included; the level changes to `ent-training2` (about 115 s in `425d449`'s run) |
| The same with `ent-training2` | No teleports; every objective done; the level changes to `ent-training3` (at 75 s) |
| The same with `ent-training3` | No teleports; the console, the crystal scan, the modulation console, the conduit and the five cracks complete their objectives; the level changes to `ent-training4` |
| The same with `m1l1a-borg_sphere` | No teleports and no step given up; the opening skipped (FindChell shown at about 6 to 8 s), FindChell completed at 52 s, and the route finished at the blocked forcefield |
| `arenavm --data <discs> --arena-floor-map "<map> x0 y0 x1 y1 32 ztop"` | A grid of depths, `#` and `.` |
| `scripts/check.sh` | Passes (the gate doesn't run the drives) |

`425d449` was checked this way: all three training routes reached the next level in one run each.
`f8f4d3a` and `ae0249c` checked training 1 and 3 with no teleport, and `ce059f9` the `m1l1a`
route; each passed the gate.
There is no unit test of `drive.rs`. Workflow: [playing a level through the real loop with a
drive route](../workflows/index.md#playing-a-level-through-the-real-loop-with-a-drive-route).
