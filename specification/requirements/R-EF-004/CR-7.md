---
id: R-EF-004.CR-7
target: R-EF-004
kind: correction
version: pending
date: 2026-12-29
issue: "#84"
summary: "as built (#84): a scene shown by a script's camera can be skipped; it is run fast and unheard until the camera is given back"
from: c7aee6fb7368
to: 5aa0e3b320c8
---

## Clauses

@ C14 insert after C13
+ Skipping a scene shown by a script's camera MUST run it fast and unheard until the camera is given back, leaving the player, characters, movers, objectives and any level change as the unskipped scene would.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change, or a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by [-itself.-]{+itself, or a skipped scene ends otherwise than the unskipped one.+}

## Files

```diff
--- /dev/null
+++ b/TC-8.md
@@ -0,0 +1,10 @@
+---
+id: TC-8
+title: A scene skipped
+verifies: [C14]
+---
+
+Unit tests run a made-up scene that moves a lift and a player, waits, sets a level change and gives the camera back: skipped, it is
+hurried until the camera is given back and ends as the unskipped one does; asked again it goes on at its own speed; a scene that is
+lost is no longer hurried; and it goes at most a hundred times as fast. Drives play an opening skipped and unskipped and compare where
+the player and characters stand and what the objectives are.
```
