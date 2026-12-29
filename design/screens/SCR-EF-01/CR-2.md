---
id: SCR-EF-01.CR-2
target: SCR-EF-01
kind: revision
version: pending
date: 2026-12-29
issue: "#54"
summary: "as built (#54): the photon burst's second shot seeks, the scope zooms as the game's does, stations that run out show their used-up model, and level scripts set armour and the weapon held"
pins: [definition@0.6.1]
from: c518270eac65
to: 296eff40460f
---

## Clauses

@ E8 insert after E7
+ scope | the game's dark rim, its two gauges with their scrolling bars, a mark on each that draws to the middle as the view closes, and the figure it reads | over the view while zoomed, under the figures of E1 to E3
@ S4 insert after S3
+ zoomed: E8 shows and the view is narrower
@ I4 insert after I3
+ the zoom key held → the view closes in under E8 (S4); released → it stays; pressed again → it leaves

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -3,2 +3,10 @@
   Text("(the view)")
+  HStack {
+    VStack { Text("|"); Text("- |"); Text("|") }
+    Spacer()
+    Text("(scope: dark rim)")
+    Spacer()
+    VStack(alignment: .trailing) { Text("34881"); Text("| -"); Text("|") }
+  }
+  .id("E8")
   Card("Objectives") {
--- a/prose.md
+++ b/prose.md
@@ -1 +1 @@
-The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed. E6 and E7 are ArenaVM's own marks, not the game's screens (#57).
+The game's own display, drawn from its pictures at the places its program puts them on a page 640 by 480. Where E4 goes and how long it stays, and how fast S1 flashes, are assumed. E6 and E7 are ArenaVM's own marks, not the game's screens (#57). The scan lines and the scrolling of E8's bars are not reproduced.
```
