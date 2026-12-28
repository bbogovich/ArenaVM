# Per-game profiles

## What

The engine knows which game the player's data is and applies that game's body size, speeds,
crouch and falling damage. A profile holds only what differs between games as an engine sees
them, never levels, story or characters.

Since `bb6d158` each game's code is in its own folder: `src/games/alice/` and `src/games/ef2/`,
with `src/games/mod.rs` choosing. Elite Force II's own rules (its profile, step heights, default
controls, the Borg's adaptive armour and the file names its data doesn't give) are in
`src/games/ef2/` (`4ea464e`); `src/arena/` names no level or character. The profile also gained
`half_width`, `round_body`, `crouched_eye`, `grabs_ledges`, `one_sided` and more
([player body](player-body.md)).

## How

`games::detect` reads the first `maps/*.bsp` in the data and picks a profile from its magic:
`FAKK` → Alice, `EF2!` → Elite Force II, `IBSP` → Quake 3 family. `games::activate` stores it once
for the run; `games::active()` reads it anywhere and returns Alice's profile if none was set.
Shared modules read the profile instead of constants: `movement.rs` (speeds, crouch jump),
`collision.rs` (body height), the arena game loop (eye height, crouch, falling damage). See the
table of values on [game profiles](../architecture/game-profiles.md#the-profiles).

## Where

| File | Symbols |
|---|---|
| `src/games/mod.rs` | `GameId`, `Profile`, `ALICE`, `EF2`, `Q3`, `QUAKE3_LANDING`, `detect`, `activate`, `active` |
| `src/arena/mod.rs` | `command` calls `detect`, then `activate` for anything but Alice |
| `src/movement.rs` | `Player::tick` reads `run_speed`, `walk_speed`, `jump_speed`, `crouch_jump` |
| `src/collision.rs` | `World::from_bsp` starts `body_height` at `profile.body`; `crouched` |
| `src/arena/viewer.rs` | Crouch, eye, `hard_landing` |

## Why

- **One binary, data decides.** The player points at their discs; nothing else has to say which
  game it is. The map magic is unambiguous and cheap to read.
- **Alice untouched.** `active()` defaults to Alice and Alice's values equal Looking Glass's old
  constants, so the inherited code behaves exactly as before without knowing profiles exist.
- **Engine, not game.** The plan's ground rule: a profile holds engine differences only.
- **Values with their source.** EF2's speeds and jump are from the game's `game.cfg`; its body
  heights (since `b143f54` 96 standing and 49 crouched, from the game; before, 92 and 54 were
  assumed) and falling damage are **assumed** and marked so in the
  code and in `ARENAVM.md`. Its eye is 85 since `2fc2c6c`: the default of the game DLL's
  `sv_defaultviewheight` (`gamex86.dll` `0x10539a14`, read statically; 88 was assumed before).

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --arena-check` | Runs on the arena path (EF2 detected); `85 maps, 0 failed` |
| `arenavm --data <alice base> --validate-all` | Runs on the Alice path; last line `PASS:` |
| `arenavm --data <discs> --arena-path-check "<map> x y z 1 0 jump 64"` | Jump height and distance from EF2's values |
| Unit tests in `src/movement.rs` | `walking_and_running_jumps_use_normal_height_without_self_damage`, `brisk_walking_speed_and_running_are_stable` (Alice values) |
