---
id: R-EF-008
title: Elite Force's enemies fight
status: active
version: 0.11.22
rev: 4
page: HOME
slot: requirements
order: 110
hash: c1e49670a2f3
source: [F-EF-2]
requires: [R-EF-006, R-EF-007]
---

C1: An enemy MUST notice the player by sight, sound or being hit, within the limits its entry in `NPCs.cfg` gives.
C2: It MUST come by the map's waypoints, or stand and fight where a script says so, and attack with its weapon or blows.
  Those whose side does MUST use the map's combat points to shoot from and to hide at, and no two the same one; those
  who go after the same enemy SHOULD come from different sides where there is room. One MUST kneel for a while at a place
  it comes to, and the foremost of those near each other MUST kneel so that the others shoot over it. One who holds a
  blade MUST NOT use the places.
C3: Characters MUST take sides by the teams `NPCs.cfg` gives, and MUST NOT attack their own.
C4: A character without health MUST die, animate and stop blocking the way, and the last one a place brings into
  the level MUST set off what that place ties to its end.
C5: The player MUST be hurt and die, and then be able to load a save or start the level again.
C6: Borg MUST adapt to a weapon after ten hits by it on any of them, except to the infinity modulator.
C7: What a character's weapon or blow does, how soon it shoots again, how fast it runs and how easily pain stops it MUST
  follow the skill the player chose, by the figures of the game's program.
C8: A character told to follow its leader MUST go where they go, and one a script removes MUST be gone once the player can't see
  where it is.
C9: A character a script makes a medic MUST heal the player of its side who is hurt, and itself, as fast as the skill the
  player chose allows.
C10: One in formation MUST step back when its leader comes up too near.
V1: An enemy in plain sight does nothing, or can't be killed, or the player can't die.
V2: A fight is as hard at the lowest skill as at the highest.
V3: Two take the same place, or one that is hurt never hides.
