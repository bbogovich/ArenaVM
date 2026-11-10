# Lifts and riders

## What

A lift, platform or anything solid that a level script moves takes whoever stands on it along,
including up through a lift that is a cage taller than its floor.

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
   stops.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::solid_places`, `World::carried` |
| `src/arena/viewer.rs` | The carry step in `run` |
| `src/collision.rs` | `Collider::translated`, `Collider::contains` |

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
| `arenavm --data <discs> --arena-visit-check ent-training1` | Reaches its exit (part of the gate) |

`ARENAVM_USE` and `ARENAVM_TRACE_FEET` were added with this fix to reproduce such runs. No unit
test covers `carried` yet.
