---
id: R-EF-004.CR-2
target: R-EF-004
kind: correction
version: pending
date: 2026-12-29
issue: "#56"
summary: "As built (#56): cameras go along tracks, keep their distance and fly recorded flights; a scene can be saved"
from: cc4309627215
to: 9860731d6c0f
---

## Clauses

@ C6 insert after C5
+ A scene's camera MUST go along the track, keep the distance and fly the recorded flight its script names, and a thing given a recorded flight MUST move and turn as recorded.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a {+scene is shown from elsewhere than its script says, or a +}script stops for good at a wait or after a load.

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -3,5 +3,7 @@
 title: Running
-verifies: [C2, C3, C4, C5]
+verifies: [C2, C3, C4, C5, C6]
 ---
 
-Unit tests run small made-up scripts, one of them saved and loaded half way; the tutorial's first scripted events are played unseen.
+Unit tests run small made-up scripts, one of them saved and loaded half way; a camera's track,
+distance and flight are among them, each saved and loaded on its way. The tutorial's first scripted events and the scenes of
+`borg1`, `dn4`, `forge2`, `holodeck` and `voy5` whose cameras are led or flown are played unseen.
--- a/prose.md
+++ b/prose.md
@@ -7,3 +7,8 @@
 
-**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a script stops
+As built (#56), cameras also go along tracks of the map's corners, keep their distance on them and fly recorded flights (`.rof` files);
+things fly recorded flights too. One flight a script names, `forgeboss/roff/seed_falling1`, isn't in the game's data: it is said
+and passed over.
+
+**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
+elsewhere than its script says, or a script stops
 for good at a wait or after a load.
```
