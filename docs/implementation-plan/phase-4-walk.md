# Phase 4 — Walk

Version 0.5.0 (fixes 0.5.1, 0.5.2), app `ArenaVM-ef2-0.5.0`. **Done, with gaps.**

## Delivers

A first-person player with collision, doors and movers from map entities, sound and music.

## Hand test

Walk the Enterprise; doors open; ambient sound plays.

## As built

| Item | Where |
|---|---|
| Player body with the EF2 profile; collision against brushes, patches, terrain | `src/movement.rs`, `src/collision.rs` ([collision and movement](../architecture/collision-movement.md)) |
| Doors from map keys; opening on approach (`spawnflags` 64, inferred) | `src/arena/movers.rs` ([game loop](../architecture/game-loop.md#doors)) |
| In 0.9.3: doors that wait for a script to close them (`spawnflags` 32, inferred), brushes' `notsolid` and `hide` keys (`4fb4bb2`); a door's leaves opened together (`7eb72a5`); a level's `physicsvar` gravity for the player (`ee84af6`). In 0.9.4: a brush a script turned collides turned (`38f7dc8`) | `src/arena/movers.rs`, `src/arena/script/world.rs`, `src/movement.rs` ([doors](../features/doors.md), [level gravity](../features/gravity.md), [scripted turns](../features/scripted-turns.md)) |
| Music from the level script's soundtrack; ambient sound | `src/audio.rs` ([audio](../architecture/audio.md)) |
| `--arena-walk-check` | `src/arena/viewer.rs` |

Result: a player stands and walks on 83 of 85 maps; terrain draws and collides; doors the scripts
don't own open on approach; music and ambient sound load. Known: `m8l1a-drull_ruins2` has no room
at its start; `m6-deck16_engineering` leaves the player in the air after a short walk.
