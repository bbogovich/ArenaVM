---
id: SCR-GEN-04.CR-1
target: SCR-GEN-04
kind: revision
version: pending
date: 2026-12-28
issue: 30
summary: "as built (#30): one set-up window for every game"
pins: [definition@0.6.1]
from: bd0f14fbaada
to: 9da472be6508
---

## Clauses

@ meta.maturity
- stub
+ draft
@ E6 edit
~ folder button | macOS's folder chooser | "Choose Folder…", for a game already on this Mac{+ (DLG-GEN-01)+}
@ E9 insert after E8
+ language | the chosen data's languages | a picker and "Apply Language", only for Alice data holding more than one language
@ E10 insert after E9
+ progress | a download or import under way | what is being done, how far along, and "Cancel"
@ I3 edit
~ E6, or a folder dropped on the window → S2 or [-S3-]{+S3; an archive chosen or dropped is imported by Alice's set-up first (E10)+}
@ I6 insert after I3
+ E5 "Download…" → a macOS alert with Alice's question; "Don't Download" (the default) and "I'm Entitled, Download"
@ I7 insert after I6
+ E9 "Apply Language" → the language is changed, as a copy when the data is outside the app's folder

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -6,3 +6,6 @@
     HStack {
-      Text("Star Trek: Elite Force II")
+      VStack(alignment: .leading) {
+        Text("Star Trek: Elite Force II")
+        Text("single player, still experimental").font(.caption).foregroundStyle(.secondary)
+      }
       Spacer()
@@ -11,3 +14,6 @@
     HStack {
-      Text("Star Trek: Voyager – Elite Force (maps only so far)")
+      VStack(alignment: .leading) {
+        Text("Star Trek: Voyager – Elite Force")
+        Text("maps only so far").font(.caption).foregroundStyle(.secondary)
+      }
       Spacer()
@@ -16,3 +22,6 @@
     HStack {
-      Text("American McGee's Alice")
+      VStack(alignment: .leading) {
+        Text("American McGee's Alice")
+        Text("single player").font(.caption).foregroundStyle(.secondary)
+      }
       Spacer()
--- a/prose.md
+++ b/prose.md
@@ -1 +1 @@
-It replaces the bare folder chooser (DLG-GEN-01), which this window opens for its folder button.
+It replaces the bare folder chooser (DLG-GEN-01), which this window opens for its folder button. Built as `macos/SetupHelper`; the rows, the download question and the verdict on a folder come from the engine.
```
