# Character clips and bodies

## What

Who a clip brush stops, and what holds the player when bodies overlap, changed in four commits
found while driving `m4l1a-attrexian_station` and hand-testing `m1l1a-borg_sphere`:

- **Player clips and monster clips** (`5e4bff7`). Player clips (`common/clip`) stop the player
  only and monster clips (`common/monsterclip`) stop characters only; `moveclip` and `clipall`
  stop both. Before, characters used the player's collision: player clips stopped them (the
  `m4l1a` cubby openings held the lurkers in) and monster clips didn't. Alice keeps its own rules.
- **Player-clip inline models** (`9c18211`). A brush model made only of player clip, such as
  `m1l1a`'s Borg forcefield `forcefield_blue1` (a `script_object` of `common/clip`), stops the
  player and lets characters through, as the world's own player clips do. Before, a drone whose
  patrol crossed it walked into it for 2 s, gave up and tried again.
- **The player inside a character** (`cb55b46`, `31d1730`). A character standing inside the
  player's body (one a script walks to where the player stands, as `m4l1a`'s weapon dude does in
  the decompression hallway) doesn't hold the player fast. Since `31d1730` the player can walk
  only away from it, not further in: the first fix let any move through, and in `m1l1a` the drive
  walked into Chang and ended up standing on his head.
- **Tilted floors** (`5e4bff7`). The player now and then stopped dead on `m4l1a`'s slightly
  tilted catwalk grate: a move along a face the body rests on, which rounding brought a hair
  closer to the face while staying outside it, was clipped at fraction 0 with a floor normal. Such
  a move now misses the face. In the drive, 8 of 8 runs passed the first falling grate after the
  fix; about 1 in 3 had stalled before.

Since `636c87b` a scripted `moveclip` brush no longer counts as a player clip, so characters stand
on it; shots and curves are on [what stops a body or a shot](solidity.md).

## How

1. **Two masks.** `collision::World` keeps, for each hull, what stopped it (`blocks`: solid,
   `PLAYER_CLIP` 0x10000, `MONSTER_CLIP` 0x20000). Except for Alice, the world is built with
   monster clips kept as well as the player's mask. `passes` holds the clip bit that doesn't stop
   the body moving now: monster clip for the player (the default), player clip while characters
   move. A hull stops a sweep only when its bits less `passes` are non-zero.
2. **Characters' turn.** `tick_all` (`src/arena/script/acting.rs`) calls
   `Solid::for_characters(true)` before moving characters and `for_characters(false)` after, so
   characters' walks, falls and throws use their own rules. The shot and sight masks are
   unchanged ([collision and movement](../architecture/collision-movement.md#shots-and-clip-brushes)).
3. **Inline models.** `Collider::model` marks a brush model `player_clip_only` when every brush it
   keeps is player clip and nothing else; the world's sweeps against moving colliders skip such
   colliders while `for_characters` is on.
4. **Bodies the player is inside.** In `sweep_geometry`, a character's body collider whose trace
   starts solid is skipped when the move's end is no nearer the body's middle (in the floor plane)
   than its start; a move closer in is stopped as before.
5. **The tilted face.** In the hull clip, a start exactly on a face is let through when the move
   stays outside it and approaches it by less than 0.001 (rounding), as well as when it moves
   along or away from it.

## Where

| File | Symbols |
|---|---|
| `src/collision.rs` | `PLAYER_CLIP`, `MONSTER_CLIP`; `World::blocks`, `World::passes`, `World::for_characters`; `Collider::player_clip_only`; the body skip in `World::sweep_geometry`; the rounding rule in the hull clip; tests `player_clips_stop_the_player_and_monster_clips_stop_characters`, `a_move_along_a_face_rounding_brings_closer_is_not_stopped`, `a_player_clip_model_stops_the_player_and_lets_characters_through` |
| `src/collision/model_shape.rs` | `player_clip_only: false` for model shapes |
| `src/arena/script/acting.rs` | `tick_all`: `for_characters` around the characters' moves |

## Why

- **The Quake 3 family's split.** Player clips and monster clips exist so that each keeps one
  kind of mover out (**inferred** for EF2, whose masks are in its code). `m4l1a`'s cubby openings
  carry a player clip, and the lurkers behind them must come out for the bay fight, so the clip
  can only be meant to stop the player. Alice's own rules predate this and are kept.
- **A forcefield is a clip.** `forcefield_blue1` is drawn as a forcefield but built of player
  clip only; the world's player clips already let characters through, so a brush model of them
  should too.
- **Away, not in.** A character a script sends to the player's spot leaves the two bodies
  overlapping; neither can then move if overlap holds the player. Letting every move through let
  the player walk onto a character's head, so only moves that increase the distance pass.
- **Rounding, not geometry.** The stall came from a hair's approach in floating point, not a real
  obstacle; the 0.001 allowance only applies to a start already on the face.

## How to test

| Test | Expect |
|---|---|
| Unit tests in `src/collision.rs` (the three above) | Pass |
| `m4l1a-attrexian_station` from the bay save | The cubby lurker comes out through the player clip; the drive crosses both falling grates without stopping dead |
| `m4l1a` from the escort save (the decompression) | The weapon dude runs into the player and the player still reaches the stop panel (at `31d1730`) |
| `scripts/drives/ef2/m1l1a-borg_sphere.drive` | The drive no longer climbs Chang (at `31d1730`); the route still stops at the lift, see [drive routes](drive-routes.md) |
| `m1l1a` with `ARENAVM_TRACE_ACTORS` | `borg_1_22` walks its loop through `forcefield_blue1` (to x 783) |
| `scripts/check.sh` | Passes at `5e4bff7` and `31d1730` (recorded in their messages); `cb55b46` and `9c18211` record unit tests and real-loop checks |

See [AI movement](ai-movement.md), [push triggers and breakable brushes](push-triggers.md) and
[deviations](../deviations/index.md).
