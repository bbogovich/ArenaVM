# Testing

Every automated check, the hooks that let a check drive the game without hands, and the gate that
runs what must pass. In the commands, `arenavm` is `target/release/arenavm` and `<discs>` is the
folder holding the player's EF2 data.

## The gate

`scripts/check.sh` is the project's one quality gate. A change is not done until it passes.

```mermaid
flowchart TD
    A["cargo test --release"] --> B["cargo build --release"]
    B --> C{"EF2 data at ARENAVM_EF2<br/>(default ../games/Elite Force 2)?"}
    C -->|yes| D["--arena-check"]
    D --> E["--arena-save-check"]
    E --> F["--arena-visit-check ent-training1, 2, 3<br/>last line must say 'reached its exit'"]
    C -->|no| G["'game checks skipped'"]
    F --> H{"ARENAVM_ALICE set?"}
    G --> H
    H -->|yes| I["--validate-all<br/>last line must start PASS"]
    H -->|no| J["'Alice check skipped'"]
    I --> K["checks: passed"]
    J --> K
```

The script runs with `set -eu`, so the first failing step stops it.

## Unit tests

```sh
cargo test --release
```

About 800 `#[test]` functions, none needing game data. The EF2 path has 92 of them.

| Area | File | What the tests pin down |
|---|---|---|
| VFS | `src/assets.rs` | Later pack wins; paths are case-insensitive; language packs don't change save identity |
| BSP | `src/bsp.rs` | Bad headers rejected, inline models moved to their origin with their own planes, terrain tiles, the entity lexer, patch basis |
| Materials | `src/materials.rs` | Stages, waves, `tcMod` order, sky and portals, `if`/`endif` selecting the single-texture path |
| DDS | `src/dds.rs` | DXT1/3/5 blocks |
| Skeletons | `src/skeletal.rs` | Checked readers, pose maths, clip looping (Alice versions 2 and 3) |
| Collision, movement | `src/collision.rs`, `src/movement.rs` | No tunnelling, wall sliding, steps, slopes, ceilings, landing impact kept once for damage, frame-rate independence |
| Script language | `src/arena/script/vm.rs` | Precedence, forward declarations, loops, waits, threads, short-circuit, includes, runaway loops, `killthread` |
| Script world | `src/arena/script/acting.rs` (tests module) | Moves, binds, triggers (once, multiple, use), targets, camera paths, sound lengths, ladders, low gaps, fades, harm, group names, cinematics |
| Saves | `src/arena/script/savestate.rs` | Round trip; game variables; saving blocked during a camera |
| Arsenal | `src/arena/script/arsenal.rs` | Clips and pools, reload, armour first, rays, terminals heal until full |
| Characters | `src/arena/actors/*.rs`, `brain.rs` | Clip events, morph files, state-machine parsing, vision, friends, AI off |
| Interface | `src/arena/ui.rs`, `bindings.rs` | Screens, quoted commands, string table, fonts, controller focus, Windows-1252 text, key moves |
| Extractor | `src/arena/extract.rs`, `gltf.rs` | GLB container, Z-up inches to Y-up metres, bind-pose recovery |

## Checks with game data

Each runs with no window unless stated, and prints a summary. All are dispatched from
`arena::command` in `src/arena/mod.rs`.

