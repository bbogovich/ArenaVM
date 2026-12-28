---
id: F-ALICE-1
title: American McGee's Alice is played as Looking Glass made it
status: active
version: 0.3.1
rev: 0
page: HOME
slot: features
order: 45
hash: c6dc2543a1a8
reverse_engineered: true
requires: [F-GEN-3]
---

G1: Keep American McGee's Alice playable as the engine grows into other games.
C1: Alice runs on the game code Looking Glass wrote for her: her own game loop, levels, characters, weapons, menus and
  saves, kept in her own package.
AC1: `--validate-all` on Alice's data ends with `PASS`: every map is read and its collision built, and every image and
  material is read. The gate runs it.
AC2: Alice's own movement and collision rules apply to her and not to the other games, ledge grabbing among them.
N1: AC1 checks that her data loads, not that the game plays through. Looking Glass's audit of 1 October 2026 records
  automated runs completing all 39 visits on its Windows build; ArenaVM's documents record no such run of its own on
  macOS. Looking Glass's known limitations are in `docs/games/alice/KNOWN_ISSUES.md`.
