---
id: R-EF-003.CR-2
target: R-EF-003
kind: correction
version: 0.10.10
date: 2026-12-29
issue: "#50"
summary: "as built (#50): placed models are solid, break and are used, and turrets and cargo barrels are drawn"
from: e08178866c8a
to: 94b3415462ea
---

## Clauses

@ C4 insert after C3
+ A placed model that its map gives a box to stand in the way MUST stop the player and shots.
@ C5 insert after C4
+ A placed model that is used or broken MUST show the version the data has for that, and MUST set
+ off what the map ties to it.
@ C6 insert after C5
+ A saved game MUST keep which placed models are used or broken.
@ C7 insert after C6
+ A turret and a cargo barrel, which name no model, MUST draw with the game's own.
@ V2 insert after V1
+ The player or a shot goes through a model that should be solid, or a broken one looks whole.

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,7 @@
+---
+id: TC-4
+title: Solid placed models
+verifies: [C4]
+---
+
+A unit test meets a made-up game's placed models with a body and a shot; the drive `breakables.drive` walks into a barrel.
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,8 @@
+---
+id: TC-5
+title: Broken placed models
+verifies: [C5]
+---
+
+Unit tests break a placed model by harm and by a neighbour's blast, once only, and read what a map's flags mean; the drive
+shoots the barrel and walks through where it stood; captures before and after are looked at.
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,8 @@
+---
+id: TC-6
+title: What use and breaking set off
+verifies: [C5]
+---
+
+Unit tests use a placed model, which breaks or changes, and see its targets go off and its pain, death and use scripts run,
+once each.
--- /dev/null
+++ b/TC-7.md
@@ -0,0 +1,7 @@
+---
+id: TC-7
+title: Saved placed models
+verifies: [C6]
+---
+
+A unit test saves a level with a broken, a used and a hurt model, and finds all three so in the level loaded from it.
--- /dev/null
+++ b/TC-8.md
@@ -0,0 +1,7 @@
+---
+id: TC-8
+title: Turrets and cargo barrels
+verifies: [C7]
+---
+
+A unit test says which models each has and where; captures of a level with each are looked at.
--- a/prose.md
+++ b/prose.md
@@ -5,3 +5,4 @@
 
-**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it.
+**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it; the player or
+a shot goes through one that should be solid; or a broken one looks whole.
 
@@ -11 +12,7 @@
 Placed models take the light the map keeps for things that aren't part of it.
+
+A `misc_model_breakable`'s spawn flags and keys say whether it is solid, can be harmed or used, and what is left of it: its
+version named `_d1`, or nothing. One that use changes would show a version named `_u1`, which no map asks for and the data
+doesn't have. The stations always stand in the way. A turret is drawn in three parts and stops nothing yet. The meanings
+were read from the game's program without running it. Assumed: which of three barrels stands where, that a barrel set off
+breaks, that a turret's arm and head look the way its base is turned. An explosion and flying pieces aren't drawn.
```
