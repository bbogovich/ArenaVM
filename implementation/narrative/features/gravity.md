# Level gravity (`physicsvar`)

## What

Since `ee84af6` a level script's `$world.physicsvar("gravity", n)` sets the gravity the player
falls by. The USS Dallas (`m3l1a-forever`) sets it low (`physicsvar gravity 200`, per the level
note) until the gravity unit is repaired, and `m6-exterior` changes it on the hull. The value is
kept in saves and shown in the debug dump. Characters, shots and falling things keep their usual
fall, and every other physics variable is ignored.

Before, `physicsvar` was an unknown command, so the Dallas kept full gravity (800) and its
low-gravity jumps could not be made: the jump over the turbolift shaft is 200 units up and across.

Gravity paths, which pull the player, are a separate thing ([gravity paths](gravity-paths.md)).

## How

1. **The command.** `physicsvar` in `commands/level.rs` checks its
   first argument without regard to case; for `gravity` it stores the second in
   `World::gravity`. Any other variable name is accepted and does nothing.
2. **The player.** Each frame the game loop (`Game::move_player`, `src/arena/viewer/player.rs`) copies
   `World::gravity` to `Player::gravity` before the player moves. `Player` (`src/movement.rs`)
   falls by `gravity.unwrap_or(GRAVITY)`, so with none set nothing changes. The field is not
   serialised with the player (`#[serde(skip)]`); it comes from the world every frame.
3. **Saves.** `Save::gravity` holds the gravity a script set, if any; `capture` writes it and
   `apply` restores it, so a save made in low gravity loads in low gravity.
4. **Debug dump.** With a gravity set, the dump shows `gravity <n> (set by the level)`.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::gravity`; `physicsvar` in `commands/level.rs`; the dump line; `physicsvar` also in `LATER` (`commands/mod.rs`) (commands scripts expect to succeed) |
| `src/movement.rs` | `Player::gravity` (`#[serde(skip)]`); the fall uses it over `GRAVITY` |
| `src/arena/viewer/player.rs` | `run`: `player.gravity = level.world.gravity` each frame |
| `src/arena/script/savestate.rs` | `Save::gravity`; `capture`, `apply` |

## Why

- **The Dallas needs it.** `m3l1a`'s route crosses the turbolift shaft in one jump from the south
  room's floor to the north ledge at z 192, which full gravity can't reach. The `m3l1a` drive
  depends on it ([drive routes](drive-routes.md)).
- **The player only.** Only the player's fall was needed for the levels driven; characters,
  shots and falling things keep the fall they had, and the other physics variables have not
  been needed. Both are stated in `ARENAVM.md` as limits, not as the original's behaviour.

## How to test

| Test | Expect |
|---|---|
| Unit test `physicsvar_sets_the_players_gravity` (`commands/level.rs`) | Pass: `Gravity` 200 sets 200; `airaccelerate` leaves it alone |
| Unit test `a_script_gravity_scales_the_jump` (`movement.rs`) | Pass: at a quarter of `GRAVITY` the jump's apex is about 400 units above the floor, and the player lands |
| `ARENAVM_DRIVE=@scripts/drives/ef2/m3l1a-forever.drive` from `m3l1a`'s arrival save (`ARENAVM_LOAD`) | The drive jumps the shaft from the south room (z 0) to the north ledge (z 192) (at `ee84af6`) |
| F8 in `m3l1a-forever` before the gravity unit is repaired | The dump has `gravity 200 (set by the level)` |
| `scripts/check.sh` | Passes (`ee84af6`) |

Known gaps: characters, shots and falling things don't use the level's gravity; other physics
variables are ignored. See [collision and movement](../architecture/collision-movement.md) and
[saves](saves.md).
