# Phase 0 — Fork

Version 0.1.0, app `ArenaVM-alice-0.1.0`. **Done.**

## Delivers

Looking Glass renamed and building as ArenaVM. Game profiles and detection. The bundle tool,
taking `--game` and `--data`.

## Hand test

The Alice app plays as it did before.

## As built

| Item | Where |
|---|---|
| Crate and binary renamed `arenavm`; window title `ArenaVM <version>` | `Cargo.toml`, `src/arena/viewer.rs` (`config`) |
| Game profiles; detection from the map magic | `src/games/mod.rs` ([architecture](../architecture/game-profiles.md), [feature](../features/game-profiles.md)) |
| The arena path reached first; Alice handed back | `src/main.rs` (`run`), `src/arena/mod.rs` (`command`) |
| Bundle tool | `tools/build_bundle.py` ([packaging](../build/packaging.md)) |
| macOS platform layer (from LookingGlass-Mac) | `src/platform/`, `macos/shim/` ([platform](../architecture/platform.md)) |

Result: Alice validates 36 maps; the bundle tool works.
