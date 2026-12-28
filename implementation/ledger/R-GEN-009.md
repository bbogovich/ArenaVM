---
requirement: R-GEN-009
title: Full screen belongs to the game
status: implemented
version: 0.10.2
date: 2026-12-28
issue: 40
---

# R-GEN-009 — Full screen belongs to the game

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.10.2 | 2026-12-28 | implemented | #40 | Full screen hides the Dock and the menu bar while a game holds the pointer: lg_presentation in the shim, given to the window delegate and to NSApp; grab_pointer says when | [Platform layer](../narrative/architecture/platform.md) |
