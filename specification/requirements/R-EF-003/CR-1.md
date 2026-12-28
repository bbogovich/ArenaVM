---
id: R-EF-003.CR-1
target: R-EF-003
kind: correction
version: pending
date: 2026-12-28
issue: "#8"
summary: "Placed models as built: skins, first frame, or going round their frames where the map marks them (#8)"
from: a3b471de6bca
to: e08178866c8a
---

## Clauses

@ C1 edit
~ MD3 models placed in a map MUST draw with their skins, at [-the-]{+their+} [-frame-]{+first frame, or going round
~ their frames where+} the map [-asks-]{+marks+} [-for.-]{+them as animated.+}

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,8 @@
+---
+id: TC-3
+title: Placed models
+verifies: [C1]
+---
+
+Unit tests read which model an entity names, the item list and the light a map keeps, and let an item down to the floor;
+captures of five levels with placed models are looked at.
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,3 @@
-**Requirement.** MD3 models placed in a map MUST draw with their skins, at the frame the map asks for.
+**Requirement.** MD3 models placed in a map MUST draw with their skins, at their first frame, or going
+round their frames where the map marks them as animated.
 
@@ -5 +6,6 @@
 **Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it.
+
+**As built.** No map names a frame. A `misc_model_breakable` whose spawn flags have 2 and whose model has several
+frames goes round them, ten a second (both assumed from the data). Weapons and ammunition that the game's item list names
+draw too, let down to the floor. A `misc_model` isn't drawn again: the map compiler has built it into the world.
+Placed models take the light the map keeps for things that aren't part of it.
```
