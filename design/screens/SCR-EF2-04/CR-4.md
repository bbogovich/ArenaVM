---
id: SCR-EF2-04.CR-4
target: SCR-EF2-04
kind: revision
version: pending
date: 2026-12-29
issue: "#72"
summary: "as built (#72): the game's weapon selection bar on changing weapon"
pins: [definition@0.6.1]
from: f97208538d32
to: 08d4020e44b1
---

## Clauses

@ E12 insert after E11
+ weapon bar | the player changes weapon | the game's selection bar at the bottom for two seconds: the groups' numbers in a row, the weapon in hand in its frame and, above it, the others of its group
@ S2 edit
~ scene: the marks of play (crosshair, flash) [-and -]the game's screens E9 to E11 {+and the weapon bar (E12) +}are not drawn

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -28,2 +28,7 @@
   Text("A spoken line, captioned while it plays.").id("E3")
+  VStack(spacing: 4) {
+    Text("[other weapon of the group]")
+    HStack(spacing: 8) { Text("1"); Text("[ weapon in hand ]").padding(6).border(.orange); Text("3  4  5  6") }
+  }
+  .id("E12")
   Text("(red tint over the view when hurt)").foregroundStyle(.red).id("E7")
```
