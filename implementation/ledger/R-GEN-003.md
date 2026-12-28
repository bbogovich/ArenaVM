---
requirement: R-GEN-003
title: Behaviour is unchanged by the separation
status: partial
version: 0.3.2
date: 2026-12-28
issue: 31
---

# R-GEN-003 — Behaviour is unchanged by the separation

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.3.2 | 2026-12-28 | partial | #31 | Alice collides and draws as before the fork: four collision rules and three drawing rules, read once when a world is built; 14 checks mended, two return to their pre-fork failure; 39 registry hashes equal to the pre-fork build; later moves pending | [Collision and movement](../narrative/architecture/collision-movement.md), [Materials and rendering](../narrative/architecture/rendering.md), [Testing](../narrative/testing.md) |
| 0.3.2 | 2026-12-28 | partial | #3 | Alice's drawing moved without a change of pictures or registry hashes: captures of Alice and Elite Force maps identical before and after, gate and alice stage passed; later moves pending | [Materials and rendering](../narrative/architecture/rendering.md) |
| 0.3.2 | 2026-12-28 | partial | #2 | Alice's start-up, set-up and sound moved without a change of play: set-up output unchanged, registry hashes equal, gate and alice stage passed; later moves pending | [Per-game profiles](../narrative/features/game-profiles.md), [Audio](../narrative/architecture/audio.md), [Platform layer](../narrative/architecture/platform.md) |
| 0.2.0 | 2026-12-28 | partial | #5 | The loop's move kept random-number order and saved field names; full gate passed with 84 saves unchanged; later moves pending | [Per-game profiles](../narrative/features/game-profiles.md) |
