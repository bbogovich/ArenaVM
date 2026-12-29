---
id: SCR-EF-03.CR-1
target: SCR-EF-03
kind: revision
version: pending
date: 2026-12-29
issue: "#70"
summary: "as built (#70): a script's films are shown, with their fades, and skipped"
pins: [definition@0.6.1]
from: b67d971a15c9
to: 0d07750d0f5a
---

## Clauses

@ meta.status
- draft
+ active
@ meta.mockup
- ~
+ none — only the film's own picture on black; the app draws nothing of its own
@ meta.serves
- ~
+ [F-EF-2]
@ meta.reverse_engineered
- ~
+ true
@ E1 replace
- TODO element | content source | behaviour
+ picture | the film a level's script plays | as large as the window allows in its own shape, black around it
@ S1 replace
- state TODO: condition → what is shown
+ from black: the first picture grows bright over a second, without sound, if the script asks for it
@ S2 insert after S1
+ playing: the pictures and their sound; the level stands still, nothing else is drawn
@ S3 insert after S2
+ to black: the last picture grows dark over a second, if the script asks for it
@ I1 replace
- entry: TODO
+ entry: a level's script plays a film
@ I2 insert after I1
+ the film's end → the level goes on where it stood
@ I3 insert after I2
+ Escape or the controller's Start, once 1.2 seconds have passed → the same, at once
@ A1 insert after I3
+ keyboard and controller

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1 +1,2 @@
-TODO — what this screen is for.
+Shown by the first Elite Force where a level's script plays one of the game's films. No hint names the key that skips it, as with
+scenes. A film that can't be read is not shown, and the level goes on.
```
