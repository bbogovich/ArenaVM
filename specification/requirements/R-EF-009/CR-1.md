---
id: R-EF-009.CR-1
target: R-EF-009
kind: revision
version: pending
date: 2026-12-29
issue: "#45"
summary: Ladders, followers and what breaks, found by playing the first levels
from: 846bed0c9b8b
to: 227d444a286f
---

## Clauses

@ meta.reverse_engineered
- ~
+ true
@ C7 insert after C6
+ A brush the maps mark as a ladder MUST be climbed like any other ladder, and MUST NOT hold a body up.
@ C8 insert after C7
+ A character who joins the player's squad MUST follow the player until it leaves the squad or is told to do
+ something else.
@ C9 insert after C8
+ A brush that can break MUST break when hits have taken its health or when it is set off by name, and
+ MUST then set off its targets.

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,9 @@
+---
+id: TC-4
+title: Ladders, followers and what breaks
+verifies: [C4, C7, C8, C9]
+---
+
+Unit tests in `src/games/ef1/characters.rs` (who joins the squad follows and fights beside the player,
+until told otherwise), `src/games/ef1/things_tests.rs` (a brush breaks by hits and by its name) and
+`src/collision.rs` (a ladder is found where the maps mark a brush as one).
--- a/prose.md
+++ b/prose.md
@@ -5 +5,4 @@
 **Verification.** It fails when a level can't be finished.
+
+C7 to C9 were found missing by playing the first levels, and are written as built. That a squad member
+stops following when told to do something else, and the health of a brush that names none (10), are assumed.
```
