---
id: F-GEN-2.CR-1
target: F-GEN-2
kind: clarification
version: 0.3.1
date: 2026-12-28
issue: "#15"
summary: "Definition audit (#15): criteria and wording brought in line with what is built"
from: bb53a848c122
to: edd3c0faefbf
---

## Clauses

@ meta.requires
- ~
+ [F-GEN-3]
@ AC1 replace
- After saving and loading, a player notices nothing moved, resized, stopped or lost, apart from the small things the documents list as starting afresh.
+ On Elite Force II's data, `--arena-save-check` saves and restores every level that has a script, reports no
+ difference, and exits non-zero when any level differs.
@ AC2 insert after AC1
+ A save made by an earlier version still loads; what that version didn't keep starts afresh.
@ N1 insert after AC2
+ Elite Force II starts these afresh on load: a character's AI (from the start of its state machine), a character's
+ upper-body clip and the blend between two clips, its drift, and how far a weapon's spread had grown. A save can't be
+ made during a scene, and waits while a tricorder puzzle is open.
@ N2 insert after N1
+ Alice keeps the save format and save screen she came with; AC1 does not cover her.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -3,2 +3,4 @@
 
-**Change.** The state of play is saved as it is, and every level is checked for losses at each gate.
+**Change.** The state of play is saved as it is, running scripts included. Elite Force II has quick save and quick load,
+the game's save and load screens, a save at every level change and "load last save" after death. The gate runs the
+save check on every level. Alice's saves are the ones Looking Glass made for her.
```
