---
id: SCR-EF2-04.CR-1
target: SCR-EF2-04
kind: revision
version: pending
date: 2026-12-28
issue: 47
summary: The identification frame replaces the scan text, and the radar is shown (#47)
pins: [definition@0.6.1]
from: 2d51dc521a2e
to: 7627e33c56ee
---

## Clauses

@ E4 replace
- scan text | the game's description of what the tricorder is on | light blue lines right of centre
+ identification frame | the player looks at a thing the game's database shows one for | the game's frame stretched round the thing, in its kind's colour, fading in and out; with the tricorder in hand its description beside it, typed out, longer while fire is held
@ E8 insert after E7
+ radar | playing | the game's own radar screen, top right: the full one with its frame and the chosen thing's name while the tricorder is in hand, else the plain one from above, with enemies only

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -2,3 +2,7 @@
 VStack(spacing: 14) {
-  HStack { Text("Game saved").foregroundStyle(.yellow).id("E1"); Spacer() }
+  HStack {
+    Text("Game saved").foregroundStyle(.yellow).id("E1")
+    Spacer()
+    VStack { Image(systemName: "dot.radiowaves.left.and.right"); Text("Resonance beacon") }.id("E8")
+  }
   Card("Objectives") {
@@ -11,3 +15,3 @@
   .id("E2")
-  HStack { Spacer(); Text("-  +  -").id("E6"); Spacer(); Text("Scan description").foregroundStyle(.blue).id("E4") }
+  HStack { Spacer(); Text("-  +  -").id("E6"); Spacer(); HStack { Text("[  thing  ]"); Text("Its description") }.foregroundStyle(.cyan).id("E4") }
   ProgressView(value: 0.4).id("E5")
```
