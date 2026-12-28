---
id: R-GEN-001
title: Shared code names no game
status: active
version: 0.4.5
rev: 3
page: HOME
slot: requirements
order: 10
hash: 97b869588be0
source: [F-GEN-1]
---

C1: Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a
  game's `run`.
C2: Shared code MUST take a game's differences from what the active game declares.
C3: The project's gate MUST fail when a shared file names a game's package.
V1: A search of the shared files for a game's package finds nothing but the entry point's call of `run`.
