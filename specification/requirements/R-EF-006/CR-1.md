---
id: R-EF-006.CR-1
target: R-EF-006
kind: correction
version: pending
date: 2026-12-29
issue: "#42"
summary: Characters' health is the map's or their class's, not the lists'; the test cases name the census and what the unit tests do (#42)
from: 05cf0e49655b
to: 396d38aa726a
---

## Clauses

@ C1 edit
~ A character a map places (`NPC_*`) MUST appear there, with the model, [-skin, size-]{+skin+} and [-health-]{+size+} its entry in [-`ext_data/NPCs.cfg`-]{+the+} [-gives.-]{+game's character lists (`ext_data/NPCs.cfg`, `ext_data/*.npc`) gives, and the health the map gives it, or else its class.+}

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,2 @@
 
-A check over the campaign's maps finds an entry and a model for every placed kind, and reports the others.
+`--arena-level-script-check` makes every kind the maps place, once: 122 of 125 are whole, and what the others lack is named. The gate fails if it is fewer.
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,2 @@
 
-Unit tests read a small made-up entry and animation list; captures of five levels are looked at.
+Unit tests read a small made-up entry and animation list; others place characters, call them by a script, walk them, harm them and save them. Captures of five levels or more are looked at.
--- a/prose.md
+++ b/prose.md
@@ -2,3 +2,3 @@
 
-**Rationale.** The user's test needs maps with enemies on them (SRC-5). The maps place more than 60 kinds of characters, and the game's data describes them.
+**Rationale.** The user's test needs maps with enemies on them (SRC-5). The maps place more than 60 kinds of characters, and the game's data describes them. The lists say nothing of health: it is the map's, or belongs to the class.
 
```
