---
id: R-EF-002
title: Every Elite Force map gives the player footing
status: active
version: 0.3.2
rev: 1
page: HOME
slot: requirements
order: 50
hash: 3f873657f426
source: [F-EF-1]
requires: [R-EF-001]
---

C1: A player who starts a map MUST stand on its floor at a start the map provides,
  except on a map whose own cause is written down.
C2: Walking MUST NOT take the player out of the map, except on a map whose own cause is written down.
V1: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start or for leaving the map.
