# Gravity paths

## What

Since `f5762db` `info_grav_pathnode` draws the player along or towards it: the torn hull of
`m6-deck8`, the great fans of `m7l1b`, `m4l1a`'s decompressing hallway. Scripts switch them and set
their speed and radius. While one holds the player, their legs push back with Quake 3's friction
and acceleration, so running gets away and standing doesn't. A save made before they worked keeps
them off until a script sets them (`5dd7c79`). Since `23d9003` `forcemovetype` shows the player's
body, turned the way it runs, in `m4l1a`'s side-scrolling secret.

## How

`src/traversal/current.rs` finds the nearest path that works; `World::gravity_paths` gives its
pull and `movement.rs` applies it (`drawn_along`).

## Where

| File | Symbols |
|---|---|
| `src/traversal/current.rs` | Map-owned gravity paths |
| `src/arena/script/world.rs` | `gravity_paths`, `gravity_chain` |
| `src/movement.rs` | `drawn_along` |

## Why

The command did nothing, so the breaches pulled nobody.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_pull_drags_whoever_stands_and_lets_a_runner_get_away` (`movement.rs`), `a_gravity_point_draws_the_player_only_while_it_works` (`commands/movement.rs`) | Pass |

Level gravity (`physicsvar`) is a separate thing: [level gravity](gravity.md).
