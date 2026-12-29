# Phase 9 — More games

Version 1.0.0. **Started.**

The first Elite Force is specified in stages: its own profile and app (R-EF-001, #6), footing on every
map (R-EF-002, #7), its models (R-EF-003, #8) and its level scripts (R-EF-004, #9). The first and
third stages are built.

## Delivers

Stock `IBSP` v46 paths and MD3 models (the first Elite Force and Quake 3 data), multiplayer
decisions, Windows verification.

## Hand test

Depends on the data available.

## What exists already

| Item | Where |
|---|---|
| `IBSP_46` map layout, implemented from the published format, loads and draws all 104 maps of the first Elite Force (`8a9744c`; brushes a bevel turns inside out and cleared leaf bounds handled, sky boxes drawn) | `src/bsp.rs` |
| Elite Force's profile (`ef`), its keys and how its data is recognised (issue #6) | `src/games/ef1/` |
| MD3 and MDR models, and those that stand in Elite Force's maps (issue #8) | `src/parts.rs`, `src/games/ef1/placed.rs` |
| Elite Force's placed models are solid, break and are used (issue #50); its turrets and cargo barrels are drawn (issue #51) | `src/arena/script/fixtures.rs`, `src/games/ef1/fixtures.rs` |
| `Quake3Family` profile (`q3`): viewable, not playable | `src/games/mod.rs` |
| `--game ef` and `--game q3` in the bundle tool | `tools/build_bundle.py` |
| Elite Force's notes (maps load; nothing is playable) | `docs/games/ef/README.md` on the `arenavm` branch |
| The gate checks its maps, and that at least 92 give footing, when the data is there (`ARENAVM_EF1`) | `scripts/check.sh` |

Not present: a QVM interpreter, multiplayer. The Windows build has not been compiled
since the fork.
