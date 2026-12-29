---
id: R-EF-010
title: Elite Force's turrets aim and fire
status: active
version: 0.11.0
rev: 0
page: HOME
slot: requirements
order: 130
source: [F-EF-2]
requires: [R-EF-003, R-EF-008]
hash: f1d188585c52
---

C1: A turret that is on MUST turn its arm and head toward an enemy within its reach that it has a clear line to.
C2: A turret facing its enemy MUST fire on it, and what it fires MUST harm as other shots do.
C3: A turret that its map starts switched off MUST NOT fire until it is switched on, and use MUST switch it on and off.
C4: A turret that has taken its health in harm MUST break: it loses its arm and head, keeps its base, bursts, sets off
  its targets and fires no more.
C5: A saved game MUST keep a turret broken, on or off, and where it was turned.
V1: A turret stands idle before the player, or a switched off or broken one fires.
V2: A turret's shots pass through the player or the walls, or it can't be broken.
