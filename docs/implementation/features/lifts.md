# Lifts and riders

## What

A lift, platform or anything solid that a level script moves takes whoever stands on it along,
including up through a lift that is a cage taller than its floor. Since `3947729` characters are
carried by the same test, and since `be65fb2` a lift's call volume waits for the characters it
names: see [characters on lifts](characters-on-lifts.md).

Since `6f281c8` riders come down onto a platform as it rises or falls, and walls hold them back
([platforms](platforms.md)). Since `0d96085` lifts built of many short moves keep time at low frame
rates.

## How

1. Before the script and world step, the game loop records where every solid, visible script
   entity with a collider is (`World::solid_places`).
2. After the step, `World::carried(before, feet)` looks for one that moved and that the player
   stands on. Standing is tested at the centre of the feet and four points 12 units round it,
   against the entity's **real collision shape**: solid just under the feet before it moved
   (2 units down), or solid that has risen into them since.
3. The player moves by the same offset, then steps up one unit at a time (at most 64) out of any
   floor that rose faster than that. Rising motion clears any downward speed.
4. Doors from the map's keys are handled separately by `Movers`; a door blocked by the player
   stops. In a game that says so (Elite Force, since #86: `Door::carries`), the player on one
   (`Door::under`) is moved by what it moved in the frame, unless the world would then hold them
   (`work_doors`). Elite Force II's and Alice's movers don't take riders.
   Elite Force's characters (since #88: `script::riding`) ride the same way, on a door
   (`work_doors`) and on what a script moves (`tick_world`), living or dead: who is on it is asked
   before it moves. One the world would then hold goes only up or down, or stays. A door going by
   itself goes back (`Door::back_off`) from a living one it couldn't carry up, or one under it as
   it comes down to open; a script's mover goes on. Scripts' `World::carry_riders` is for the other
   games' characters only, and they are unchanged.
5. Since `3947729` `World::tick` also moves characters standing on what moved
   (`World::carry_riders`, through `carried`), and a `moveto` given again while a move is under
   way is measured from where that move ends, so the lift doesn't go past its stop
   ([characters on lifts](characters-on-lifts.md)).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::solid_places`, `World::carried`; `World::carry_riders` for characters (since `3947729`) |
| `src/arena/viewer/step.rs` | The carry step in `run` |
| `src/collision.rs` | `Collider::translated`, `Collider::contains` |
| `src/arena/script/riding.rs` | `aboard`, `on_movers`, `carry`, `comes_down_on` (Elite Force's characters) |

## Why

- **Real shape, not the box** (0.8.6). The training lift is a cage whose bounding box reaches far
  above its floor, so testing the box never matched and the player was left behind part way up.
  Recorded in the vault as a trouble note.
- **Step up out of a rising floor.** A lift that moves faster than one frame's carry would
  otherwise rise through the player.
- **The world, not the body, carries.** Script-moved entities live in the script `World`;
  `movement.rs` stays unchanged for Alice, whose controllers use `Collider::rider_feet` for their
  own platforms.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 ARENAVM_TRACE_FEET=1 arenavm --data <discs> --map ent-training1 --frames 1000` (on the lift, its button pressed) | The printed feet rise with the lift, `ground` throughout |
| The tests of `src/arena/script/riding.rs` | Several on a lift, a dead one, on and off a moving one, under a ceiling, under a descending lift |
| Start `borg5`, or `forgeboss`, with Elite Force's data | The squad rides down with the player; Munro rides the shaft lift up |
| `arenavm --data <discs> --arena-visit-check ent-training1` | Reaches its exit (part of the gate) |

`ARENAVM_USE` and `ARENAVM_TRACE_FEET` were added with this fix to reproduce such runs. No unit
test covers the player's carry; since `3947729` `a_character_standing_on_a_lift_rides_it`
(`src/arena/script/acting/moving_tests.rs`) covers `carried` through a character.
