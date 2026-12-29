---
id: R-EF-010.CR-1
target: R-EF-010
kind: revision
version: pending
date: 2026-12-29
issue: "#87"
summary: "#87: the crew fight turrets (C6); turrets are heard turning and their barrels move (C7)"
from: f1d188585c52
to: 8ebe3262fce8
---

## Clauses

@ C6 insert after C5
+ Those whose side is against a turret that is on MUST take it for an enemy and fight it.
@ C7 insert after C6
+ A turret MUST be heard turning, coming to rest and searching as the game's data has it, and its barrels, where its
+ model has any that move, MUST move as it fires.
@ V3 insert after V2
+ A character stands by while a turret fires on them, or a turret turns silently or fires with still barrels.

## Files

```diff
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,8 @@
+---
+id: TC-5
+title: The crew fight turrets
+verifies: [C6]
+---
+
+A unit test finds a character with a weapon taking a turret that is on for its enemy and firing on it; a play
+with one of the crew set before a turret is looked at.
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,7 @@
+---
+id: TC-6
+title: Turrets heard turning
+verifies: [C7]
+---
+
+A unit test hears a turret turn, come to rest and search.
--- /dev/null
+++ b/TC-7.md
@@ -0,0 +1,8 @@
+---
+id: TC-7
+title: Barrels that move
+verifies: [C7]
+---
+
+A unit test finds each round of firing playing the head's animation once; a capture of a turret firing is
+looked at.
--- a/prose.md
+++ b/prose.md
@@ -5,3 +5,4 @@
 **Verification.** It fails when: a turret stands idle before the player; a switched off or broken one fires; its shots
-pass through the player or the walls; or it can't be broken.
+pass through the player or the walls; it can't be broken; a character stands by while it fires on them; or it
+turns silently or fires with still barrels.
 
@@ -12,3 +13,6 @@
 read from the game's program without running it. Assumed: that a turret aims only at the player and characters, how much
-a Forge shot harms (3), where the muzzle is, and that harm to the base counts as harm to the head. There is no
-explosion picture, barrel animation or sound of the turret moving.
+a Forge shot harms (3), where the muzzle is, and that harm to the base counts as harm to the head.
+
+Characters against a turret that is on see and fight it as they do anyone else; one that is switched off is let be
+(assumed). A turret sounds as it starts and stops turning and, holding an enemy it has no shot at, once a second. The
+Dreadnought's head has barrels that move, in turn, played once for each round; the Forge's has none.
```
