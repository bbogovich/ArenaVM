# Phase 5 — Scripts

Version 0.6.0, app `ArenaVM-ef2-0.6.0`. **Done for the world.**

## Delivers

A compiler and VM for `.scr`, threads, entity commands, triggers, level changes.

## Hand test

Level scripts run; cameras and cutscenes play.

## As built

| Item | Where |
|---|---|
| Compiler to bytecode | `src/arena/script/lang.rs` ([level scripts](../architecture/level-scripts.md)) |
| Cooperative thread VM | `src/arena/script/vm.rs` |
| The world scripts act on: entities, motion, triggers, camera, fades, dialogue | `src/arena/script/world.rs` |
| `--arena-script-check` and `ARENAVM_TRACE` | `src/arena/script/mod.rs` |
| After 0.8.6: `game.` variable scope (`ce446af`), looping target chains stopped (`53d498d`), `do … while` (`3801d26`) | `src/arena/script/world.rs`, `lang.rs` |
| After 0.8.8: puzzles read from the map's keys, failed is not solved, `puzzleobject_solved`/`_failed`/`_canceled` run their threads, `setsize`, `isplayeronground` (`425d449`); `getcvarfloat "skill"` (`33c204b`); `skipthread`, run by Esc or the drive's `skip` (`e212c35`) | `src/arena/script/world.rs`, `arsenal.rs` ([level scripts](../architecture/level-scripts.md#puzzles-and-the-scan)) |

Result: all 245 scripts compile (4 functions in one fail and do nothing), and 84 of 85 levels run
theirs. Scripts show and hide things, move them, fire triggers, stage camera scenes with
letterbox and fades, play dialogue and change level.