| Check | Command | What it does | Passing looks like |
|---|---|---|---|
| Load everything | `arenavm --data <discs> --arena-check` | Parses every map and builds its collision, resolves every material it names to an image, then loads every TIKI model (`models::census`). | `85 maps, 0 failed`. Exits non-zero if any map fails. |
| GPU sweep | `arenavm --data <discs> --arena-sweep <folder>` | Opens a window; loads each map, runs its script for one second, draws it from the start point and writes `<folder>/<map>.png`. | `85 maps drawn, 0 failed`; captures inspected by eye. |
| Walk | `arenavm --data <discs> --arena-walk-check` | Stands a player at each map's start, lets them land, walks them forward, then checks they are on ground. Tests every door that slides more than 16 units: blocking closed, clear open. | `N of 85 maps: player stands and walks`, with problems listed. 83 of 85 at 0.5.0. |
| Scripts | `arenavm --data <discs> --arena-script-check` | Compiles every `.scr`, then runs each level's script for 90 s at 20 steps a second with the player standing at the start. | Counts of scripts compiled, levels run, threads waiting, runaway loops, and **the worklist**: commands not implemented, most used first, and commands left for later phases. |
| Script trace | `ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | The same, for one map, printing what each character is doing every 5 s. | Read the trace. |
| Saves | `arenavm --data <discs> --arena-save-check` | For each level: run 400 steps, save, write JSON, read it back, restore into a fresh level, compare threads and entity positions, run 200 more. | `N levels saved and restored; 0 differ`. |
| Fight | `arenavm --data <discs> --arena-fight-check <map>` | Gives the player the compression rifle (`models/weapons/worldmodel-compressionrifle.tik`), places the eye beside the nearest live enemy within 1500 units, and fires for 120 s. | A line with shots, hits, enemies dead, clip and player health. |
| Visit | `arenavm --data <discs> --arena-visit-check <map>` | Walks the player into each trigger in turn, nearest first, pressing Use every 2 s, holding puzzles, keeping health at 100. Prints objectives and threads as they happen. Stops after 900 s or 45 s with nothing new. | `<map>: reached its exit`; otherwise where it stopped and which threads wait. |
| Path | `arenavm --data <discs> --arena-path-check "map x y z dx dy walk\|crouch\|jump [at]"` | Runs the real player physics along a line for 4 s: walk, crouch, or jump once `at` units along. `climb <seconds>` pushes forward on a ladder, then lets go for two. | How far it went, where it ended, the highest point, the hardest landing and its damage. |
| Model | `arenavm --data <discs> --arena-model <path.tik>` | Explains how one TIKI definition loads: skeleton, scale, clips, surfaces. | Read the output. |
| List | `arenavm --data <discs> --list` | Prints the map names. | — |
| Alice | `arenavm --data <alice base> --validate-all` | Looking Glass's check: every Alice map parsed, collision built, every patch triangulated, every `.ftx` image decoded, every material read. | A last line starting `PASS:`. |

`ARENAVM_TRACE=volumes` with `--arena-path-check` lists every ladder and trigger volume with its
thread, and every dispenser, to choose a starting point.

## Hooks for hands-free runs

Environment variables read by the game loop (`run` in `src/arena/viewer.rs`). They let a check
put the player somewhere and act without anyone at the keys. Combine them with `--map` and
`--frames`.

| Variable | Value | Effect |
|---|---|---|
| `ARENAVM_TELEPORT` | `"seconds x y z"`, repeated | Puts the player's feet at each place when level time reaches each time |
| `ARENAVM_USE` | `seconds` | Presses Use once at that time |
| `ARENAVM_TRACE_FEET` | any | Prints `feet <time> x y z vz <ground\|air>` every frame |
| `ARENAVM_GIVE` | TIKI path | Starts with that weapon in hand |
| `ARENAVM_FIRE` | any | Holds the primary trigger |
| `ARENAVM_MENU` | screen name | Opens that `.urc` screen at start |
| `ARENAVM_HOME` | folder | Where saves, settings, bindings and dumps go |
| `ARENAVM_PROBE` | `"px py ..."` | With **T** or at the last frame, names the material at those window fractions |

Example from `ARENAVM.md`: stand somewhere, press Use at 2 s, and print the feet every frame.

```sh
ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 ARENAVM_TRACE_FEET=1 \
  arenavm --data <discs> --map <map> --frames 1000
```

## Hand tests

Hand testing guides the priorities of Phases 5 to 7. In the app:

| Key | Use when testing |
|---|---|
| F1 | Developer mode: position and frame rate; backquote for the map list, `[` and `]` for the previous and next map, Return held to hurry a scene |
| Caps Lock | Developer overlay (if Game Options allows it) |
| F8 | Debug dump to a text file ([developer overlay and debug dump](features/developer-overlay.md)) |
| V | Fly; Q and E down and up, Shift faster |
| F2 | Toggle lighting (full bright) |
| T | Print the materials in view |
| F6 | Export the current map to `~/Documents/ArenaVM Exports/<game>` |

Each phase's hand test is listed on its [plan page](implementation-plan/index.md).

## Inherited Looking Glass checks

`src/main.rs` keeps Looking Glass's many Alice checks (`--registry-check`, `--campaign-route-check`,
`--save-check-write`/`--save-check-read`, `--physics-check`, `--audio-check` and others) and the
PowerShell scripts in `tools/test_*.ps1`. They exercise Alice only and are documented in
Looking Glass's own `docs/VALIDATION.md` on the code branch. Only `--validate-all` is in the gate.
