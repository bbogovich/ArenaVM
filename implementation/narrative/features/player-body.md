# Elite Force II's player body and Use reach

## What

| Piece | Figure | Since |
|---|---|---|
| Height | 96 standing, 49 crouched, eye 85 and 43. Characters lower than a person use their own height | `b143f54` |
| Width | Round, 22 to every side, as the original's movement traces make it (a box of 15 before). Triggers, lifts, ladders and platforms use the same width. Characters move as boxes, as there. Alice keeps her own | `f0e9d43` |
| Steps | Up to 33 units, then 16.5 (Quake 3's 18 left the player stuck on stairs) | `7820b11` |
| Ledges | Only Alice grabs ledges | `22d6ca0` |
| Use | Reaches along the view as `Player::DoUse` does, presses only the switch faced, and reaches a hidden thing that is still solid | `f0e9d43`, `f97ebcf`, `b143f54` |
| Doors | Use opens only doors nothing else is to open ([doors](doors.md)) | `ecc82b8` |

The first Elite Force's player also steps up in the air, by the same heights, once no longer rising or while there is
ground within 18 units below: that is how a jump reaches a ledge a little higher than it carries
(`Profile::steps_in_air`, `steps_from_the_air` and `step_over` in `src/movement.rs`, read from efgamex86.dll `0x20014dc0`; #98).

These replace the assumed 92 and 54 and the half width of 15 used before.

## How

The figures are the profile in `src/games/ef2/mod.rs` (`PROFILE`, `STEPS`, `round_body`);
`movement.rs` steps up, `collision.rs` makes the round body (`player_body`), and
`World::switch_faced` picks the switch. A round body meets a curve's edge where it reaches it
([collision](../architecture/collision-movement.md#a-round-body-at-a-curves-edge), R-EF2-004).

## Where

| File | Symbols |
|---|---|
| `src/games/ef2/mod.rs` | `PROFILE`, `STEPS` |
| `src/games/mod.rs` | `Profile` (`half_width`, `round_body`, `steps`, `crouched_eye`, `grabs_ledges`) |
| `src/collision.rs` | `player_body`, `player_slice`, `Size` |
| `src/arena/script/world.rs` | `switch_faced`, `SWITCH_REACH`, `SWITCH_AROUND` |

## Why

The DLL and `EF2.exe` give the figures (`gamex86.dll` `0x10189600`, `0x10186000`, `0x101879d0`;
`EF2.exe` `0x4bb868`, read statically). With the old ones, `m7l1a`'s duct ramp couldn't be
climbed, and a square body this wide wouldn't fit the slanting doors of the Enterprise's bridge.

## How to test

| Test | Expect |
|---|---|
| Unit tests `elite_force_2_steps_up_33_units_and_no_more` (`games/ef2/mod.rs`), `a_round_body_fits_a_slanting_gap_a_square_one_does_not` (`collision.rs`) | Pass |
| Unit tests `a_round_body_walks_along_a_pipe_past_its_bend`, `a_round_body_meets_a_curves_corner_where_it_reaches_it`, `a_round_body_beside_a_curves_edge_is_in_front_of_it_or_behind` (`collision.rs`) | Pass |
| Unit tests `a_switch_in_line_with_the_view_answers_from_as_far_as_the_original_lets_it`, `of_two_switches_in_reach_only_the_one_faced_is_pressed`, `a_hidden_switch_works_while_it_is_solid` (`world.rs`) | Pass |
