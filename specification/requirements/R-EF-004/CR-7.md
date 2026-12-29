---
id: R-EF-004.CR-7
target: R-EF-004
kind: revision
version: pending
date: 2026-12-29
issue: "#76"
summary: "as built (#76, #77): Elite Force's doors turn by script, wait their delay and fire their targets, and a trigger fires its target2"
from: c7aee6fb7368
to: 800a85332cf5
---

## Clauses

@ C14 insert after C13
+ A door a script turns MUST turn about its own point, solid where it is drawn.
@ C15 insert after C14
+ A door MUST fire its `target` as it starts to open from shut, its `opentarget` as it gets open and its `closetarget` as it gets shut; only the first door of a team has a `target` that counts.
@ C16 insert after C15
+ A trigger with a `target2` MUST fire it once nobody has touched it for `speed` seconds, 1 if unset, and do nothing more until then.
@ C17 insert after C16
+ A door with a `delay` MUST wait that many whole seconds, the team's first door's, after it is last called before it opens from shut.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change, or a {+script's turn leaves a door as it was, or a door or a trigger doesn't fire what its keys name as it opens, shuts or is left alone, or a delayed door opens at once, or a +}door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.

## Files

```diff
--- /dev/null
+++ b/TC-10.md
@@ -0,0 +1,8 @@
+---
+id: TC-10
+title: A trigger left alone
+verifies: [C16]
+---
+
+A unit test stands in a made-up trigger with a `target2` and steps out: it is fired a second later and not before, and the trigger
+answers again after.
--- /dev/null
+++ b/TC-11.md
@@ -0,0 +1,8 @@
+---
+id: TC-11
+title: A delayed door
+verifies: [C17]
+---
+
+Unit tests check that `delay` is read as whole seconds from a team's first door, and that a delayed door starts its seconds after it
+is last called.
--- /dev/null
+++ b/TC-8.md
@@ -0,0 +1,8 @@
+---
+id: TC-8
+title: A turned door
+verifies: [C14]
+---
+
+Unit tests have a made-up script turn a door and check it stands turned about its own point, and that a turned door's solid shape
+is where it is turned to. An unseen play of `voy7` opens the crew member's locker, seen in a capture.
--- /dev/null
+++ b/TC-9.md
@@ -0,0 +1,8 @@
+---
+id: TC-9
+title: What a door fires
+verifies: [C15]
+---
+
+A unit test fires a made-up team of doors and reports each leaf opening and shutting: nothing goes off on the firing itself, the
+first door's `target` alone as it starts, then `opentarget` and `closetarget`.
--- a/prose.md
+++ b/prose.md
@@ -29,5 +29,13 @@
 that spawnflag 32's security clearance is never held is assumed, as is that a name on any door of a team counts for all of it. Opening
-doors aren't held up by anyone, and a door's `delay`, `health`, `target`, `opentarget` and `closetarget` keys are not read. A counter's
-`bouncecount` isn't read by the game either, and no map has a `trigger_hurt` with `wait` below 0. A `trigger_multiple`'s `target2` and a
-door a script turns are still not done.
+doors aren't held up by anyone. A counter's
+`bouncecount` isn't read by the game either, and no map has a `trigger_hurt` with `wait` below 0.
+
+As built (#76, #77), a script's turn of a door turns its solid shape and what is drawn alike. A door's `target` is its team's first
+door's and is fired only as it opens from shut; `opentarget` and `closetarget` are fired by each leaf that has them. A `delay` is
+whole seconds (`.5` is none) and every call begins it again, so a delayed door with a volume of its own opens only that long after
+the volume is left. A `trigger_multiple` with a `target2` takes no notice of `wait`, and any touch while it waits puts it off; here
+a touch counts only where the trigger would count it (facing its way, or at it for one worked with the use key), where the game
+counts any. These rules are read from the game's library, not seen in the game. No door of any map has `health`, so it is not read;
+only the tour's maps have a door with spawnflag 32. The target of `_holodeck_proton`'s lift trigger is the lift; `forge5`'s
+`target2` names nothing in the map.
 
@@ -35,2 +43,3 @@
 elsewhere than its script says, or a script stops
-for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change. It also fails when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.
+for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change. It also fails when a script's turn leaves a door as it was, when a door or a trigger doesn't fire what its keys name as it opens,
+shuts or is left alone, when a delayed door opens at once, when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.
```
