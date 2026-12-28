# Characters on lifts

## What

Teammates ride lifts with the player, as mission 1's lifts need:

- **Characters are carried** (`3947729`). A character standing on anything solid that a script
  moves (a lift, a train) goes with it, by the same real-shape test that carries the player
  ([lifts and riders](lifts.md)).
- **A repeated `moveto` stops at its goal** (`3947729`). A lift told again to go where it is
  already going (a call volume firing on the way) stops where the first move was going.
- **Footing on where the lift is now** (`c8c725d`). The world's collision is rebuilt, when
  anything moved, before characters take their step, so a walking character on a moving lift
  finds the lift where it is this frame.
- **Call volumes wait for their passengers** (`be65fb2`). A lift's call volume
  (`trigger_volume_callvolume`) goes off only when the player and everyone its `requiredentity`
  names stand in it, and while the player stands in one the characters it names walk to the
  lift's helper nodes.
- **Riders a little over the floor** (`aa96a4e`). A character rides a platform whose top is
  anywhere up to 8 units under its feet (**assumed** gap). `m1l1a`'s lift scene warps Chang and
  Munro to nodes 2 units over the lift floor with their AI off, so they don't fall and stay on
  only by being carried. The test probed exactly 2 units down, which lands on the floor's top
  face, and rounding as the lift moved in small steps decided whether they counted as standing:
  at a live window's frame rate they were sometimes left floating at the top (not in the slower
  capture runs, so it first looked unreproducible). The scene's camera follows them down since
  `2fc2c6c` made the [stand-in for the player](player-stand-in.md) it watches.
- **Teammates step out of the way** (`bf08712`). A character close in front of the player steps
  aside, so teammates waiting on a lift's nodes don't block the way off it.

Before, only the player was carried: a character on a lift stayed in the air as it moved and
then sank toward its next path node; `m1l1c`'s start lift left without Chell and went 16 units
past its stop; `m1l2b`'s main lift (1856 units down) left Chell and Telsia in mid-air part way
down; `PLAYER_IN_CALL_VOLUME`, `GotoLiftPosition`, `IN_THE_WAY` and `MoveFromConeOfFire` did
nothing.

## How

1. **Who must be aboard.** `Ent::required` is the call volume's `requiredentity` key split into
   names (lower case, `$` dropped). A script's `requiredentity <name>` adds the name to the key
   (`Ent::require`) rather than replacing it, so the list is saved with the entity's keys.
2. **Waiting.** In `World::tick` a call volume fires only when the player is inside and every
   entity of every required name stands inside too (origin in the volume, no reach).
3. **Calling the passengers.** `World::call_volume_for(who)` is the call volume the player stands
   in that names `who`, or names no one. The state-machine condition `PLAYER_IN_CALL_VOLUME` is
   true while there is one; the behaviour `GotoLiftPosition` asks `Nav::lift_node` for the helper
   node that targets that volume with the lowest `priority`, skipping nodes another character
   holds, holds it for this character and walks there.
4. **Riding.** When anything moved in `World::tick`, `World::carry_riders` takes the solid,
   shown, script-moved entities with a collider that moved this tick, and moves every character
   (an actor rig, not removed, not bound, not on a scripted move of its own) by
   `World::carried`: the same test of the entity's real collision shape, at the centre of the feet
   and four points round them, that carries the player. Since `aa96a4e` it counts as standing
   on the platform when the test finds the platform, where it was before the move, at any whole
   depth from 1 to `RIDE_GAP` (8) units under the feet (before: exactly 2), or finds that it has
   risen into the feet since. `World::carried` is the player's test too, so the gap applies to
   the player as well.
5. **Footing.** The game loop calls `apply_collision` when `World::collision_dirty` is set
   before `acting::tick`, so characters walking on the lift test their footing against where it
   is now.
6. **A second `moveto`.** `moveto` measures the move from `Ent::destination` (where a move under
   way ends) instead of where the entity stands mid-move.
7. **Out of the way.** `IN_THE_WAY` is true for a character within 96 units of the player and
   within 60 degrees either side of where the player faces (both **assumed**).
   `MoveFromConeOfFire` walks it 96 units to whichever is clear (by `Nav::clear`) of: its side of
   the player's line, the other side, the two diagonals ahead, straight ahead (a corridor); it
   fails if none is.

