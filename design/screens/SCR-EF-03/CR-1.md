---
id: SCR-EF-03.CR-1
target: SCR-EF-03
kind: revision
version: 0.1.14
date: 2026-12-29
issue: "#94"
summary: "as built (#94): the start film eflogo plays once at a player's start before the list of maps (not for --map, a save or a counted run unless ARENAVM_FILMS=1); New Game plays no film; intro.bik is the scripts' (#70); film fades are kept over a level change and in a save"
pins: [definition@0.6.1]
from: 0d07750d0f5a
to: 3fd5f0d2912c
---

## Clauses

@ E1 edit
~ picture | the film{+ the game shows as it starts, or+} a level's script plays | as large as the window allows in its own shape, black around it
@ I1 edit
~ entry: a level's script plays a [-film-]{+film, or the game starts (before its menu or list of maps)+}
@ I2 edit
~ the film's end → the level goes on where it [-stood-]{+stood; after the start film, the menu or list of maps+}

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-Shown by the first Elite Force where a level's script plays one of the game's films. No hint names the key that skips it, as with
-scenes. A film that can't be read is not shown, and the level goes on.
+Shown by the first Elite Force as a player starts it, and where a level's script plays one of the game's films. No hint names the key that skips it, as with
+scenes. A film that can't be read is not shown, and the game goes on.
```
