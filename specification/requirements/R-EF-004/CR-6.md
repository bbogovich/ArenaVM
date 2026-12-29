---
id: R-EF-004.CR-6
target: R-EF-004
kind: revision
version: 0.10.17
date: 2026-12-29
issue: "#71"
summary: "as built (#71): Elite Force's doors open on approach, with this game's speed, wait, flags and harm"
from: d1737739d404
to: c7aee6fb7368
---

## Clauses

@ C11 insert after C10
+ A door that nothing else opens (none of its team named or shot open, and none left to the player's Use) MUST open for the player or a character who walks up to it, through one volume round the whole team, and a locked one MUST stay shut.
@ C12 insert after C11
+ A door's speed, wait, damage and flags, one that starts open among them, MUST be this game's.
@ C13 insert after C12
+ A door opened on approach that shuts on someone MUST harm them by its damage and open again, unless its flags make it a crusher.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level [-change.-]{+change, or a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.+}

## Files

```diff
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,10 @@
+---
+id: TC-5
+title: Opening on approach
+verifies: [C11]
+---
+
+Unit tests set up made-up doors: a team no door of which is named or shot open has one volume 120 units out on each side of its thin
+way, and a named team has none; whoever touches the volume opens the door and nobody outside it does; a door that asks for heading takes
+one going at it within 72 units, or within 32 whichever way; a locked one stays shut and an open one stays so while someone is there.
+Unseen plays of the tutorial and `scav2` walk through several such doors, seen open in captures.
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,8 @@
+---
+id: TC-6
+title: Speed, wait and flags
+verifies: [C12]
+---
+
+Unit tests set up made-up doors and check the speed and wait with and without their keys, what each flag does, and that one that starts
+open stands where the engine calls it shut and opens back to where the map drew it.
--- /dev/null
+++ b/TC-7.md
@@ -0,0 +1,7 @@
+---
+id: TC-7
+title: Shutting on someone
+verifies: [C13]
+---
+
+A unit test shuts a door on someone: it harms them and opens again; a crusher goes on and harms them again a beat later.
--- a/prose.md
+++ b/prose.md
@@ -24,4 +24,13 @@
 
+As built (#71), a door none of whose team has a `targetname` or health, and without spawnflag 128, opens for the player or a walking
+character who touches the volume round its team (120 units each side of the thin way). With spawnflag 16 it opens only for one within
+72 units of its middle who is going at it, or within 32. Speed is 400 and wait 2 s unless keyed (0 is 2, below 0 stays open; spawnflag
+8 stays open), damage 2; spawnflag 1 starts open, 4 crushes, 32 is locked. These are read from the game's library, not seen in the game;
+that spawnflag 32's security clearance is never held is assumed, as is that a name on any door of a team counts for all of it. Opening
+doors aren't held up by anyone, and a door's `delay`, `health`, `target`, `opentarget` and `closetarget` keys are not read. A counter's
+`bouncecount` isn't read by the game either, and no map has a `trigger_hurt` with `wait` below 0. A `trigger_multiple`'s `target2` and a
+door a script turns are still not done.
+
 **Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
 elsewhere than its script says, or a script stops
-for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change.
+for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change. It also fails when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself.
```
