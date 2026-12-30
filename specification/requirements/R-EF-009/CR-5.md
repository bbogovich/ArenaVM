---
id: R-EF-009.CR-5
target: R-EF-009
kind: revision
version: pending
date: 2026-12-30
issue: "#112"
summary: "as built (#112): the floating Etherian mines of stasis1 to stasis3"
from: e75c5d21618d
to: a6970ce2897e
---

## Clauses

@ C14 insert after C13
+ A mine the maps float MUST drift by its place, go after one of the Starfleet who comes near, and go off when
+ touched or shot, harming those round it.

## Files

```diff
--- /dev/null
+++ b/TC-8.md
@@ -0,0 +1,9 @@
+---
+id: TC-8
+title: The floating mines
+verifies: [C14]
+---
+
+Unit tests in `src/games/ef1/mines_tests.rs` (a mine drifts by its place; it goes after a player who comes near
+and goes off on him, and leaves one too far from its place; shot, it goes off a moment later and sets off the one
+by it; the Etherians do not set their mines off).
```
