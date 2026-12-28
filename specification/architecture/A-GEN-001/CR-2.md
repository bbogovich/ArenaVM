---
id: A-GEN-001.CR-2
target: A-GEN-001
kind: correction
version: 0.4.5
date: 2026-12-28
issue: "#4"
summary: "as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired"
from: 2ab00fbfc57e
to: 89c8e4c33669
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,3 +1,3 @@
 The boundary between the games. A game is a folder of `src/games/` that declares a `Profile`; shared code asks the active
-one and names no game, except for what `tools/boundary_offenders.py` still lists. A world holds its own pointer to the
+one and names no game. A world holds its own pointer to the
 rules, so tests can run the shared loop with a game that declares nothing. Before anything is activated, `active` gives
```
