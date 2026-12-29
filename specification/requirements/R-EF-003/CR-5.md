---
id: R-EF-003.CR-5
target: R-EF-003
kind: revision
version: pending
date: 2026-12-29
issue: "#90"
summary: "#90, #91: breakable brushes break and throw pieces (C9), a turret's shot drawn from the data's images (C10)"
from: 9c4899f367aa
to: 015374717596
---

## Clauses

@ C9 insert after C8
+ A breakable brush MUST break when its health is spent or something sets it off, MUST set off its targets, and
+ MUST throw the pieces of its material and size.
@ C10 insert after C9
+ A turret's shot MUST be drawn from the images the game's data names for that weapon.
@ V4 insert after V3
+ A breakable brush stays whole, or goes without setting off its targets or throwing anything.
@ V5 insert after V4
+ A turret's shot is drawn as a plain disc.

## Files

```diff
--- /dev/null
+++ b/TC-10.md
@@ -0,0 +1,8 @@
+---
+id: TC-10
+title: A brush that breaks
+verifies: [C9]
+---
+
+A unit test spends a brush's health or sets it off: it is gone, its targets are set off and it has thrown its
+pieces; a capture of a brush breaking is looked at.
--- /dev/null
+++ b/TC-11.md
@@ -0,0 +1,8 @@
+---
+id: TC-11
+title: What a brush throws
+verifies: [C9]
+---
+
+A unit test says the pieces each material gives, their size and number by the size of the brush, and that they
+fly away from who broke it.
--- /dev/null
+++ b/TC-12.md
@@ -0,0 +1,7 @@
+---
+id: TC-12
+title: A turret's shot
+verifies: [C10]
+---
+
+A unit test says which images each make of turret's shot has; a capture of a shot in flight is looked at.
--- a/prose.md
+++ b/prose.md
@@ -22 +22,10 @@
 that a barrel only explodes.
+
+A `func_breakable` is gone when its health is spent (10 where its map gives none) or something sets it off. It sets off
+its targets, does the harm its map gives round it, and throws chunks of its `material`, more and larger the larger it
+is, away from whoever broke it; material 2 gives only sparks. What its spawn flags mean was worked out from how the maps
+use them. Assumed: the flags, the health without a key, and the number, size and speed of the chunks.
+
+A turret's shot is drawn from the images the game's program names for its make: sprites made anew each frame and a tail
+back along its flight. They were read without running it. Assumed: how sizes and brightness that the program picks at
+random spread between frames.
```
