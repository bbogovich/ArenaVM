---
id: R-EF-006
title: Elite Force's characters stand where the maps put them
status: active
version: 0.10.0
rev: 0
page: HOME
slot: requirements
order: 90
hash: 05cf0e49655b
source: [F-EF-2]
requires: [R-EF-003]
---

C1: A character a map places (`NPC_*`) MUST appear there, with the model, skin, size and health its entry in `ext_data/NPCs.cfg` gives.
C2: Characters MUST animate by their model's `animation.cfg`, and stand on the floor.
C3: A character that a script or a spawner is to bring in MUST NOT appear before that.
C4: Every kind of character placed in the campaign's maps MUST be known, or reported once by name.
V1: A placed character is missing, or stands without its parts, its skin or an animation.
<!-- file: TC-1.md -->
---
id: TC-1
title: Census of characters
verifies: [C1, C4]
---

A check over the campaign's maps finds an entry and a model for every placed kind, and reports the others.
<!-- file: TC-2.md -->
---
id: TC-2
title: Standing characters
verifies: [C1, C2, C3]
---

Unit tests read a small made-up entry and animation list; captures of five levels are looked at.
<!-- file: prose.md -->
**Requirement.** The people and creatures a map places are there.

**Rationale.** The user's test needs maps with enemies on them (SRC-5). The maps place more than 60 kinds of characters, and the game's data describes them.

**Verification.** It fails when a placed character is missing or broken.
