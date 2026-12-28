# Characters left in the air

## What

Since `38f7dc8` a character left standing in the air with its AI on falls straight down to the
floor below it, at 600 units a second (**assumed**), and goes on from there. The case that needed
it is `m4l1a-attrexian_station`'s shuttle bay: lurkers launched by the scripts'
`globalFlyin_SpawnLaunch` are spawned where their flight path ends, in the air, and were left
hanging there, out of reach of the fight. They now come down and can be shot.

A character stays where it is when it has no floor below it (a void, a test's open space), is
bound to something, is walking, is being moved by a script, is hidden, is dead, or has its AI
off. Characters still don't fly: the flight itself is not played, only the landing.

Two of the bay's lurkers, spawned in cubbies behind grates at (-3200, 11456) and (-3968, 8576),
stayed in their wait state and never came out; that was not this feature. Since `5e4bff7` they
come out: the cubby floors are push triggers that throw them at their grates, which break
([push triggers and breakable brushes](push-triggers.md)).

Not everyone in the air falls. A character that hasn't moved keeps the footing it started with
(`a949bb9`; the tower snipers of `m11l1a` stand on brushes that aren't solid), characters that
can fly don't fall (`ace958a`), and one thrown or blown by a push trigger falls by gravity
alone (`715578e`).

## How

1. **Who falls.** In `think` (`src/arena/script/acting.rs`), after the character's walk and
   before its turn, a character falls when its AI is on and it has a state machine
   (`actor.ai`, `actor.brain`), it isn't walking (`actor.walk`), it isn't bound
   (`Ent::bound`), no script move is pending or under way (`World::moved_by_script`, new in
   `38f7dc8`), it isn't hidden, and its health is above 0.
2. **Only towards a floor.** A box the character's size (`BODY_CENTER`, `BODY_HALF`) is swept
   4096 units down; if it meets nothing, the character stays. If it meets something and the
   character has no footing within 2 units (`collision::World::actor_footing`), it is in the air.
3. **The fall.** The box is swept down by `FALL_SPEED × dt` (600 units a second) and the
   character's origin moved as far as the sweep allows, so it stops on the floor. A sweep that
   starts inside something leaves it where it is.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting.rs`, `acting/moving_tests.rs` | `FALL_SPEED` (600, assumed); the fall in `think`; test `a_character_left_in_the_air_falls_to_the_floor` |
| `src/arena/script/world.rs` | `World::moved_by_script` (a script move pending or under way) |
| `src/collision.rs` | `World::sweep`, `World::actor_footing` (imported as `Solid` in `acting.rs` and the files of `acting/`; unchanged) |

## Why

- **The scripts place flyers at their landing point.** The fly-in spawns the creature where the
  flight ends; that the original then brings it to the floor is **inferred** from the fight
  needing it there. Dropping it gets the fight the level expects without playing the flight.
- **Only with a floor below.** A character that is meant to hang (a void, a test fixture with no
  floor) or that a script is holding must not be pulled down, so the fall needs a floor in reach
  and nothing else in charge of the character.
- **A fixed speed.** The original's fall for characters is in its code, which is never read or
  run; 600 units a second is ArenaVM's choice and is marked assumed in the code.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_character_left_in_the_air_falls_to_the_floor` (`src/arena/script/acting/moving_tests.rs`) | Pass: a character 300 units above a floor ends within 1 unit of it after 1 s |
| `m4l1a-attrexian_station` in the real loop, arriving from `scripts/drives/ef2/ent-deck1-visit2.drive`, with `ARENAVM_AIM` | The bay lurkers come down to the floor and are shot (at `38f7dc8`); since `5e4bff7` the cubby lurkers come out too |
| `scripts/check.sh` | Passes (`38f7dc8`) |

Known gaps: the fall speed is assumed; the flight before the landing isn't played. The two cubby
lurkers in `m4l1a`'s bay, open at `38f7dc8`, come out since `5e4bff7` (resolved, see
[deviations](../deviations/index.md)).
See [actors](../architecture/actors.md) and [enemy combat](enemy-combat.md).
