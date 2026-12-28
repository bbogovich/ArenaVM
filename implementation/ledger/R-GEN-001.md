---
requirement: R-GEN-001
title: Shared code names no game
status: partial
version: 0.3.2
date: 2026-12-28
issue: 3
---

# R-GEN-001 — Shared code names no game

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.3.2 | 2026-12-28 | partial | #3 | Rendering, sky, particles, placed models, vertex animation and fog name no game: each declares Rules::drawing, and Alice's checks of them are in her package; 16 namings left in 7 shared files (#4) | [Materials and rendering](../narrative/architecture/rendering.md), [Per-game profiles](../narrative/features/game-profiles.md), [Game profiles](../narrative/architecture/game-profiles.md) |
| 0.3.2 | 2026-12-28 | partial | #2 | Start-up, data set-up, movies and sound name no game: src/setup.rs shared, set-up commands, data test and sounds declared by Profile::rules; 82 namings left in 15 shared files (#3, #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Audio](../narrative/architecture/audio.md), [Platform layer](../narrative/architecture/platform.md) |
| 0.2.1 | 2026-12-28 | partial | #5 | C1 and C2: src/arena takes a game's differences from Profile::rules and names no game package or GameId (the two Alice fixtures in world.rs tests wait for #4); 112 namings left in 20 shared files (#2 to #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Game profiles](../narrative/architecture/game-profiles.md), [Testing](../narrative/testing.md) |
| 0.2.1 | 2026-12-28 | partial | #1 | C3 and C4: tools/check_boundaries.py fails the gate on a new naming, with today's 132 namings in 27 shared files listed; C1 and C2 wait for the moves (#2 to #5) | [Testing](../narrative/testing.md) |
