---
id: R-EF-006
title: Elite Force's characters stand where the maps put them
status: active
version: 0.11.14
rev: 3
page: HOME
slot: requirements
order: 90
hash: 774fba7a8de8
source: [F-EF-2]
requires: [R-EF-003]
---

C1: A character a map places (`NPC_*`) MUST appear there, with the model, skin and size its entry in the game's character lists (`ext_data/NPCs.cfg`, `ext_data/*.npc`) gives, and the health the map gives it, or else its class.
C2: Characters MUST animate by their model's `animation.cfg`, and stand on the floor.
C3: A character that a script or a spawner is to bring in MUST NOT appear before that.
C4: Every kind of character placed in the campaign's maps MUST be known, or reported once by name.
C5: A character MUST hold in its hand the weapon its kind, the map or a script gives it.
C6: A character a script tells to look at something MUST turn its head to it, no further than its neck goes, and back when told of nothing; one a script tells to view something MUST turn to it.
C7: A character a script makes crouch, or move forward or back, MUST do so.
C8: A character brought into a level MUST be seen to arrive by the beam of its side, unless its spawn flag 32 leaves it out.
C9: A character with spawn flag 2048 MUST NOT appear while the player is near the spot or sees it.
C10: The use key on a character that a script has made usable MUST run its use script.
V1: A placed character is missing, or stands without its parts, its skin or an animation.
