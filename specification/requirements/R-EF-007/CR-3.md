---
id: R-EF-007.CR-3
target: R-EF-007
kind: revision
version: pending
date: 2026-12-29
issue: "#54"
summary: "as built (#54): the photon burst's second shot seeks, the scope zooms as the game's does, stations that run out show their used-up model, and level scripts set armour and the weapon held"
from: b4636a778502
to: 99b012bdd03c
---

## Clauses

@ meta.design
- ~
+ [SCR-EF-01.E8]
@ meta.reverse_engineered
- ~
+ true
@ C9 insert after C8
+ The photon burst's second shot MUST look for a living character ahead of it, turn toward the one
+ it finds, and go on unguided once that one is dead.
@ C10 insert after C9
+ `+zoom` held MUST close the view in to no nearer than 5 degrees under the game's scope, released
+ MUST keep the view as close as it came, and pressed again MUST leave it.
@ C11 insert after C10
+ A console that has nothing left MUST show its used-up model, where the game has one.
@ C12 insert after C11
+ A level script's `SET_ARMOR` and `SET_WEAPON` MUST set the player's armour and the weapon in
+ their hands.

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,8 @@
+---
+id: TC-3
+title: Script
+verifies: [C12]
+---
+
+Unit tests in `src/games/ef1/script_arms/tests.rs`: a weapon named is given, filled and taken out;
+`WP_NONE` and `drop` empty the hands; armour is set.
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,8 @@
+---
+id: TC-4
+title: Scope
+verifies: [C10]
+---
+
+Unit tests in `src/games/ef1/zoom/tests.rs`: the view closes in while held, stays when released, leaves
+on the next press, goes no nearer than 5 degrees, and the scope is drawn only while zoomed.
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,8 @@
+---
+id: TC-5
+title: Used-up consoles
+verifies: [C11]
+---
+
+A unit test in `src/games/ef1/arms_tests.rs`: a console and a crystal station show their used-up
+versions once emptied.
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,8 @@
+---
+id: TC-6
+title: Seeking shot
+verifies: [C9]
+---
+
+Unit tests in `src/arena/script/homing.rs`: it finds a character a little to one side and hits them,
+looks only ahead, follows one who moves and goes straight on when they die.
--- a/prose.md
+++ b/prose.md
@@ -5 +5,4 @@
 **Verification.** It fails when a weapon can't be fired or restocked.
+
+The times and distances of the seeking shot, and how fast and how far the scope closes, are read from the
+game's program. That the seeking shot's sideways step is taken level is assumed.
```
