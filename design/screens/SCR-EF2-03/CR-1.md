---
id: SCR-EF2-03.CR-1
target: SCR-EF2-03
kind: correction
version: 0.1.1
date: 2026-12-28
issue: "#19"
summary: "as built (#19): one list of saves for the main menu and a level, worked by keyboard too, scrolling, and saying when it is empty or a save can't be read"
pins: [definition@0.4.0]
from: c128d5cd6b1a
to: 281bc2c2361e
---

## Clauses

@ E1 edit
~ save list | the saves on this computer, newest first | [-up to -]twelve rows of names{+ at a time+} on the game's load or save [-screen;-]{+screen,+} [-older-]{+the+} [-ones are not reachable-]{+same+} from [-it-]{+the main menu and in a level; a longer list scrolls+}
@ E3 insert after E2
+ place in the list | which rows show, of how many | above the list, as "5 to 16 of 16", only when there are more than twelve
@ E4 insert after E3
+ message | why the save picked was not loaded | under the list, in orange, as "Can't load <name>: it can't be read" or "Can't load <name>: its level isn't in the game"; gone when the screen is opened again
@ S1 replace
- populated: the row under the mouse, or the controller's row, is yellow
+ populated: one row is current, and yellow, whichever of the keyboard, the mouse and the controller is in use; the first row when the screen opens
@ S2 replace
- empty: the load screen shows no rows
+ empty: the load screen says "No saved games" where the first row would be, in the menu's letters
@ S3 replace
- opened from the main menu, with no level running: no rows are listed, whatever saves there are
+ a pick failed: E4 shows, and the list stays open on the same row
@ I1 edit
~ entry: the game's Load or Save [-screen-]{+screen, from the main menu or in a level+}
@ I2 edit
~ a [-click,-]{+click on a row, or Enter+} or the controller's A on the [-highlighted-]{+current+} row → load that save, or save under that name, replacing one of the same name without asking; the menus close
@ I3 replace
- the arrows or the controller move the row; the highlight shows only while a controller is in use, and Enter does not choose
+ Up and Down, or the controller, move the current row, and go round from either end to the other; the mouse makes the row under it current when it moves
@ I5 insert after I4
+ the list scrolls to keep the current row showing; the mouse wheel scrolls it a row at a time

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -1,12 +1,20 @@
 // Saved games on the load and save screens
-Card("The game's Load or Save screen (frame drawn from its own data)") {
-  VStack(alignment: .leading, spacing: 8) {
-    Text("New save: save003 (save screen only)").id("E2")
+VStack(alignment: .leading, spacing: 16) {
+  Card("The game's Load or Save screen, more than twelve saves (frame drawn from its own data)") {
     VStack(alignment: .leading, spacing: 8) {
-      Text("quick").bold().foregroundStyle(.yellow)
-      Text("auto")
-      Text("save002")
-      Text("save001")
+      Text("1 to 12 of 16").foregroundStyle(.secondary).id("E3")
+      Text("New save: save015 (save screen only)").id("E2")
+      VStack(alignment: .leading, spacing: 8) {
+        Text("quick")
+        Text("auto").bold().foregroundStyle(.yellow)
+        Text("save014")
+        Text("save013")
+        Text("… twelve rows in all")
+      }
+      .id("E1").ref("F-GEN-2.C1")
+      Text("Can't load auto: it can't be read").foregroundStyle(.orange).id("E4")
     }
-    .id("E1").ref("F-GEN-2.C1")
+  }
+  Card("The Load screen with no saves") {
+    Text("No saved games")
   }
```
