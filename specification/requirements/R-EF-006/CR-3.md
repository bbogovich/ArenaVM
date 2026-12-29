---
id: R-EF-006.CR-3
target: R-EF-006
kind: revision
version: 0.11.14
date: 2026-12-29
issue: "#69"
summary: "what scripts ask of characters: look and view, crouch and move, beam in, unseen wait, use key (#69)"
from: 9a50c41d8887
to: 774fba7a8de8
---

## Clauses

@ C6 insert after C5
+ A character a script tells to look at something MUST turn its head to it, no further than its neck goes, and back when told of nothing; one a script tells to view something MUST turn to it.
@ C7 insert after C6
+ A character a script makes crouch, or move forward or back, MUST do so.
@ C8 insert after C7
+ A character brought into a level MUST be seen to arrive by the beam of its side, unless its spawn flag 32 leaves it out.
@ C9 insert after C8
+ A character with spawn flag 2048 MUST NOT appear while the player is near the spot or sees it.
@ C10 insert after C9
+ The use key on a character that a script has made usable MUST run its use script.

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,7 @@
+---
+id: TC-3
+title: What scripts ask of characters
+verifies: [C6, C7, C8, C9, C10]
+---
+
+Unit tests run made-up commands on characters in a made-up level: one looks at the player and away again and turns to view something, crouches, moves forward, beams in unless flag 32 is set, waits to come while seen, and answers the use key once made usable.
```
