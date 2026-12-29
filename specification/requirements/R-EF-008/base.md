---
id: R-EF-008
title: Elite Force's enemies fight
status: active
version: 0.10.0
rev: 0
page: HOME
slot: requirements
order: 110
hash: 1dc0b0ef9390
source: [F-EF-2]
requires: [R-EF-006, R-EF-007]
---

C1: An enemy MUST notice the player by sight, sound or being hit, within the limits its entry in `NPCs.cfg` gives.
C2: It MUST move by the map's waypoints, take cover or close in as its kind does, and attack with its weapon.
C3: Characters MUST take sides by the teams `NPCs.cfg` gives, and MUST NOT attack their own.
C4: A character without health MUST die, animate and stop blocking the way.
C5: The player MUST be hurt and die, and then be able to load a save or start the level again.
C6: Borg MUST adapt to a weapon as the game's data or program shows, or as written down as assumed.
V1: An enemy in plain sight does nothing, or can't be killed, or the player can't die.
<!-- file: TC-1.md -->
---
id: TC-1
title: Sides and senses
verifies: [C1, C3, C4]
---

Unit tests of who sees, hears and attacks whom.
<!-- file: TC-2.md -->
---
id: TC-2
title: A fight
verifies: [C1, C2, C4, C5]
---

Drives on a Borg, a Klingon and a Scavenger map: enemies attack, are killed, and kill a player who stands still.
<!-- file: TC-M1.md -->
---
id: TC-M1
title: How it feels
verifies: [C2, C6]
---

By hand: a fight on each of the three maps.
<!-- file: prose.md -->
**Requirement.** Enemies see, move, fight and die.

**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by.

**Verification.** It fails when an enemy in plain sight does nothing.
