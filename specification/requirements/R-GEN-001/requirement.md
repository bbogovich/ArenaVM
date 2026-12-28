---
id: R-GEN-001
title: Shared code names no game
status: active
version: 0.2.0
rev: 0
page: HOME
slot: requirements
order: 10
hash: 00d04d3d79ba
source: [F-GEN-1]
---

C1: Source files outside `src/games/` MUST NOT name anything inside a game's package, except the entry point that starts a game.
C2: Shared code MUST take a game's differences from what the active game declares.
C3: The project's gate MUST fail when a shared file names a game's package.
V1: A search of the shared files for a game's package finds nothing but the entry point.
