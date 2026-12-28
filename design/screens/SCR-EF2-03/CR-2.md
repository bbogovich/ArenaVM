---
id: SCR-EF2-03.CR-2
target: SCR-EF2-03
kind: correction
version: 0.1.3
date: 2026-12-28
issue: "#33"
summary: "as built (#33): Enter presses the current button on every menu; the save screens' own Load, Save and Delete buttons act on the current row, and deleting asks first"
pins: [definition@0.4.0]
from: 281bc2c2361e
to: bf351bce12eb
---

## Clauses

@ E4 edit
~ message | why the save picked was not [-loaded-]{+loaded, or the save chosen not deleted+} | under the list, in orange, as "Can't load <name>: it can't be read" or "Can't load <name>: its level isn't in the [-game";-]{+game", or "Can't delete <name>:" and "it isn't there any more", "it isn't allowed" or "its file can't be removed";+} gone when the screen is opened again
@ E5 insert after E4
+ Load or Save button | the game's own | on the load screen Load, on the save screen Save; acts on the current row; Load is grey and can't be reached when there are no saves
@ E6 insert after E5
+ Delete button | the game's own | on both screens; asks about the save on the current row (DLG-EF2-01); grey, and can't be reached, when there is none, as on the new save row
@ S3 edit
~ a pick{+ or a deletion+} failed: E4 shows, and the list stays open on the same row
@ I2 edit
~ [-a click on a row, or -]Enter or the controller's A on the current {+row, a double click on a +}row{+ (two clicks within half a second), or the Load or Save button+} → load that save, or save under that name, replacing one of the same name without asking; the menus close
@ I3 edit
~ Up and Down, or the controller, move the current row, and go round from either end to the other; {+a click makes a row current, and passing over one doesn't, so +}the mouse [-makes-]{+can cross+} the [-row-]{+list+} [-under-]{+to+} [-it-]{+the+} [-current when it moves-]{+buttons+}
@ I6 insert after I5
+ Right → from the list to the screen's buttons, where the arrows move and Enter or A presses; Left → back to the list
@ I7 insert after I6
+ Delete → DLG-EF2-01; once the save is deleted the list is back without it, and the row that takes its place is current

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -15,2 +15,4 @@
       Text("Can't load auto: it can't be read").foregroundStyle(.orange).id("E4")
+      Button("Delete").id("E6")
+      Button("Load (on the save screen, Save)").id("E5").ref("F-GEN-2.C1")
     }
@@ -18,3 +20,7 @@
   Card("The Load screen with no saves") {
-    Text("No saved games")
+    VStack(alignment: .leading, spacing: 8) {
+      Text("No saved games")
+      Text("Delete").foregroundStyle(.secondary)
+      Text("Load").foregroundStyle(.secondary)
+    }
   }
--- a/prose.md
+++ b/prose.md
@@ -1 +1,3 @@
-ArenaVM's own list on the game's frame; the game's thumbnails and descriptions are not filled.
+ArenaVM's own list on the game's frame, worked by the game's own Load, Save and Delete buttons; the game's
+thumbnails and descriptions are not filled. A click only chooses, as in the game's own list, because the mouse has to
+cross other rows to reach the buttons. Saving over a save doesn't ask.
```
