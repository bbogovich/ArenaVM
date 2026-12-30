# Push triggers and breakable brushes

## What

Since `5e4bff7` push triggers (`trigger_push`, `trigger_pushany`) push the player and characters
alike, and breakable brushes (`func_explodeobject`, `func_explodingwall`) break when fired. Before,
both did nothing. The case that needed them is `m4l1a-attrexian_station`'s shuttle bay: two
lurkers wait in cubbies whose floors are pushers that throw them at a grate; the grate is broken
by a thin trigger the thrown lurker crosses, and the lurker lands in the bay. With neither working
the lurkers stayed in their cubbies (an open question at 0.9.4, now resolved).

- **Throw.** A push trigger with a `target` and no `speed` throws whoever stands in it in an arc
  that tops out at the target, as Quake 3's jump pads do. With a `speed`, or a target no higher
  than the body, it throws straight at the target at that speed.
- **Blow.** One without a target blows whoever is in it the way its `angles` (or `angle`) face, at
  its `speed`, added to how the player walks, so walking still steers.
- **Speed.** 1000 units a second when the map gives none (**assumed**). Since `8f1d2c5` the
  triggers' spawnflags say whom they push ([triggers](triggers.md)): 4 spares the player. Before,
  everything was pushed. 16 (projectiles) isn't read.
- **Thrown characters** fly under the usual gravity until they land, or drop from a wall they hit;
  since `715578e` those blown off the ground keep their speed past the trigger.
