# Ladders

## What

Against a ladder, pushing forward climbs the way the player is looking: up when looking ahead or
up, down when looking well down. Letting go holds the player where they are, sideways as well as
up. Jump lets go and pushes the player back off the ladder.

## How

1. A ladder is a `trigger_ladder` volume. `World::on_ladder(feet, height)` is true when the body's
   centre is within 20 units of the volume across, and the body overlaps it in height.
2. Each frame the game loop sets `player.ladder`: `Some(±150)` (`LADDER_SPEED`) when pushing,
   `Some(0)` when not, `None` off a ladder. Looking down past about −20° (pitch −0.35 rad)
   reverses the direction.
3. Jumping while on a ladder lets go for 0.4 s and gives a push of 120 back and 80 up.
4. `Player::tick`: on a ladder in the air, horizontal speed is the wished speed (no drift);
   vertical speed is the climb speed; no gravity while held.
5. Ladder volumes don't fire like other triggers (`World::tick` skips `trigger_ladder`).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::on_ladder` |
| `src/arena/viewer.rs` | Ladder handling in `run`, `LADDER_SPEED`, `ladder_release` |
| `src/movement.rs` | `Player::ladder`, ladder branches in `Player::tick` |
| `src/arena/script/mod.rs` | `path_check` `climb` mode |

## Why

- **Ladders came from the tutorial hand test** (0.8.2), then holding on release (0.8.4): falling
  off a ladder when the key was released made climbs unplayable.
- **Movement stays in `movement.rs`.** The player body only learns a climb speed; deciding when
  the player is on a ladder belongs to the arena world, which knows the entities.
- **Climb speed 150 is a guess** (`ARENAVM.md` known gaps).

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_TRACE=volumes arenavm --data <discs> --arena-path-check "<map> x y z dx dy walk"` | Lists ladders, to pick a start |
| `arenavm --data <discs> --arena-path-check "<map> x y z dx dy climb 3"` | "let go of the ladder at Z; two seconds later at Z" with the same height: held |
| Unit test `a_ladder_is_found_only_when_the_body_is_against_it` (in `src/arena/script/acting.rs`) | Within reach yes; too far off or above the top no |
