# Who sets off a trigger, hurt volumes and tripwires

## What

| Piece | What happens | Since |
|---|---|---|
| Spawnflags | They turn over whom a trigger's class usually answers: 4 the player, 8 characters, 32 script objects told `touchtriggers`. Before, this was guessed, and doors opened by themselves and flames did no harm | `8f1d2c5` |
| Hurt volumes | `trigger_hurt` harms one body every `wait` (0.2 s) by `damage` (10) of `damagetype` (`crush`); the player first, softened by armour and skill (**assumed**) | `8f1d2c5` |
| Entry and exit | `trigger_EntryAndExit` starts `entrythread` as the player comes in and `exitthread` as they leave | `fd919be` |
| Tripwires | `m5l2b`'s arm by such a trigger and `traceattack` harms what is in the beam; `m10l2a`'s lasers ask `traceHitsEntity`; a map's `viewmode` shows them only in that tricorder view | `fd919be`, `de8c2a4` |
| Moving characters | A character sets off triggers only as it moves | `e51a524` |

16 (projectiles) isn't read, and `touchtriggers 0` doesn't stop a character. `ARENAVM_TRACE_FIRES`
prints each trigger and door as it goes off, and what set it off (`f0e9d43`).

## How

A script object with an origin brush touches a trigger where its brush is drawn, moved or not (issue #100): its box comes from
`World::box_at` (the model's bounds, which are about the entity's origin), as in `usables.rs` `bounds_of`; before, the origin was
added twice. Test `a_brush_with_an_origin_touches_triggers_where_it_is_drawn` (`world.rs`).

`World::answers_to` reads the flags as `gamex86.dll` `0x1031422c` does, with the constants
`PLAYERS`, `CHARACTERS` and `SCRIPT_OBJECTS`; `trigger_on` and `harmful_at` serve hurt volumes.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `answers_to`, `PLAYERS`, `CHARACTERS`, `SCRIPT_OBJECTS`, `trigger_on`, `harmful_at`, `World::tick` |
| `src/arena/script/fx.rs` | `traceattack` |

## Why

The class and its spawnflags are all the map says; how they combine is in the DLL.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_triggers_spawnflags_say_whom_it_answers_to`, `script_objects_set_off_their_triggers_once_told_to`, `a_hurt_trigger_harms_whoever_stands_in_it`, `an_entry_and_exit_trigger_starts_one_thread_each_way` (`world.rs`) | Pass |
| Unit tests `a_tripwire_sees_the_player_only_in_its_line_and_before_a_wall`, `a_character_sets_off_a_trigger_only_as_it_moves` (`src/arena/script/acting/minds_tests.rs`, `acting/moving_tests.rs`) | Pass |
