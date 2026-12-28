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
| After 0.9.0: unset entity variables read the map's key (`uservar`), trigger volumes move with their entity, `vec_x` component reads (`75ee751`); script origins at their map angles, bound entities turning and colliding turned (`9b80be6`); a bound entity's own script move (`83d2152`); `waitforplayer` waits for the first frame (`4b6d8cc`); touch threads on scripted models (`ca64ba5`); `level_ai` (`2d3e1ae`) | `src/arena/script/world.rs`, `lang.rs`, `savestate.rs`, `src/collision.rs` ([level scripts](../architecture/level-scripts.md#bound-entities-and-turning-lift-cabs)) |
| After 0.9.1, in 0.9.2: the entity command `map` sets a level change's map (inferred); a level's setup notes the `game.` variables it reads, for levels kept across level changes (`c0ccc52`) | `src/arena/script/world.rs`, `src/arena/script/mod.rs` ([levels kept across level changes](../features/kept-levels.md)) |
| After 0.9.2, in 0.9.3: `physicsvar("gravity", n)` (`ee84af6`); brushes start as their `notsolid` and `hide` map keys say (`4fb4bb2`); firing one `func_door` opens the others of its name, `pushable` (`7eb72a5`); `useentity` and `lock`/`unlock` on a vehicle (`7f46d71`) | `src/arena/script/world.rs`, `arsenal.rs`, `acting.rs`, `vehicle.rs` ([level scripts](../architecture/level-scripts.md#arrival)) |
| After 0.9.3, in 0.9.4: a cinematic object restored from a save reads its `.cin` again (`9060cfa`); `rotateX`/`rotateZ` moves about the entity's own axes (`3e10cb3`); `getAngles` from 0 to 360 (`38f7dc8`) | `src/arena/script/world.rs`, `acting.rs`, `savestate.rs` ([scripted turns](../features/scripted-turns.md), [saves](../features/saves.md)) |
| After 0.9.4, in 0.9.5: `trigger_push`/`trigger_pushany` and `func_explodeobject`/`func_explodingwall` (`5e4bff7`); a bound entity's own move made on its parent, `suicide` (`ad05f01`); `hurt` and `kill` (`e99c0bd`); `globalwidgetcommand … mwc_setposition` (`5fd1a84`) | `src/arena/script/world.rs`, `acting.rs`, `src/arena/ui.rs` ([push triggers](../features/push-triggers.md), [scripted turns](../features/scripted-turns.md), [death threads](../features/death-threads.md), [moving menu widgets](../features/menu-widget-motion.md)) |
| After 0.9.5: `fakeplayer`/`removefakeplayer` and `model` on a character (`2fc2c6c`); `addrequireddamagemod` (`2fc2c6c`; its place before `ondamage` assumed); a statement that can't be compiled left out with the rest of its function kept, so `m7l1b`'s four functions compile (`2fc2c6c`; assumed recovery); named-flag commands from scripts (`eaeb098`); riders up to 8 units over a moving platform (`aa96a4e`, assumed); a player saved on a moving platform saved where it goes (`1863f06`) | `src/arena/script/lang.rs`, `world.rs`, `acting.rs`, `savestate.rs` ([the player's stand-in](../features/player-stand-in.md), [level scripts](../architecture/level-scripts.md#compiling), [saves](../features/saves.md)) |

Result: all 245 scripts compile (4 functions in one failed and did nothing until `2fc2c6c`; now four statements are left out instead), and 84 of 85 levels run
theirs. Scripts show and hide things, move them, fire triggers, stage camera scenes with
letterbox and fades, play dialogue and change level.
