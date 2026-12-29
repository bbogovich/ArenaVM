---
requirement: R-GEN-005
title: A game is played from the player's own copy
status: implemented
version: 0.10.3
date: 2026-12-29
issue: 59
---

# R-GEN-005 — A game is played from the player's own copy

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.10.3 | 2026-12-29 | implemented | #59 | tools/build_macos.py removed; tools/build_bundle.py makes the apps | [Packaging](../narrative/build/packaging.md) |
| 0.3.2 | 2026-12-28 | implemented | #30 | An app without a game folder opens the set-up window instead of a bare folder chooser, and Option opens it again | [Platform layer](../narrative/architecture/platform.md), [Packaging](../narrative/build/packaging.md) |
| 0.3.2 | 2026-12-28 | implemented | #15 | Recorded at audit: built before VibeItOut; .pk3 data folder, game chosen from the first map, packaged apps | [Asset VFS and pk3 mounting](../narrative/architecture/assets.md), [Game profiles](../narrative/architecture/game-profiles.md), [Packaging](../narrative/build/packaging.md) |
