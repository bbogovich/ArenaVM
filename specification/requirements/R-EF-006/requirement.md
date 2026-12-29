---
id: R-EF-006
title: Elite Force's characters stand where the maps put them
status: active
version: 0.11.18
rev: 4
page: HOME
slot: requirements
order: 90
hash: d41cfffa75e5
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
C11: A usable character of the player's side MUST be told a line by him first, and its use script run half a second later or once he has done talking; one of another side, or one who is talking, MUST be run at once.
C12: A character that comes by the Federation's transporter MUST glow for 4 seconds and be seen itself for the last 2 of them; one a script beams down MUST glow as long, be seen for the first 2, and then be gone.
C13: Each event a script sets off on a character or thing (`SET_EVENT`) MUST be shown where that is, or reported once by name if it isn't known.
C14: A character MUST give off the beam of its eye from when a script gives it that (`SET_BEAM`) until a script takes it, as far as the first solid thing in its way.
C15: A character MUST be as high while crouched as a script says (`SET_CROUCHHEIGHT`).
V1: A placed character is missing, or stands without its parts, its skin or an animation.
