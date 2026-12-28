---
id: A-ALICE-001.CR-1
target: A-ALICE-001
kind: correction
version: 0.4.5
date: 2026-12-28
issue: "#4"
summary: "as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired"
from: 0f12c13c1336
to: 4adf41f268f1
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-Alice's gameplay is the Looking Glass contributors' work, moved into one package. Shared files still call into it
-(#2 to #4). Her level notes are in `docs/games/alice/`.
+Alice's gameplay is the Looking Glass contributors' work, moved into one package. No shared file names it; `src/main.rs`
+calls its `run`. Her level notes are in `docs/games/alice/`.
```
