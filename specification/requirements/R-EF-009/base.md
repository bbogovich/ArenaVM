---
id: R-EF-009
title: Elite Force's campaign is played through
status: active
version: 0.10.0
rev: 0
page: HOME
slot: requirements
order: 120
hash: 846bed0c9b8b
source: [F-EF-2]
requires: [R-EF-004, R-EF-008]
---

C1: New Game MUST start the campaign at its first level on the chosen difficulty, from the game's own menu.
C2: A level's exit MUST lead to the level it names, with the player's weapons, health and ammunition carried over.
C3: Objectives, dialogue, subtitles and scenes MUST show and play as the scripts ask.
C4: The Hazard Team MUST follow, fight and act as the scripts ask.
C5: Saving, quick saving and the maps' autosaves MUST bring a level back as it was.
C6: Each campaign level MUST have a recorded route from its start to its exit, or a written reason it has none.
V1: A level can't be finished, or its exit leads nowhere.
<!-- file: TC-1.md -->
---
id: TC-1
title: Order of levels
verifies: [C1, C2]
---

A check follows every level exit in the data from the first level to the last.
<!-- file: TC-2.md -->
---
id: TC-2
title: Routes
verifies: [C2, C3, C4, C6]
---

Recorded routes finish each level done so far.
<!-- file: TC-3.md -->
---
id: TC-3
title: Saves
verifies: [C5]
---

Each level done so far is saved and restored with no difference.
<!-- file: prose.md -->
**Requirement.** The campaign runs from its first level to its last.

**Rationale.** The user would like the campaign enabled (SRC-5). It is built level by level, first the opening mission, then the rest in order.

**Verification.** It fails when a level can't be finished.
