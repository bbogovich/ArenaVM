---
id: R-EF2-009
title: A climber isn't held by a curved wall
status: active
page: HOME
slot: requirements
order: 100
source: [F-EF2-1]
requires: [R-GEN-003]
rev: 1
version: 0.11.3
hash: 824eae1f3e7d
---

C1: A player on a ladder who keeps pushing the same way MUST go on up or down past a curved wall behind it, wherever they
  took hold and whatever the frame rate.
C2: When a move meets two faces that nearly agree, the engine MUST turn it along both, in every game.
C3: The change MUST NOT let a player into a wall, and routes recorded before it MUST still play to their end.
V1: A player on a ladder stays in mid-air with nothing under them while pushing.
V2: A recorded route or one of Alice's checks that passed before fails.
