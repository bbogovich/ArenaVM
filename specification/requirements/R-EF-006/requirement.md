---
id: R-EF-006
title: Elite Force's characters stand where the maps put them
status: active
version: 0.10.18
rev: 2
page: HOME
slot: requirements
order: 90
hash: 9a50c41d8887
source: [F-EF-2]
requires: [R-EF-003]
---

C1: A character a map places (`NPC_*`) MUST appear there, with the model, skin and size its entry in the game's character lists (`ext_data/NPCs.cfg`, `ext_data/*.npc`) gives, and the health the map gives it, or else its class.
C2: Characters MUST animate by their model's `animation.cfg`, and stand on the floor.
C3: A character that a script or a spawner is to bring in MUST NOT appear before that.
C4: Every kind of character placed in the campaign's maps MUST be known, or reported once by name.
C5: A character MUST hold in its hand the weapon its kind, the map or a script gives it.
V1: A placed character is missing, or stands without its parts, its skin or an animation.
