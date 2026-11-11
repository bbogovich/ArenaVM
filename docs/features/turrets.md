# Turrets (`useentity`)

## What

Since `7f46d71` a script's `$player.useentity($thing)` puts the player in a stationary vehicle:
a thing whose model definition has `classname StationaryVehicle`, such as `m6-exterior`'s turret
(the Enterprise's auxiliary photon cannon). While in it the player:

- looks out from the vehicle's origin and doesn't walk;
- can turn the view no further than the definition's `restrictrotation` (either way from the
  vehicle's map `angle`) and `restrictpitch` (up or down) allow;
- is given the definition's `setweapon` weapon and holds it.

A script's `lock` on the vehicle keeps the player in; once `unlock`ed, Use gets out, the
vehicle's weapon is taken away and the weapon held before comes back. The vehicle is kept in saves
and shown in the debug dump.

Not done (`ARENAVM.md`): the definition's `disableinventory`, so weapons can still be changed in
the turret; and the vehicle's model turning with the view, so the turret's model stays still.

Before, `useentity` was an unknown command: `m6-exterior`'s stage 2 starts with
`$player.useentity($turret)`, so the player was never put in the turret.

## How

1. **Reading the definition.** `useentity` in `player_command` (`src/arena/script/arsenal.rs`)
   finds the entity named, reads its `model` key (under `models/` if not already), and reads
   that model definition's server commands. `Vehicle::from_tiki` (`src/arena/script/vehicle.rs`)
   takes the last `classname`, `restrictrotation`, `restrictpitch` and `setweapon` given; a
   `classname` other than `StationaryVehicle` (any case) is not a vehicle, and the command is
   counted as unknown (`useentity on <path>`). A limit that is missing, not a number or not above
   0 means no limit that way.
2. **Getting in.** The weapon held is noted (`held_before`); the `setweapon` weapon is given as a
   pickup would give it and selected, and its name noted (`given`). `World::vehicle` holds the
   result.
3. **Each frame.** The game loop (`run`, `src/arena/viewer.rs`) zeroes the walking input while in
   a vehicle, puts the player's feet one eye height below the vehicle's origin (so the eye is at
   the origin) with no velocity, and after the camera turns clamps it with
   `Vehicle::clamp_view`: yaw kept within the limit either side of the vehicle's `angle`,
   wrapped across ±180°, and pitch within its limit.
4. **Lock and getting out.** `lock` and `unlock` on the vehicle's entity set `Vehicle::locked`.
   Use (`+use`) while in an unlocked vehicle calls `World::leave_vehicle`: the given weapon is
   removed from the arsenal and the one held before selected again (or the first weapon, if that
   one is gone).
5. **Saves and the dump.** `Save::vehicle` holds the whole `Vehicle`; the debug dump shows
   `in vehicle <name> (locked), weapon <weapon>`.

```mermaid
flowchart TD
    U["$player.useentity($turret)"] --> T{"model definition:<br/>classname StationaryVehicle?"}
    T -->|no| X["counted as unknown"]
    T -->|yes| V["Vehicle: angle, restrictrotation,<br/>restrictpitch, setweapon"]
    V --> W["weapon held noted; setweapon given and selected"]
    W --> F["each frame: no walking, eye at the origin,<br/>view clamped"]
    F --> L{"locked?"}
    L -->|yes| F
    L -->|no, Use pressed| O["leave_vehicle: weapon taken,<br/>the one held before back"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/vehicle.rs` (new in `7f46d71`) | `Vehicle` (`ent`, `yaw`, `yaw_limit`, `pitch_limit`, `weapon`, `locked`, `held_before`, `given`); `Vehicle::from_tiki`, `clamp_view` |
| `src/arena/script/arsenal.rs` | `useentity` in `player_command` |
| `src/arena/script/world.rs` | `World::vehicle`, `World::leave_vehicle`; `lock` and `unlock` on the vehicle in `Binding::command`; the dump line |
| `src/arena/viewer.rs` | `run`: no walking in a vehicle, Use to get out, the eye at the origin, the view clamped |
| `src/arena/script/savestate.rs` | `Save::vehicle`; `capture`, `apply` |

## Why

- **The definition says what it is.** The turret's model definition carries `classname
  StationaryVehicle`, `restrictrotation`, `restrictpitch` and `setweapon`, so the vehicle is read
  from the data rather than written per level.
- **Lock is the script's.** `m6-exterior` locks the turret straight after putting the player in;
  getting out with Use is allowed only once unlocked.
- **The held weapon comes back.** The turret's weapon is the vehicle's, not the player's, so it
  is taken away on getting out.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_stationary_vehicle_reads_its_limits_and_weapon` (`vehicle.rs`) | Pass |
| Unit test `the_view_turns_only_as_far_as_the_vehicle_lets_it` (`vehicle.rs`) | Pass |
| Unit test `a_locked_vehicle_keeps_the_player_in_until_unlocked` (`world.rs`) | Pass: `lock` and `unlock` set the flag; `leave_vehicle` empties `World::vehicle` |
| `m6-exterior` in the real loop, with teleports and `ARENAVM_GOD` (a check, not a play-through) | The three sabotage devices, solved by holding Use, complete `ClearHullOfSaboteurs`; the end-of-stage scene skips; `beginStage2` puts the player in the turret, locked, with the Enterprise cannon's view, and `DisableIdryllCommandShip` shows (at `7f46d71`) |
| F8 in the turret | The dump has `in vehicle <name> (locked), weapon …` |
| `scripts/check.sh` | Passes (`7f46d71`) |

Known gaps: only checked in `m6-exterior` with teleports and god mode; the stage 2 fight itself
has not been played. The turret's model doesn't turn with the view, and weapon switching isn't
blocked (`disableinventory` not done). `m6-exterior`'s `handlesdamage` and `maxbosshealth`, which
stage 2 uses for the Enterprise's health bar and the command ship's components, are still not
implemented. See [player arsenal and items](../architecture/arsenal.md) and [saves](saves.md).
