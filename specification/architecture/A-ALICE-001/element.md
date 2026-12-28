---
id: A-ALICE-001
title: Alice's package
status: active
version: 0.4.5
rev: 1
page: HOME
slot: architecture
order: 110
hash: 4adf41f268f1
reverse_engineered: true
refs: [A-GEN-001, A-GEN-002, A-GEN-003, A-GEN-004, A-GEN-005]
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
