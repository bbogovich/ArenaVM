# Spawn spots

## What

A level change can name where the player arrives: a named `info_player_start` in the next map.
The player then arrives there instead of at the map's default start, and the start's own
`thread` runs, as it does in the game when the player appears there. Levels that are entered
from more than one side, or visited more than once, depend on this, and many levels hang their
set-up on the start's thread.

## How

1. **Naming the spot.** A `trigger_changelevel` gets it from its `map` key written `map$spot`,
   from its `spawnspot` key, or from a script's `spawnspot` command (stored as that key).
   `World::fire_one` sets `World::next_level` to `map$spot`; a `map` that already holds a `$`
   wins over the key.
2. **Changing level.** The game loop splits `next_level` at `$`, finds the map, and keeps the
   spot in `arrive_at` until the pending level loads; `load_level` takes `name$spot`.
3. **Arriving.** `World::arrive(spot)` picks the `info_player_start` whose name matches (names are
   case-insensitive); with no name or no match it picks the default start, the one with no
   `targetname`, as `Bsp::spawn` does. It queues that start's `thread` and returns the eye
   (origin plus 48) and the facing from its `angle`. With no start at all, the caller falls back
   to `Bsp::spawn`.
4. `Level::arrival` holds the result, and `start(level)` builds the camera from it; the player
   spawns at that eye.
5. **Loading a save** clears `World::start_threads` in `savestate::apply`, so only the saved
   threads run, not the arrival thread of the freshly loaded level.
6. `--map name$spot` arrives at a named start from the command line; the visit check accepts
   `name$spot` too. The script, save and visit checks all arrive through `World::arrive`.

```mermaid
flowchart LR
    T["trigger_changelevel fires<br/>map, spawnspot key or command"] --> N["next_level = map$spot"]
    N --> V["viewer: split at $<br/>pending map + arrive_at"]
    V --> L["load_level(map$spot)"]
    L --> A["World::arrive(spot)"]
    A -->|named start| S["eye, yaw; start's thread queued"]
    A -->|none| D["default start (no targetname)"]
    A -->|no start| B["Bsp::spawn"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::arrive`, `World::fire`/`fire_one` (`spawnspot`, `map$spot`), the `spawnspot` command in `commands/groups.rs`, `World::start_threads` |
| `src/arena/viewer/level.rs`, `src/arena/viewer/startup.rs`, `src/arena/viewer/events.rs` | `Level::arrival`, `load_level`, `start`, `arrive_at`; `--map name$spot` |
| `src/arena/script/savestate.rs` | `apply` clears queued start threads |
| `src/arena/script/mod.rs` | `check`, `save_check`, `visit_check`/`visit_level` arrive through `World::arrive` |

## Why

- **The spot was dropped.** Before `1ffd7d8` the viewer split the `$spot` off and discarded it,
  so second arrivals started at the map's default start, and no start's thread ever ran.
- **One arrival path.** The game loop and the headless checks share `World::arrive`, so a check
  reaching a level's exit means the same as a player doing so.
- **Saves win over arrival.** A restored level is a level already arrived in; running the start's
  thread again would repeat its set-up.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_changelevel_names_its_spawn_spot_and_the_player_arrives_there` (`src/arena/script/commands/level.rs`) | `next_level` is `m2$fromM1`; arrival at the named start runs its thread; an unknown spot gives the default start |
| `arenavm --data <discs> --map 'm1l2b-borg_sphere$m1l2c-to-m1l2b' --frames 100` | Ends at that start, (-3168, 2832, -1536) |
| `arenavm --data <discs> --arena-visit-check 'map$spot'` | Starts at the named start |

Introduced in `1ffd7d8` ("Level changes arrive at their spawn spot and run its thread"), after
0.8.6. See also [game variables](game-variables.md).
