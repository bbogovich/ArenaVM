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
   Since `425d449` a forward push is the forward keys, the stick and the drive's walk direction
   along the view (`ARENAVM_DRIVE`, [drive routes](drive-routes.md)), so a driven player climbs.
3. Jumping while on a ladder lets go for 0.4 s and gives a push of 120 back and 80 up.
4. `Player::tick`: on a ladder in the air, horizontal speed is the wished speed (no drift);
   vertical speed is the climb speed; no gravity while held.
5. Since #45 a map's own brush can be a ladder too, where the game names the contents its ladders
   have (`Rules::ladder_contents` in `src/collision.rs`; the first Elite Force's `common/ladder` is
   0x80). Nothing about it is solid, so the map keeps its boxes apart (`World::ladders`), and
   the game loop asks for either kind. The first Elite Force has one climbed only while the middle of
   the body is in its volume (`Rules::ladders_by_middle`, efgamex86.dll `0x20013100`), so a player can crawl off its side (#98). Everything from step 2 on is the same.
6. The wall behind a ladder may be curved, in many small faces. `slide` turns the climber's move along each face it
   meets, also one that nearly agrees with the last, so no push holds them there (R-EF2-009,
   [near-repeats](../architecture/collision-movement.md#two-faces-that-nearly-agree)).
7. Ladder volumes don't fire like other triggers (`World::tick` skips `trigger_ladder`).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::on_ladder` |
| `src/collision.rs` | `Rules::ladder_contents`, `at_ladder`, `World::on_ladder` for a map's own brushes |
| `src/arena/viewer/player.rs` | Ladder handling in `run`, `LADDER_SPEED`, `ladder_release` |
| `src/movement.rs` | `Player::ladder`, ladder branches in `Player::tick`; `slide` |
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
| Unit test `a_ladder_is_found_only_when_the_body_is_against_it` (in `src/arena/script/acting/moving_tests.rs`) | Within reach yes; too far off or above the top no |
| Unit test `a_maps_ladder_brush_is_climbed_only_in_a_game_that_names_its_contents` (in `src/collision.rs`) | A brush with those contents is climbed in that game and in no other |
| Unit test `beside_a_ladder_is_on_it_only_where_the_game_says_so` (in `src/collision.rs`) | Beside the volume: on it in one game, off it in the first Elite Force |
| Unit test `a_climber_isnt_held_where_two_faces_nearly_agree` (in `src/movement/ladder_tests.rs`) | Down past a curved wall from every height and at every frame rate tried |
| `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training1.drive arenavm --data <discs> --map ent-training1 --frames 200000` | Both ladders climbed by `climb` steps in the real loop |
