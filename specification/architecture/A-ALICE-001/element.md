---
id: A-ALICE-001
title: Alice's package
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 110
hash: 0f12c13c1336
reverse_engineered: true
---

P1: provides: Looking Glass's game: its own loop, levels, characters, weapons, menus, saves, data setup and checks
  (`src/games/alice/`)
P2: provides: her profile, which declares that the game plays in code of its own
U1: uses A-GEN-002 — her data
U2: uses A-GEN-003 — drawing
U3: uses A-GEN-004 — movement and collision
U4: uses A-GEN-005 — sound
U5: uses A-GEN-001 — the profile it declares
K1: A change for another game MUST NOT change how Alice plays.
