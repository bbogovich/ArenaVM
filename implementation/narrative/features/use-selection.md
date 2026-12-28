# Use selection

## What

The Use key works the way a player expects: use triggers in walls and consoles answer from arm's
length, and when several things nearby answer Use (characters, consoles), only the one the player
faces responds, so a crowd doesn't all start talking at once.

## How

In `World::tick`, when Use is pressed:

1. **Use triggers** (`trigger_use`, `trigger_useonce`) fire when the body is within 64 units of
   the volume across and overlaps it in height (other triggers: the body's half width). The whole body counts,
   feet to head.
2. **Entities with a use thread** (`on_use`) and no trigger volume, within 128 units of the body's
   centre: the eye is at the profile's eye height; a character's aim point is raised 48 units to
   its middle. The one with the largest `dot(toward, facing)` above 0.6 (within about 53° of the
   view) starts its use thread.
3. **Puzzles** (`puzzle_object` within 128 units, told their item) start on Use and are solved by
   holding Use for their `puzzleobject_timetouse` (default 3 s); `tick_puzzle` runs their
   item-used, canceled and solved threads, from the map's keys or the script's commands alike.
   Since `425d449` the tricorder's scan solves them too
   ([puzzles and tricorder scanning](puzzles-scanning.md)).
4. **Doors** within 96 units open on Use unless locked, but only those nothing else is meant to
   open ([doors](doors.md), since `ecc82b8`).

**Keyed things** (issue #12). The script command `key` names an item, and using the thing then
does not start its use thread: without the item the screen says "You need the ..."; holding it (a
weapon of that name or kind) says "You need to use the ..." and takes it out, once a second at most
(`World::use_keyed`, `src/arena/script/keys.rs`; the original's `0x102e4480`). The one use is m7l1a's
viewmode door. Level messages (`centerprint`, and these) are drawn centred, a third of the way down
(placement assumed); before, they were kept but never drawn.

Since `f97ebcf` only the switch faced is pressed, since `f0e9d43` Use also reaches along the view
as the original's `Player::DoUse` does, and since `b143f54` a hidden thing that is still solid
answers ([player body and Use](player-body.md)). Since `d3a2029` using a character makes it talk
([talking characters](talk.md)). Terminals are
   [dispensers](dispensers.md).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::tick` (trigger volumes and use selection), `World::tick_puzzle`, `World::puzzle_progress` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/player.rs` | `using` / `holding` from the `+use` binding, `ARENAVM_USE` or `ARENAVM_DRIVE`; doors |

## Why

- **Arm's length** (0.8.4): use triggers sit inside walls and consoles, so the body never enters
  them.
- **Only what the player faces** (0.8.5): in crew areas several characters within reach all
  started their conversations at once.
- **Puzzles.** The tricorder minigames run on their own screens since `74d477e`; holding Use or
  the scan solves the others, and all of them when that setting is off.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_use_trigger_needs_the_use_key_and_nottriggerable_stops_everything`, `a_trigger_notices_the_whole_body_not_just_its_middle` (`src/arena/script/acting/moving_tests.rs`) | Pass |
| `arenavm --data <discs> --arena-visit-check <map>` | Presses Use every 2 s at each trigger and holds puzzles |
| `ARENAVM_TELEPORT=… ARENAVM_USE=2 arenavm --data <discs> --map <map> --frames 600` | The facing entity's thread starts (watch the overlay or dump) |

Unit test `of_two_switches_in_reach_only_the_one_faced_is_pressed` (`world.rs`) covers the switch
choice.
