---
id: R-EF-008
title: Elite Force's enemies fight
status: active
version: pending
rev: 1
page: HOME
slot: requirements
order: 110
hash: 648b13cb9593
source: [F-EF-2]
requires: [R-EF-006, R-EF-007]
---

C1: An enemy MUST notice the player by sight, sound or being hit, within the limits its entry in `NPCs.cfg` gives.
C2: It MUST come by the map's waypoints, or stand and fight where a script says so, and attack with its weapon or blows.
C3: Characters MUST take sides by the teams `NPCs.cfg` gives, and MUST NOT attack their own.
C4: A character without health MUST die, animate and stop blocking the way.
C5: The player MUST be hurt and die, and then be able to load a save or start the level again.
C6: Borg MUST adapt to a weapon after ten hits by it on any of them; that no weapon is excepted is assumed.
V1: An enemy in plain sight does nothing, or can't be killed, or the player can't die.
