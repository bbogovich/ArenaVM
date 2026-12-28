---
requirement: R-GEN-002
title: Elite Force II's rules are its own package
status: partial
version: 0.3.2
date: 2026-12-28
issue: 35
---

# R-GEN-002 — Elite Force II's rules are its own package

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.3.2 | 2026-12-28 | partial | #35 | Elite Force II's file, screen, entity class, animation and night-vision names moved to src/games/ef2/names.rs, and a game declaring none runs the loop without them (C2). Short of C1: numbers and behaviour read from its game DLL still run in the shared loop; which of them another game shares is not yet known | [Per-game profiles](../narrative/features/game-profiles.md), [Game profiles](../narrative/architecture/game-profiles.md) |
| 0.3.2 | 2026-12-28 | partial | #34 | Corrects the implemented record of #32: shared code outside tests still holds names and values only Elite Force II has (entity classnames, view and HUD names, script and font paths), listed in tools/check_names.py for #35 (C1) | [Game profiles](../narrative/architecture/game-profiles.md), [Testing](../narrative/testing.md) |
| 0.3.2 | 2026-12-28 | implemented | #32 | C1 reviewed: a search of shared code outside tests for Elite Force II's names (28 December 2026) found none; games declaring no rule run the loop without it (C2) | [Game profiles](../narrative/architecture/game-profiles.md) |
| 0.3.2 | 2026-12-28 | partial | #4 | No shared file names or tests Elite Force II, and the gate fails if one does; shared code has not been reviewed for values only Elite Force II has (C1) | [Game profiles](../narrative/architecture/game-profiles.md) |
| 0.2.0 | 2026-12-28 | partial | #5 | Elite Force II's rules, names and values used by the game loop moved to src/games/ef2; a game that declares none runs the loop without them; other shared modules still test the game (#2 to #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Adaptive armour and damage modifiers](../narrative/features/adaptive-armour.md) |
