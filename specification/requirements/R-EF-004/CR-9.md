---
id: R-EF-004.CR-9
target: R-EF-004
kind: correction
version: pending
date: 2026-12-29
issue: "#84"
summary: "as built (#84): a scene shown by a script's camera can be skipped; it is run fast and unheard until the camera is given back"
from: 15cfc94a39ce
to: fbf3baf2ece6
---

## Clauses

@ C18 insert after C17
+ Skipping a scene shown by a script's camera MUST run it fast and unheard until the camera is given back, leaving the player, characters, movers, objectives and any level change as the unskipped scene would.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change, or a script's turn leaves a door as it was, or a door or a trigger doesn't fire what its keys name as it opens, shuts or is left alone, or a delayed door opens at once, or a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by [-itself.-]{+itself, or a skipped scene ends otherwise than the unskipped one.+}

## Files

```diff
--- /dev/null
+++ b/TC-12.md
@@ -0,0 +1,10 @@
+---
+id: TC-12
+title: A scene skipped
+verifies: [C18]
+---
+
+Unit tests run a made-up scene that moves a lift and a player, waits, sets a level change and gives the camera back: skipped, it is
+hurried until the camera is given back and ends as the unskipped one does; asked again it goes on at its own speed; a scene that is
+lost is no longer hurried; and it goes at most a hundred times as fast. Drives play the openings of `borg1` and `voy5` skipped and
+unskipped and compare where the player and characters stand and what the objectives are.
--- a/prose.md
+++ b/prose.md
@@ -41,2 +41,7 @@
 
+As built (#84), Esc, a controller's Start or a drive's `skip` runs a scene fast, and once more sets it back to its own speed. The
+game does so on one of the player's buttons (probably Use, assumed), and neither plays nor waits for the voices of the skipped
+part; here they are waited for, in the fast time, so that the end is the unskipped scene's. Characters on an endless round are
+elsewhere on it, as the scene lasts a fraction of a second longer in its own time. Read from the game's library, not seen in the game.
+
 **Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
@@ -44,2 +49,2 @@
 for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change. It also fails when a script's turn leaves a door as it was, when a door or a trigger doesn't fire what its keys name as it opens,
-shuts or is left alone, when a delayed door opens at once, when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.
+shuts or is left alone, when a delayed door opens at once, when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself. It fails too when a skipped scene ends otherwise than the unskipped one.
```
