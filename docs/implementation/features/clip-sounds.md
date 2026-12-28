# Clip sounds and the tricorder's scan

## What

Since `6eead51` (merged in `e7d5ef8`) the tricorder sounds as it should, which needed three
changes to how clips play their sounds and one to puzzles:

- **A clip's `loopsound` loops while its clip plays.** It keeps its sound going at the entity
  until the clip is left or ends; before, it played once (the whole 12 s scan hum, still sounding
  after fire was let go). It isn't saved: the clip starts it again. A loopsound in a projectile's
  or explosion's clip still plays once.
- **A clip that hands on to itself goes round without being left.** The tricorder's `fire_idle`
  ends with `last anim fire_idle`; that restarted the clip each 3 s cycle, firing its `exit` stop
  sound and a fresh scan hum every time. Now it loops, so its `exit` waits until it really is left:
  the hum while fire is held, then `tricord_stop`.
- **Frame events past a clip's end fire at its end** (**inferred**). The tricorder's ten-frame
  `raise` has its opening sound on frame 13, and its fire clip a fourth beep on frame 36; they now
  go off as the clip ends.
- **The puzzle's item comes out when Use works a puzzle** (**inferred**, not traced in the data).
  Holding Use on a puzzle solved it without the item it names ever coming out, so no tricorder
  clip ran and nothing was heard. Now the item named by `puzzleobject_itemtouse`, matched by the
  weapon's name or its `typeName` (the Voyager and STX tricorders and the Romulan datapad are all
  `Tricorder`, the one in hand preferred), is brought out and scans, with its clips and sounds,
  for as long as Use is held. A scan the player's own fire started stays theirs to hold.
- **`ARENAVM_TRACE_SOUND`** prints each loop as it starts (`loop`) and ends (`loop end`), clips'
  loops as well as scripts'.

So the tricorder now opens on `raise`, beeps on `fire`, hums through `fire_idle` while fire is held
and stops when it is let go, beeps its puzzle sounds on alternate fire and closes on `putaway`
(`WEAPONS.md`). A tap shorter than the first beep's frame (0.25 s Voyager, 0.5 s STX) is silent,
as the clip is cut when fire is let go. The STX's `pre_fire` clip (with `tri_puzz_begin`) isn't
played.

## How

1. **Clip loops.** `acting::clip_events::apply_event` puts a clip's `loopsound` in `World::clip_loops`
   (entity → path) and notes the clip on the actor; `end_clip_loop`, from `tick_all`, removes it
   once that clip is left or has ended. In `run` (`Game::loop_sounds`, `src/arena/viewer/events.rs`) each frame turns script
   loops (voice `1000 + entity`) and clip loops (`CLIP_LOOP_IDS + entity`, from 1,000,000) into
   `LoopCue`s, so one entity can have both. `fx::event_sound` resolves the event's file through
   the model's aliases; a projectile or explosion has nothing to keep a loop going and plays it
   once.
2. **Self-handing clips.** When a clip's `last anim` names itself, `Track::repeat`
   (`src/arena/actors/mod.rs`) keeps on with it round again rather than starting it afresh, so its
   `exit` events don't fire and its entry loop keeps going.
3. **Late frames.** A `Track` crossing its last frame fires events numbered past it in the same
   step.
4. **Puzzles worked with Use.** `arsenal::work_puzzle`, called from `run` each frame the game
   isn't paused, finds the item with `Arsenal::item_slot` (by name or `typeName`, the one in
   hand first), brings it out and holds its fire while Use works the puzzle.
5. **Trace.** `run` compares this frame's loop cues with the last frame's and prints `loop` and
   `loop end` lines under `ARENAVM_TRACE_SOUND`.

## Where

| File | Symbols |
|---|---|
| `src/arena/actors/mod.rs` | `Track::repeat`; late frame events; the actor's clip loop; tests `a_frame_past_the_end_goes_off_as_the_clip_ends`, `a_clip_that_hands_on_to_itself_keeps_going_round` |
| `src/arena/script/acting/clip_events.rs`, `acting.rs` | `apply_event` (`loopsound`, a clip handing on to itself), `end_clip_loop`, `tick_all` |
| `src/arena/script/world.rs` | `World::clip_loops` (not saved) |
| `src/arena/script/fx.rs` | `event_sound`; one-shot loopsounds for projectiles and explosions |
| `src/arena/script/arsenal.rs` | `Arsenal::item_slot`, `work_puzzle`, `PlayerWeapon::type_name` (`typeName`); test `a_puzzle_finds_its_item_by_kind_and_prefers_the_one_in_hand` |
| `src/arena/viewer/events.rs`, `src/arena/viewer/step.rs` | `run`: `work_puzzle`; clip loops as `LoopCue`s (`CLIP_LOOP_IDS`); the `loop` / `loop end` trace |

## Why

- **The data loops it.** The tricorder's TIKI gives its scan hum as a clip `loopsound` and its
  stop as the `exit` of `fire_idle`; both only make sense if the loop lasts while the clip does and
  a clip handing on to itself isn't left.
- **Frames past the end.** Events numbered beyond a clip's last frame are in the data (frame 13
  of ten); firing them at the end is the reading that makes them heard. **Inferred.**
- **The item out on Use.** A puzzle names the item to use on it; a player in the original holds
  that item's scan to it. Bringing it out for Use makes the same clips and sounds run. **Inferred**
  from the puzzles' item and the tricorder's scan clips.

## How to test

| Test | Expect |
|---|---|
| The three unit tests above | Pass |
| `ARENAVM_TRACE_SOUND=1`, holding the tricorder's fire for some seconds (`ARENAVM_FIRE` or a drive's `fire`) | One `loop` line for the scan hum, a `loop end` when fire is let go, the stop sound after it; no new hum each 3 s |
| A drive's `hold` on a puzzle (`ent-training3`, `m1l2a`'s yellow field panel) | The tricorder comes out and scans while Use is held; the puzzle is solved as before |
| `scripts/check.sh` | Should pass; `6eead51` records unit tests, not a gate run |

Known gaps: clip loops aren't saved (the clip starts them again); the STX's `pre_fire` isn't
played; the item coming out and late frame events are inferred. See [weapon sounds](weapon-sounds.md),
[puzzles and tricorder scanning](puzzles-scanning.md) and [audio](../architecture/audio.md).
