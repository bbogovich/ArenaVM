---
id: SCR-EF2-04.CR-3
target: SCR-EF2-04
kind: revision
version: pending
date: 2026-12-29
issue: "#60"
summary: "#60: the game's item, objective and speaker screens, and the within-level loading screen"
pins: [definition@0.6.1]
from: 15a7b4340638
to: f97208538d32
---

## Clauses

@ E1 edit
~ notice | the last thing to report | one line in gold, top left, for a few seconds: controller connected or disconnected, "Game saved", "Can't save during a scene or a puzzle", "Save failed: <reason>", "No saved game to load", "Objectives updated  [-(Tab)",-]{+(Tab)" where the game has no objective screens of its own,+} or where a debug dump went
@ E3 edit
~ caption | the spoken line's text from the game's dialogue files | centred above the status panels, wrapped to most of the width, while the line [-plays-]{+plays; not where the game's own speaker screens show it (E11)+}
@ E9 insert after E8
+ item taken | a thing is taken | the game's item screen at the left: its picture and "Picked up …", for two seconds
@ E10 insert after E9
+ objectives sign | a script gives an objective to show | the game's sign until the objectives are looked at, its words for two seconds
@ E11 insert after E10
+ speaker | someone speaks, as the dialog text setting says | the game's screens: the speaker's head top left, the words in their frame at the top, a part at a time if too long for it
@ S2 edit
~ scene: the marks of play (crosshair, flash) {+and the game's screens E9 to E11 +}are not drawn
@ S3 insert after S2
+ between maps of one level: the game's within-level loading screen

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -6,2 +6,12 @@
     VStack { Image(systemName: "dot.radiowaves.left.and.right"); Text("Resonance beacon") }.id("E8")
+  }
+  HStack {
+    VStack { Image(systemName: "person.crop.square"); Text("speaker") }
+    Text("Spoken words, a part at a time").padding(8).border(.orange)
+  }
+  .id("E11")
+  HStack {
+    HStack { Image(systemName: "shield"); Text("Picked up 10 Shielding") }.id("E9")
+    Spacer()
+    HStack { Image(systemName: "list.bullet.clipboard"); Text("Objectives updated") }.id("E10")
   }
```
