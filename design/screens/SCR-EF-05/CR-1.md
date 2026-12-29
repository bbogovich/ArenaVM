---
id: SCR-EF-05.CR-1
target: SCR-EF-05
kind: revision
version: pending
date: 2026-12-29
issue: "#103"
summary: The menu offers video, sound and credits pages; a shown setting takes effect at once and holds (#103)
pins: [definition@0.6.1]
from: 5d13de05c930
to: b8b0322796bf
---

## Clauses

@ E2 edit
~ saved games | the saves on disk, newest first | the list ArenaVM draws on every game's screens of saves [-(SCR-EF2-03)-]{+(SCR-EF2-03), in this game's small letters where they have every sign of a line+}
@ E4 edit
~ settings | INVERT MOUSE, ALWAYS RUN, MOUSE [-SPEED-]{+SPEED, VIDEO, SOUND+} and CONTROLS | [-a-]{+two+} mark [-box, a mark box,-]{+boxes,+} a bar {+that is dragged or moved by Left and Right, and buttons +}to [-drag,-]{+SCR-EF-06+} [-a-]{+and+} [-button-]{+the keys+}
@ I4 insert after I3
+ VIDEO, SOUND → SCR-EF-06

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -23,2 +23,4 @@
       Text("MOUSE SPEED  ----o-----")
+      Text("VIDEO")
+      Text("SOUND")
       Text("CONTROLS")
```