- **The whole body** of a character is what a push trigger feels, not its middle (`7bdbadc`).
- **Breakable brushes** break when fired, or when shot past their `health`: they go, stop being
  solid, and their `doexplosion` effect plays inside the box they fill, wherever the brush then stands (R-EF2-011, #95;
  before, one with an `origin` burst at twice its distance from the level's zero point). In Elite Force II a brush also throws the pieces its map lists (R-EF2-011, #102): the models of
  `debrismodel`, plus metal or rock pieces by its `spawnflags`, `amount` of each (2), from within its box and harder the higher
  `severity` is (`gamex86.dll` `0x101fa9ac`, `0x101fa728`). A piece lies 8 s, fades over 1 s, falls at 800 and bounces at 0.4 of its
  speed (**assumed**).
- **Going off again** (#110). A `func_explodeobject` goes off every `wait` seconds (0.25) until `duration` (1) is over, each time from another
  place in its box, with effect, pieces and `dmg` (120 unless the map says; most say 0). Whoever set it off is answerable, through the trigger that fired it,
  and takes half. Whoever rides `m4l1a`'s cart on into the door dies in the blast of `bodyBlow` (200). One brush, in `m11l3a`, also shakes the view. One without spawnflag 4 isn't there until it breaks, unless it has `health`.
- **Exploding walls** (#110). A `func_explodingwall` (`secret3`; the 13 of `m1l2c` burst and are taken away by the script at once) comes off when fired or hit for 60 at once, flies and turns, hurts what it
  touches and explodes on the level. What no map uses is listed with R-EF2-011.
- **Characters set off touch triggers with their whole body** (15 units round their origin; the player uses 22 since `f0e9d43`; as
  the player), so a character flying through a thin trigger in a frame or two isn't missed.

Only the script world acts on a level's push triggers. The collision world also builds pads from
`trigger_push` entities, for Alice, whose maps store brush models about their origin; a level run by
the script world takes them out as it is loaded (issue #64). Before, each `trigger_push` acted twice:
with an `origin` (all 12 in Elite Force II) the second pad stood at twice the origin, away from the
level, and without one (the first Elite Force's four, on `forge3` and `shipwrecked`) it stood on the
trigger itself and replaced the throw with one computed from the world's origin.

A player in a vehicle isn't pushed. Whether `m4l1a`'s decompression pushers (x -1344 to -912, up
to 3000 units a second, blowing toward the breach) push the player in the original isn't known;
the drive keeps east of them.

## How

1. **What a trigger does.** `World::push_at(at, height)` finds the first live, triggerable
   `trigger_push` or `trigger_pushany` whose volume (moved with its entity) holds a body with its
   feet at `at` and that height, and returns a `Push`: `Throw(velocity)` toward the target, or
   `Blow(velocity)` along its angles. The arc's time is `sqrt(rise / (0.5 g))`, using the level's
   gravity when it has one.
2. **The player.** In `run` (`Game::move_player`, `src/arena/viewer/player.rs`), each frame, a throw replaces the player's
   velocity (through `Player::knockback`); a blow adds whatever the player's velocity lacks along
   it.
3. **Characters.** `pushed_by_triggers` (`src/arena/script/acting/pushing.rs`), from `tick_all`, moves
   each live, shown, unbound character that no script is moving: a blow slides it by a box sweep;
   a throw sets `Actor::thrown`, and the character then flies by sweeps under gravity until it
   meets a floor (normal z above 0.7) or, hitting a wall, falls from there. `thrown` isn't saved.
4. **Breaking.** `World::fire` on a brush whose `breaks_when_fired` is true calls
   `World::break_apart`: it asks the game what the brush does (`Rules::breaks`, a `Breaks`), removes the entity unless it
   flies, rebuilds collision and queues a firing over the box of `World::bounds_of` (a brush's bounds are in the level's own
   coordinates, not about its origin). `breaking::tick` plays each firing as it falls due and moves what flies. A shot that takes a
   breakable brush's health fires it the same way. Firings and flights aren't saved: the brush is gone in the save.
5. **Characters' touch.** `World::tick` tests touch triggers that answer to characters
   against each walker's origin within 15 units (the player's half width is now 22).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `Push`, `World::push_at`; `Ent::breaks_when_fired`; characters' 15-unit touch in `World::tick`; test `push_triggers_throw_toward_their_target_or_blow_along_their_angles` |
| `src/arena/script/acting/pushing.rs`, `acting.rs` | `pushed_by_triggers` (from `tick_all`); a shot past a breakable brush's health fires it |
| `src/arena/actors/mod.rs` | `Actor::thrown` (not saved) |
| `src/arena/viewer/player.rs` | `run`: the push applied to the player, none in a vehicle |
| `src/arena/script/breaking.rs`, `src/games/ef2/breaks.rs` | `Breaks`, `Flight`, `World::break_apart`, `tick`; `breaks`, reached by `Rules::breaks`, with their tests |
| `src/arena/script/fx/debris.rs`, `src/games/ef2/debris.rs` | `Debris`, `throw`, `tick`; `thrown`, called by `breaks`; tests `pieces_start_in_the_box_and_go_in_time`, `a_brush_throws_what_its_map_lists` |
| `src/arena/script/pushes.rs`, `src/arena/viewer/level.rs` | `take_push_triggers`, run as a level is loaded; test `a_push_trigger_with_an_origin_acts_once_where_it_is_drawn` |

## Why

- **Read from `m4l1a`.** The cubbies hold a lurker on a pusher aimed at its grate, a thin trigger
  just inside the grate, and a `func_explodeobject` grate. Nothing else would bring the lurkers
  out, so the pushers must throw characters and the grate must break when its trigger fires it.
- **Quake 3's arc.** A target with no speed is how Quake 3's jump pads are set up; topping out at
  the target is their rule, and the cubbies' targets sit where the lurker should land.
- **The whole body for characters.** A thrown character covers the thin trigger in a frame or
  two; testing only its origin let it fly through untouched.
- **Speed not read from the data.** No text says what speed a pusher without one has; 1000 is
  ArenaVM's choice.

## How to test

| Test | Expect |
|---|---|
| Unit test `push_triggers_throw_toward_their_target_or_blow_along_their_angles` (`world.rs`) | Pass: a pad with a target throws to the top of an arc over it, nothing above the pad is pushed, and one with `angles` and `speed` blows at that speed |
| `m4l1a-attrexian_station` in the real loop from the bay save | The cubby lurker is thrown out, its grate breaks with its effect, and it lands in the bay (at `5e4bff7`) |
| `scripts/drives/ef2/m4l1a-attrexian_station.drive` | The bay fight, the decompression (the drive keeps east of the pushers) and the rest of the level to the lift into `m4l1b` (at `35fee47`) |
| `scripts/check.sh` | Passes (`5e4bff7`) |

Known gaps: the default speed is assumed; a `func_explodeobject` with no health and shown blocks the way here, though it probably doesn't in the original; its `delay` key (two maps) isn't read; what a flying wall touches isn't pushed; a character's throw isn't saved. See [character clips and
bodies](character-clips.md), [level scripts](../architecture/level-scripts.md#push-triggers-and-breakable-brushes)
and [deviations](../deviations/index.md).
