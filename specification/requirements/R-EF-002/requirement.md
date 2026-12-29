---
id: R-EF-002
title: Every Elite Force map gives the player footing
status: active
version: pending
rev: 4
page: HOME
slot: requirements
order: 50
hash: 1fce18f762c4
source: [F-EF-1]
requires: [R-EF-001]
---

C1: A player who starts a map MUST stand on its floor where play begins: where its opening scripts
  put them, else at a start the map provides, except on a map whose own cause is written down.
C2: Walking MUST NOT take the player out of the map, except on a map whose own cause is written down.
C3: A start that has no room for the player, or that someone stands in, MUST pass to the next one.
C4: A brush the maps mark to come and go (`func_usable`, `func_wall`) MUST stand in the way only while it is there.
V1: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start, for a player who ends away from where play begins, or for leaving the map.
