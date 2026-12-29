---
id: R-EF-003.CR-4
target: R-EF-003
kind: revision
version: pending
date: 2026-12-29
issue: "#67"
summary: what breaks explodes and throws pieces (#67)
from: 85b787ac5f82
to: 9c4899f367aa
---

## Clauses

@ C8 insert after C7
+ A placed model, station, barrel or turret that breaks MUST show an explosion, unless its map
+ quiets it, and MUST throw the pieces its material or its model names, if any; the pieces MUST NOT
+ stop the player or shots, and MUST go away again.
@ V3 insert after V2
+ A thing breaks with nothing shown, or its pieces stay, or stand in the way.

## Files

```diff
--- /dev/null
+++ b/TC-9.md
@@ -0,0 +1,9 @@
+---
+id: TC-9
+title: What breaking shows
+verifies: [C8]
+---
+
+Unit tests say which pieces each material and model gives, that a quiet one has no explosion, and that what is
+thrown falls, stays above the floor, is gone after two seconds and never passes the cap; captures of a model and a
+turret breaking are looked at.
--- a/prose.md
+++ b/prose.md
@@ -17,2 +17,6 @@
 R-EF-010. The meanings were read from the game's program without running it. Assumed: which of three barrels stands
-where, that a barrel set off breaks. An explosion and flying pieces aren't drawn.
+where, that a barrel set off breaks. What breaks throws
+chunks of its `material`, or its own `_c1` piece, which fall, bounce and are gone after two seconds, and shows the
+game's explosion ball, sparks and smoke unless spawn flag 2048 quiets it. `target3`, which the game fires when
+a broken breakable is used, isn't built: no map sets it. Assumed: the number, size, speed and life of what is thrown;
+that a barrel only explodes.
```
