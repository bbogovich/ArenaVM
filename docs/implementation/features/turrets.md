# Turrets (`useentity`)

## What

Since `7f46d71` a script's `$player.useentity($thing)` puts the player in a stationary vehicle:
a thing whose model definition has `classname StationaryVehicle`, such as `m6-exterior`'s turret
(the Enterprise's auxiliary photon cannon). While in it the player:

- looks out from the vehicle's origin and doesn't walk;
- can turn the view no further than the definition's `restrictrotation` (either way from the
  vehicle's map `angle`) and `restrictpitch` (up or down) allow;
- is given the definition's `setweapon` weapon and holds it;
- sees the vehicle's model turn with the view, yaw and pitch (since `1380a29`);
- can't change weapon with the next, previous or slot keys when the definition has
  `disableinventory` (since `1380a29`).

A script's `lock` on the vehicle keeps the player in; once `unlock`ed, Use gets out, the
vehicle's weapon is taken away and the weapon held before comes back. The vehicle is kept in saves
and shown in the debug dump.

The model turning and the weapon lock are unit-tested only; they have not been seen in the real
loop, as reaching `m6-exterior`'s stage 2 needs its stage 1 played. The whole model turns, so a
turret with a separate base would turn its base too (`ARENAVM.md`). Before `1380a29` the turret's
model stayed facing where the map put it and the weapon keys still changed weapon.

Before, `useentity` was an unknown command: `m6-exterior`'s stage 2 starts with
`$player.useentity($turret)`, so the player was never put in the turret.

## How

1. **Reading the definition.** `useentity` in `player_command` (`src/arena/script/arsenal.rs`)
   finds the entity named, reads its `model` key (under `models/` if not already), and reads
   that model definition's server commands. `Vehicle::from_tiki` (`src/arena/script/vehicle.rs`)
   takes the last `classname`, `restrictrotation`, `restrictpitch` and `setweapon` given, and
   notes whether `disableinventory` is there at all (`Vehicle::no_inventory`); a
   `classname` other than `StationaryVehicle` (any case) is not a vehicle, and the command is
   counted as unknown (`useentity on <path>`). A limit that is missing, not a number or not above
   0 means no limit that way.
2. **Getting in.** The weapon held is noted (`held_before`); the `setweapon` weapon is given as a
   pickup would give it and selected, and its name noted (`given`). `World::vehicle` holds the
   result.
3. **Each frame.** The game loop (`Game::move_player`, `src/arena/viewer/player.rs`) zeroes the walking input while in
   a vehicle, puts the player's feet one eye height below the vehicle's origin (so the eye is at
   the origin) with no velocity, and after the camera turns clamps it with
   `Vehicle::clamp_view`: yaw kept within the limit either side of the vehicle's `angle`,
   wrapped across ±180°, and pitch within its limit. Since `1380a29` the vehicle's entity is
   then given the rotation `Vehicle::turned(yaw, pitch)` (yaw about z, then pitch, up positive),
   as the player's own weapon is turned, so its model follows the clamped view.
4. **Weapon keys.** The next and previous inventory keys and the six slot keys go through
   `World::player_switch_weapon` (since `1380a29`), which does nothing while the player is in a
   vehicle with `no_inventory`; otherwise it cycles or chooses as before. Script and drive
   weapon selections don't go through it and are unchanged.
5. **Lock and getting out.** `lock` and `unlock` on the vehicle's entity set `Vehicle::locked`.
   Use (`+use`) while in an unlocked vehicle calls `World::leave_vehicle`: the given weapon is
   removed from the arsenal and the one held before selected again (or the first weapon, if that
   one is gone).
6. **Saves and the dump.** `Save::vehicle` holds the whole `Vehicle` (`no_inventory` included; older saves read it as false); the debug dump shows
   `in vehicle <name> (locked), weapon <weapon>`.

```mermaid
flowchart TD
    U["$player.useentity($turret)"] --> T{"model definition:<br/>classname StationaryVehicle?"}
    T -->|no| X["counted as unknown"]
    T -->|yes| V["Vehicle: angle, restrictrotation,<br/>restrictpitch, setweapon"]
    V --> W["weapon held noted; setweapon given and selected"]
    W --> F["each frame: no walking, eye at the origin,<br/>view clamped, model turned with it;<br/>weapon keys off if disableinventory"]
    F --> L{"locked?"}
    L -->|yes| F
    L -->|no, Use pressed| O["leave_vehicle: weapon taken,<br/>the one held before back"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/vehicle.rs` (new in `7f46d71`) | `Vehicle` (`ent`, `yaw`, `yaw_limit`, `pitch_limit`, `weapon`, `locked`, `held_before`, `given`, `no_inventory` since `1380a29`); `Vehicle::from_tiki`, `clamp_view`, `turned` (`1380a29`) |
| `src/arena/script/arsenal.rs` | `useentity` in `player_command` |
| `src/arena/script/world.rs` | `World::vehicle`, `World::leave_vehicle`, `World::player_switch_weapon` (`1380a29`); `lock` and `unlock` on the vehicle in `commands/triggers.rs`; the dump line |
| `src/arena/viewer/player.rs`, `src/arena/viewer/step.rs` | `run`: no walking in a vehicle, Use to get out, the eye at the origin, the view clamped and the vehicle's rotation set from it; the weapon keys through `player_switch_weapon` |
| `src/arena/script/savestate.rs` | `Save::vehicle`; `capture`, `apply` |

## Why

- **The definition says what it is.** The turret's model definition carries `classname
  StationaryVehicle`, `restrictrotation`, `restrictpitch` and `setweapon`, so the vehicle is read
  from the data rather than written per level.
- **Lock is the script's.** `m6-exterior` locks the turret straight after putting the player in;
  getting out with Use is allowed only once unlocked.
- **The model follows the view.** A turret that stays still while the view swings round reads as
  firing out of its side; turning the whole entity is the simplest match, at the cost of a
  turret with a separate base turning its base too.
- **The weapon lock is the player's only.** `disableinventory` is about what the player can do;
  scripts and drive steps choosing a weapon are left alone so a level's own set-up still works.
- **The held weapon comes back.** The turret's weapon is the vehicle's, not the player's, so it
  is taken away on getting out.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_stationary_vehicle_reads_its_limits_and_weapon` (`vehicle.rs`) | Pass |
| Unit test `the_view_turns_only_as_far_as_the_vehicle_lets_it` (`vehicle.rs`) | Pass |
| Unit test `a_locked_vehicle_keeps_the_player_in_until_unlocked` (`commands/triggers.rs`) | Pass: `lock` and `unlock` set the flag; `leave_vehicle` empties `World::vehicle` |
| Unit test `the_model_turns_to_where_the_view_looks` (`vehicle.rs`, `1380a29`) | Pass: a view turned 90° faces the model along y; looking up raises its front |
| Unit test `a_vehicle_with_no_inventory_keeps_the_player_to_its_weapon` (`world.rs`, `1380a29`) | Pass: next and slot keys change nothing while `no_inventory`; they work again once it is cleared or the player is out |
| `m6-exterior` in the real loop, with teleports and `ARENAVM_GOD` (a check, not a play-through) | The three sabotage devices, solved by holding Use, complete `ClearHullOfSaboteurs`; the end-of-stage scene skips; `beginStage2` puts the player in the turret, locked, with the Enterprise cannon's view, and `DisableIdryllCommandShip` shows (at `7f46d71`) |
| F8 in the turret | The dump has `in vehicle <name> (locked), weapon …` |
| In the turret, turn the view and press the weapon keys | The cannon's model follows the view; the weapon doesn't change (not yet seen in a run) |
| `scripts/check.sh` | Passes (`7f46d71`, `1380a29`) |

Known gaps: only checked in `m6-exterior` with teleports and god mode; the stage 2 fight itself
has not been played. The model turning with the view and the weapon lock are unit-tested only. `m6-exterior`'s `handlesdamage` and `maxbosshealth`, which
stage 2 uses for the Enterprise's health bar and the command ship's components, are still not
implemented. See [player arsenal and items](../architecture/arsenal.md) and [saves](saves.md).
