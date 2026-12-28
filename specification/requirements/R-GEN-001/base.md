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
<!-- file: TC-1.md -->
---
id: TC-1
title: A shared file that names a game fails the gate
verifies: [C1, C3]
---

`tools/check_boundaries.py` lists every shared file naming `games::<game>`; run by `scripts/check.sh`. A fixture file that names one is reported.
Until the last case is gone the check holds a list of the remaining files, which may only shrink.
<!-- file: TC-2.md -->
---
id: TC-2
title: Differences come from the active game
verifies: [C2]
---

A unit test activates each game's profile and reads its differences through the same calls; none compares the game's identity outside `src/games/`.
<!-- file: prose.md -->
**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except the entry point that starts a game.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point.
