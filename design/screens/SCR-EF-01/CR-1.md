---
id: SCR-EF-01.CR-1
target: SCR-EF-01
kind: revision
version: 0.1.7
date: 2026-12-29
issue: "#57"
summary: "as built (#57): objectives, mission text, music, delayed script and slowed time follow the scripts"
pins: [definition@0.6.1]
from: e6b30ce8be84
to: c518270eac65
---

## Clauses

@ E6 insert after E5
+ objectives | the level's shown objectives and tactical notes | while Tab is held: the view darkened, "Objectives", a row each, long ones wrapped, "[done]" in green or "[failed]" in red before those that are
@ E7 insert after E6
+ mission text | what a script says to read | centred over the view: a short notice for a few seconds, a long one rolling up a few lines at a time during its scene
@ I3 insert after I2
+ Tab or Back held → E6; released → gone

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -3,2 +3,11 @@
   Text("(the view)")
+  Card("Objectives") {
+    VStack(alignment: .leading, spacing: 6) {
+      Text("[done] An objective").foregroundStyle(.green)
+      Text("An objective too long for the width goes on to a second row")
+      Text("[failed] An objective").foregroundStyle(.red)
+    }
+  }
+  .id("E6")
+  Text("A notice or a scrolling text the level's script put up.").id("E7")
   HStack { Spacer(); Text("weapon in hand").id("E5") }
--- a/prose.md
+++ b/prose.md
@@ -1 +1 @@
-The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed.
+The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed. E6 and E7 are ArenaVM's own marks, not the game's screens (#57).
```
