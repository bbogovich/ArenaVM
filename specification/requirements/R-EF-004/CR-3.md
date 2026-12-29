---
id: R-EF-004.CR-3
target: R-EF-004
kind: correction
version: 0.10.12
date: 2026-12-29
issue: "#55"
summary: "As built (#55): doors, sounds, triggers and usable brushes do what the maps' keys say"
from: 9860731d6c0f
to: a3d14eba0eca
---

## Clauses

@ C7 insert after C6
+ A map's doors, sounds, triggers and usable brushes MUST do what their entity keys say: a team's doors move together with their sound set, sound sets and groups play, a one-way trigger answers only from its side, and a usable brush the map gives to the hand or to hits answers them.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a [-load.-]{+load, or a door, sound, trigger or usable brush of a map ignores its keys.+}

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -3,3 +3,3 @@
 title: Running
-verifies: [C2, C3, C4, C5, C6]
+verifies: [C2, C3, C4, C5, C6, C7]
 ---
@@ -9 +9,3 @@
 `borg1`, `dn4`, `forge2`, `holodeck` and `voy5` whose cameras are led or flown are played unseen.
+Unit tests also set up doors of a team, sound sets, triggers and usable brushes with their keys; each is seen in a map of the
+game's data, played unseen.
--- a/prose.md
+++ b/prose.md
@@ -11,4 +11,9 @@
 
+As built (#55, #63), a door's `team` and `soundset`, a script's move of a door, the sound sets and sound groups of triggers, the world and
+speakers, a trigger's facing flag, `trigger_hurt`'s keys, a counter's `target2` and a `func_usable`'s hand use, wait and health do as the
+maps' keys say. A door turned by a script is still reported and skipped. The hand and the facing are asked of the player only, and the
+brushes marked for the hand name nothing to run.
+
 **Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
 elsewhere than its script says, or a script stops
-for good at a wait or after a load.
+for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys.
```
