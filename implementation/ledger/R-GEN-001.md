---
requirement: R-GEN-001
title: Shared code names no game
status: implemented
version: 0.4.5
date: 2026-12-29
issue: 64
---

# R-GEN-001 — Shared code names no game

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.4.5 | 2026-12-29 | implemented | #64 | A push trigger with an origin acts once, where it is drawn: only the script world acts on push triggers | [Push triggers and breakable brushes](../narrative/features/push-triggers.md) |
| 0.4.5 | 2026-12-28 | implemented | #35 | Elite Force II's data file, screen, entity class and animation names are declared from src/games/ef2/; every name of one game found by the name check or a review of src/arena is declared by its game, the check holds no list of names to move, and no shared file names a game (C1, C2, C3) | [Game profiles](../narrative/architecture/game-profiles.md), [Per-game profiles](../narrative/features/game-profiles.md), [Testing](../narrative/testing.md) |
| 0.4.5 | 2026-12-28 | partial | #34 | Alice's level, model, weapon and control values are declared from src/games/alice/, and the gate's game-names part fails on a new name of one game's data (C1, C2). Cannot be implemented while #35 is open: Elite Force II's names are still in shared code, listed in tools/check_names.py | [Game profiles](../narrative/architecture/game-profiles.md), [Testing](../narrative/testing.md) |
| 0.4.5 | 2026-12-28 | partial | #32 | Her definition and skeletal check moved to games/alice/skeleton.rs and the rope's skin is declared by Drawing::rope_skin; src/skeletal.rs and src/render.rs name none of her paths. Still short of C2: other Alice values are in shared code (preferences::BINDINGS, map rules in src/sky.rs, fortress1 and skycamera01 in src/render.rs, emitter models and the gnome sprite in src/particles.rs, croquet lights in src/lighting.rs) | [Game profiles](../narrative/architecture/game-profiles.md), [Materials and rendering](../narrative/architecture/rendering.md), [Inherited Alice code](../narrative/architecture/alice.md) |
| 0.4.5 | 2026-12-28 | partial | #4 | No shared file names a game and the gate holds no list, so any naming fails (C1, C3). Short of C2: two Alice values remain in shared drawing code (skeletal::Definition::alice with its check in src/skeletal.rs, her vine skin as the rope fallback in src/render.rs) | [Testing](../narrative/testing.md), [Game profiles](../narrative/architecture/game-profiles.md), [Code map](../narrative/code-map.md) |
| 0.3.2 | 2026-12-28 | partial | #3 | Rendering, sky, particles, placed models, vertex animation and fog name no game: each declares Rules::drawing, and Alice's checks of them are in her package; 16 namings left in 7 shared files (#4) | [Materials and rendering](../narrative/architecture/rendering.md), [Per-game profiles](../narrative/features/game-profiles.md), [Game profiles](../narrative/architecture/game-profiles.md) |
| 0.3.2 | 2026-12-28 | partial | #2 | Start-up, data set-up, movies and sound name no game: src/setup.rs shared, set-up commands, data test and sounds declared by Profile::rules; 82 namings left in 15 shared files (#3, #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Audio](../narrative/architecture/audio.md), [Platform layer](../narrative/architecture/platform.md) |
| 0.2.1 | 2026-12-28 | partial | #5 | C1 and C2: src/arena takes a game's differences from Profile::rules and names no game package or GameId (the two Alice fixtures in world.rs tests wait for #4); 112 namings left in 20 shared files (#2 to #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Game profiles](../narrative/architecture/game-profiles.md), [Testing](../narrative/testing.md) |
| 0.2.1 | 2026-12-28 | partial | #1 | C3 and C4: tools/check_boundaries.py fails the gate on a new naming, with today's 132 namings in 27 shared files listed; C1 and C2 wait for the moves (#2 to #5) | [Testing](../narrative/testing.md) |
