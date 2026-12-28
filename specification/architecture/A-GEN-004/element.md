---
id: A-GEN-004
title: Collision and movement
status: active
version: 0.4.4
rev: 1
page: HOME
slot: architecture
order: 40
hash: 3151a0b01552
reverse_engineered: true
refs: [A-GEN-001, A-GEN-002]
---

P1: provides: swept box and round-body collision against a map's brushes, patches and moving shapes
  (`src/collision.rs`, `src/collision/`)
P2: provides: the player's fixed-step movement, ledge catches, ladders, ropes and liquids (`src/movement.rs`,
  `src/ledge.rs`, `src/traversal.rs`)
P3: provides: the doors and brush movers a map itself defines (`src/arena/movers.rs`)
P4: provides: `collision::Rules`, what a game declares its solids do differently (`src/collision.rs`, `Rules::collision`)
U1: uses A-GEN-002 — the map's geometry
U2: uses A-GEN-001 — the body and movement of the active profile
K1: A change to collision, doors or Use MUST be checked by replaying the recorded routes in `scripts/drives/`.
