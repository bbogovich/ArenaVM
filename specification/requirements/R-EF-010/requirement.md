---
id: R-EF-010
title: Elite Force's turrets aim and fire
status: active
version: pending
rev: 1
page: HOME
slot: requirements
order: 130
source: [F-EF-2]
requires: [R-EF-003, R-EF-008]
hash: 8ebe3262fce8
---

C1: A turret that is on MUST turn its arm and head toward an enemy within its reach that it has a clear line to.
C2: A turret facing its enemy MUST fire on it, and what it fires MUST harm as other shots do.
C3: A turret that its map starts switched off MUST NOT fire until it is switched on, and use MUST switch it on and off.
C4: A turret that has taken its health in harm MUST break: it loses its arm and head, keeps its base, bursts, sets off
  its targets and fires no more.
C5: A saved game MUST keep a turret broken, on or off, and where it was turned.
C6: Those whose side is against a turret that is on MUST take it for an enemy and fight it.
C7: A turret MUST be heard turning, coming to rest and searching as the game's data has it, and its barrels, where its
  model has any that move, MUST move as it fires.
V1: A turret stands idle before the player, or a switched off or broken one fires.
V2: A turret's shots pass through the player or the walls, or it can't be broken.
V3: A character stands by while a turret fires on them, or a turret turns silently or fires with still barrels.
