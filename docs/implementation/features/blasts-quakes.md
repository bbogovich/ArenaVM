# Blasts, earthquakes, explosions and view kick

## What

| Piece | What happens | Since |
|---|---|---|
| Blasts | Hurt everyone and everything breakable near them, less with distance, down to nothing at the `radius` (damage and 60 more if none); walls keep them out; whoever set one off takes half. An explosion a script puts in a level hurts no one | `975a20a` |
| Earthquakes | `func_earthquake` and the `earthquake` command shake the player's view and hands, not the aim; scene cameras only after `canShakeCamera` (how far is **assumed**). The sound isn't done | `975a20a` |
| View kick | Each of the player's shots turns the view within the weapon's `viewshake` limits and it settles; the aim doesn't move. That a rifle's kick is upward is **assumed** | `54ffd97` |
| Crates and barrels | Models of class `ExplodeObject` go up with their effect and a blast (120 damage unless told) that sets off others | `77b415a` |
| Once only | A scripted explosion sets a thing off once, not several times a frame | `75c9302` |

## How

`quake.rs` has the shake and the blast rules, from `gamex86.dll` (`0x101c98d8`, `0x101c99e8`,
`0x1029537c`, `0x10349fa8`, `0x1034a378`, `0x10355000`, `0x101fa9ac`). `ARENAVM_TRACE_QUAKE`
prints each earthquake.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/quake.rs` | `view_shake`, `quake`, `blast_as`, `reaches`, `read_explosive`, `KICK_LIMIT` |

## Why

Nothing shook the view before, and twelve campaign levels have crates that did nothing when shot.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_quake_grows_holds_and_dies_away`, `a_quake_weakens_with_distance`, `shots_kick_the_view_up_to_a_limit_and_it_settles`, `a_blast_hurts_by_distance_and_its_maker_half`, `a_shot_crate_goes_up_with_its_neighbour_and_whoever_stands_by` (`quake.rs`) | Pass |
| Unit test `a_scripted_explosion_sets_a_thing_off_once_and_a_shot_every_time` (`src/arena/script/acting/harm.rs`) | Pass |

Breakable brushes are on [push triggers and breakable brushes](push-triggers.md).
