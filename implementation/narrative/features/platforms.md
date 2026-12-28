# Platforms that tip, sink and carry

## What

| Piece | What happens | Since |
|---|---|---|
| Riding | A rider comes down onto a rising or falling platform instead of hovering, and a wall holds or slides them while the platform goes on | `6f281c8` |
| Tipping and sinking | `func_fulcrum` tips towards whoever stands on it and rights itself; `func_sinkobject` sinks faster the longer it is stood on. The player is carried round, their run turning with it; going down, the platform doesn't push them into rock beside it. Both stood still before | `5148303` |
| Blown off | A character blown off the ground by a push trigger keeps its speed past the trigger | `715578e` |

## How

`platforms.rs` moves both kinds by the DLL's rules (`0x1030d888`, `0x1030dc9c`, `0x1030ec60`,
`0x1030ef40`, `0x1030f1a4`). The player's footing is carried by `Collider::carried_by`.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/platforms.rs` | `advance`, `tipped_under`, `stand` |
| `src/collision.rs` | `carried_by`, `held_at` |

## Why

Recorded routes of `m9l1b` and `m11l2a` crossed platforms that never moved.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_fulcrum_tips_towards_the_player_and_rights_itself`, `one_carried_by_a_tipping_platform_is_clear_of_it_and_turns_with_it`, `a_fulcrum_stops_at_its_limit_and_flags_hold_an_axis`, `a_sinking_platform_carries_the_player_down_and_flag_four_leaves_it_there` (`platforms.rs`) | Pass |
| Unit tests `what_carries_the_player_down_into_rock_leaves_them_on_it`, `what_carries_the_player_into_a_wall_leaves_them_at_it` (`collision.rs`), `a_character_blown_off_a_ledge_flies_on` (`src/arena/script/acting/moving_tests.rs`) | Pass |

Lifts are on [lifts and riders](lifts.md).
