---
requirement: R-GEN-003
title: Behaviour is unchanged by the separation
status: partial
version: 0.4.5
date: 2026-12-29
issue: 24
---

# R-GEN-003 — Behaviour is unchanged by the separation

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.4.5 | 2026-12-29 | partial | #24 | The renderer was split into modules under src/render/ without a change of behaviour: six render checks, their 33 pictures and captures of five Alice, three Elite Force II and three Elite Force levels identical byte for byte; gate passed; later moves pending | [Materials and rendering](../narrative/architecture/rendering.md), [Code map](../narrative/code-map.md) |
| 0.4.5 | 2026-12-29 | partial | #26 | Alice's check options became one table in checks.rs without a change of behaviour: option acceptance and output identical in 284 runs, quick checks and 24 windowed samples as before, gate passed; later moves pending | [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.4.5 | 2026-12-29 | partial | #22 | The arrival scene the three towers repeated moved into levels/tower_arrival.rs without a change of behaviour: the tower checks' output and save files, 39 registry hashes and 15 renders identical, gate passed; later moves pending | [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.4.5 | 2026-12-28 | partial | #21 | What the two chess visits copied moved into levels/chess_visit.rs without a change of behaviour: 39 registry hashes, the chess checks' output and 24 renders identical, gate passed; later moves pending | [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.4.5 | 2026-12-28 | partial | #27 | Alice's npc.rs split into files under npc/ by concern without a change of behaviour: lines unchanged apart from module wiring and visibility, unit tests and all of Alice's checks as before, saves written before the split load after it | [Inherited Alice code](../narrative/architecture/alice.md), [Code map](../narrative/code-map.md) |
| 0.4.5 | 2026-12-28 | partial | #17 | script/acting.rs split into src/arena/script/acting/ by what characters do, without a change of behaviour: same text constants, 105 tests unchanged, gate passed, three routes end as before; later moves pending | [Code map](../narrative/code-map.md), [Actors](../narrative/architecture/actors.md), [Testing](../narrative/testing.md) |
| 0.4.5 | 2026-12-28 | partial | #16 | The level-script command handling moved from world.rs into src/arena/script/commands/ without a change of behaviour: same command names and order of handlers, gate passed, three routes end as before; later moves pending | [Code map](../narrative/code-map.md), [Level scripts](../narrative/architecture/level-scripts.md), [Testing](../narrative/testing.md) |
| 0.4.5 | 2026-12-28 | partial | #32 | Alice's definition, skeletal check and rope skin moved without a change of behaviour; gate and alice stage passed; later moves pending | [Materials and rendering](../narrative/architecture/rendering.md), [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.4.5 | 2026-12-28 | partial | #18 | The game loop was broken into steps under src/arena/viewer/ without a change of behaviour: captures of three levels, three recorded routes and a save, quick load and level change as before; later moves pending | [Game loop (EF2 viewer)](../narrative/architecture/game-loop.md), [Testing](../narrative/testing.md), [Code map](../narrative/code-map.md) |
| 0.4.5 | 2026-12-28 | partial | #4 | Alice's collision, movement and map code and checks moved without a change of play: gate and alice stage (200 checks) passed, 39 visit hashes equal, walk check 92 of 104; the recorded Elite Force II routes are still to be replayed on this move | [Testing](../narrative/testing.md), [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.3.2 | 2026-12-28 | partial | #31 | Alice collides and draws as before the fork: four collision rules and three drawing rules, read once when a world is built; 14 checks mended, two return to their pre-fork failure; 39 registry hashes equal to the pre-fork build; later moves pending | [Collision and movement](../narrative/architecture/collision-movement.md), [Materials and rendering](../narrative/architecture/rendering.md), [Testing](../narrative/testing.md) |
| 0.3.2 | 2026-12-28 | partial | #3 | Alice's drawing moved without a change of pictures or registry hashes: captures of Alice and Elite Force maps identical before and after, gate and alice stage passed; later moves pending | [Materials and rendering](../narrative/architecture/rendering.md) |
| 0.3.2 | 2026-12-28 | partial | #2 | Alice's start-up, set-up and sound moved without a change of play: set-up output unchanged, registry hashes equal, gate and alice stage passed; later moves pending | [Per-game profiles](../narrative/features/game-profiles.md), [Audio](../narrative/architecture/audio.md), [Platform layer](../narrative/architecture/platform.md) |
| 0.2.0 | 2026-12-28 | partial | #5 | The loop's move kept random-number order and saved field names; full gate passed with 84 saves unchanged; later moves pending | [Per-game profiles](../narrative/features/game-profiles.md) |
