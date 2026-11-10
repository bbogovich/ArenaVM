# Phase 9 — More games

Version 1.0.0. **Not started.**

## Delivers

Stock `IBSP` v46 paths and MD3 models (the first Elite Force and Quake 3 data), multiplayer
decisions, Windows verification.

## Hand test

Depends on the data available.

## What exists already

| Item | Where |
|---|---|
| `IBSP_46` map layout, implemented from the published format, never run on real data | `src/bsp.rs` |
| `Quake3Family` profile (`q3`): viewable, not playable | `src/games/mod.rs` |
| `--game q3` in the bundle tool | `tools/build_bundle.py` |
| Folder reserved for Elite Force's per-game docs | `docs/games/ef/` on the `arenavm` branch |

Not present: an MD3 reader, a QVM interpreter, multiplayer. The Windows build has not been compiled
since the fork.
