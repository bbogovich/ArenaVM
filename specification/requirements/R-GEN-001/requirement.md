---
id: R-GEN-001
title: Shared code names no game
status: active
version: 0.3.2
rev: 2
page: HOME
slot: requirements
order: 10
hash: 37f132916de6
source: [F-GEN-1]
---

C1: Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a
  game's `run`.
C2: Shared code MUST take a game's differences from what the active game declares.
C3: The project's gate MUST fail when a shared file names a game's package.
C4: While shared files still name a game, the boundary check MUST fail when a file's count of namings is
  above or below the count listed for it.
V1: A search of the shared files for a game's package finds nothing but the entry point's call of `run`.