```mermaid
flowchart TD
    P["player in a call volume"] --> CV["World::call_volume_for(character)"]
    CV --> C1["PLAYER_IN_CALL_VOLUME true"]
    C1 --> GL["GotoLiftPosition → Nav::lift_node<br/>(by priority, one character a node)"]
    GL --> W["character walks to its node"]
    W --> G{"everyone in Ent::required<br/>inside the volume?"}
    G -->|no| W
    G -->|yes| F["call volume fires → lift's thread → moveto"]
    F --> M["World::tick moves the lift<br/>(from Ent::destination on a repeat)"]
    M --> CR["carry_riders: World::carried per character"]
    CR --> AC["apply_collision before acting::tick"]
    AC --> AT["characters walk on the lift where it is now"]
    AT --> IW["IN_THE_WAY → MoveFromConeOfFire:<br/>step aside for the player"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `Ent::required`, `Ent::require`, `Ent::is_call_volume`, `World::call_volume_for`, `World::carry_riders`, `World::carried`, `RIDE_GAP` (8, assumed, since `aa96a4e`); the call-volume test in `World::tick`; `requiredentity` (`commands/triggers.rs`) and `moveto` (`commands/movement.rs`); the dump's `needs` and character position lines in `World::report` |
| `src/arena/actors/nav.rs` | `Node::priority`, `Nav::lift_node` |
| `src/arena/script/brain.rs` | `PLAYER_IN_CALL_VOLUME`, `IN_THE_WAY`, `Context::in_the_way`; `gotoliftposition`, `movefromconeoffire` behaviours |
| `src/arena/viewer/step.rs`, `src/arena/viewer/level.rs` | `apply_collision` before `acting::tick` in `run` |

## Why

- **The same test as the player.** Lifts are often cages taller than their floor; the real-shape
  test that fixed the player in 0.8.6 works for characters unchanged.
- **Measure from the goal.** Call volumes in mission 1 fire about every half second while the
  player stands in them, telling the lift again where to go. Measured from mid-move, each repeat
  added part of the move again (`m1l1c`'s start lift ended 16 units low). From the move's end, a
  repeat goes nowhere further.
- **Collision before characters.** Rebuilding it after their step left a frame's lag; on a fast
  lift the footing test started inside the old lift's position and gave up.
- **Names add, not replace.** Scripts that call `requiredentity` more than once (`m1l1c`, `m1l2b`,
  `m1l2c`, `m3l1a`, `m5l2a`) are read as adding names: `m5l2a`'s script comment says every actor
  must be in the volume, and `m1l1c`'s end lift then needs both Chell and Telsia. This reading is
  **inferred**.
- **Lowest priority first.** Helper nodes carry a `priority`; taking the lowest free one, one
  character a node, spreads the team over the lift. The order is **inferred**.
- **Stepping aside.** At the top of `m1l1c`'s end lift Chell and Telsia stand on its nodes, in
  the player's way west; with `IN_THE_WAY` always false they never moved (the player took 6 s
  to get past, 1.4 s after). The distance and cone are **assumed**.

## How to test

| Test | Expect |
|---|---|
| `cargo test --release a_character_standing_on_a_lift_rides_it` | Passes (`src/arena/script/acting/moving_tests.rs`) |
| `cargo test --release a_second_moveto_on_the_way_does_not_overshoot` | Passes (`src/arena/script/commands/movement.rs`) |
| `cargo test --release a_call_volume_waits_for_everyone_it_names` | Passes (`src/arena/script/commands/movement.rs`) |
| `cargo test --release lift_nodes_go_by_priority_one_character_each` | Passes (`src/arena/actors/nav.rs`) |
| `cargo test --release a_character_in_the_players_way_steps_aside` | Passes (`src/arena/script/acting/pushing.rs`) |
| `cargo test --release a_character_placed_a_little_over_a_lift_rides_it_in_small_steps` | Passes (`src/arena/script/acting/moving_tests.rs`, since `aa96a4e`): a rider with its AI off, 2 units over a lift coming down in short moves at uneven frame times, stays 2 units over it |
| `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1c-borg_sphere.drive arenavm --data <discs> --map m1l1c-borg_sphere --frames 200000` | Chell walks to her node and rides the start lift down (it stops at z -194); Chell and Telsia gather on the end lift's nodes (about 20 s) and step aside at the top |
| The same with `m1l2b-borg_sphere` (arriving from `m1l2a`) and `report` steps | Chell and Telsia ride the main lift from z 314 to -1540 with the player |
| F8 dump, or the drive's `report 30` | A call volume's `, needs <names>`; each character's position and mesh height |

`3947729`, `c8c725d`, `be65fb2` and `bf08712` were each checked with their unit tests (none for
`c8c725d`), the drive routes above and the gate. `3947729` also checked heights: Chell's feet
within 2 units of the player's floor, her mesh 91 units tall and Tuvok's 97, against the
player's eye then assumed at 88; since `2fc2c6c` the eye is 85, the game DLL's default view
height. `aa96a4e` names its unit test only; the lift scene fix is recorded in `KNOWN_ISSUES.md`.
