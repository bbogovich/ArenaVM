---
requirement: R-GEN-002
title: Elite Force II's rules are its own package
status: partial
version: 0.2.0
date: 2026-12-28
issue: 5
---

# R-GEN-002 — Elite Force II's rules are its own package

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.2.0 | 2026-12-28 | partial | #5 | Elite Force II's rules, names and values used by the game loop moved to src/games/ef2; a game that declares none runs the loop without them; other shared modules still test the game (#2 to #4) | [Per-game profiles](../narrative/features/game-profiles.md), [Adaptive armour and damage modifiers](../narrative/features/adaptive-armour.md) |
