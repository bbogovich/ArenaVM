---
id: R-EF-009.CR-4
target: R-EF-009
kind: revision
version: pending
date: 2026-12-29
issue: "#98"
summary: "Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98)"
from: c17cc3de199c
to: c905a35bde04
---

## Clauses

@ C4 edit
~ The Hazard Team MUST follow, fight and act as the scripts [-ask.-]{+ask, and MUST NOT shut the player in where the way is narrow.+}
@ C10 replace
- The game's own menu MUST offer the video, sound and credits pages (SCR-EF-06, SCR-EF-07). A setting it shows
- MUST take effect at once and be held over a restart, and it MUST offer no setting the engine can't obey.
+ The maps' teleporters MUST take the player where they lead, facing the way the destination says, only while they
+ are switched on.
@ C11 insert after C10
+ A script that puts a character at a place at once, asks where a character is, or picks one of several targets by
+ chance MUST get what the game would give it.
@ C12 insert after C11
+ In the air the player MUST step onto a ledge a step higher once no longer rising, as the game does.

## Files

```diff
--- a/TC-4.md
+++ b/TC-4.md
@@ -8,2 +8,2 @@
 until told otherwise), `src/games/ef1/things_tests.rs` (a brush breaks by hits and by its name) and
-`src/collision.rs` (a ladder is found where the maps mark a brush as one).
+`src/collision.rs` (a ladder is found where the maps mark a brush as one, and by the middle of the body), `src/arena/script/yielding.rs` (a companion steps out of the way, and not into a wall).
--- a/TC-6.md
+++ b/TC-6.md
@@ -2,6 +2,8 @@
 id: TC-6
-title: Video, sound and credits in the menu
-verifies: [C10]
+title: Teleporters, places, chance and ledges
+verifies: [C3, C10, C11, C12]
 ---
 
-The menu built for Elite Force has Video and Sound under Configure and Credits on the main menu. Each setting changed there changes the store the engine reads and is read back from it after a restart; a slider moves by Left and Right. The credits read from the data list every section of the five groups, and with no library in the data there is no Credits button.
+Unit tests in `src/arena/teleports.rs` (only while it is on), `src/games/ef1/level/jumping.rs` (at once, unless
+another is there), `src/games/ef1/whereabouts.rs` (a place by its name, one target by chance), `src/games/ef1/level.rs` (a
+tag faces its target) and `src/movement.rs` (a jump steps up at its height and not while it rises).
--- a/prose.md
+++ b/prose.md
@@ -8 +8,6 @@
 stops following when told to do something else, and the health of a brush that names none (10), are assumed.
+
+**As built, from voy1 on (#98).** A ladder is climbed only while the middle of the body is in it (C7), so one can
+crawl off its side. A `ref_tag` with a target faces it, which is how most cameras of the scenes are aimed. A character sent
+to a place at once waits while someone stands there. Read from the game's program without running it, except that a companion
+steps out of the player's way, and how, which is assumed.
```
