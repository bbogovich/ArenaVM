---
id: F-GEN-1.CR-1
target: F-GEN-1
kind: clarification
version: 0.3.1
date: 2026-12-28
issue: "#15"
summary: "Definition audit (#15): criteria and wording brought in line with what is built"
from: 008be6565319
to: e4cf3935217d
---

## Clauses

@ AC2 replace
- Removing one game's package leaves shared code that names nothing from it.
+ The gate's boundary check passes with an empty list of exceptions: no shared source file names a game's package,
+ apart from the entry point's one call that starts a game with code of its own.
@ AC3 insert after AC2
+ Moving a rule into a game's package changes nothing in how that game plays, looks or saves: the gate and the
+ recorded routes pass as they did before.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,5 +1,7 @@
-**Problem.** Alice's code is still called from about 20 shared files, and the shared game loop calls Elite Force II's
-rules directly, so a third game would run with rules that aren't its own.
+**Problem.** The engine was written for one game and then given a second. A case for one game left in shared code is a
+rule a third game would run without having asked for it.
 
-**Change.** Each game declares what differs; shared code asks the active game. The developer: "important to keep the
-supported games safely separated so not optional" (SRC-2).
+**Change.** Each game declares what differs, and shared code asks the active game. Elite Force II's rules are out of
+the shared game loop (#5). The gate counts what is left and lets the count only go down: on 28 December 2026, 112
+namings in 20 shared files (#2 to #4). The developer: "important to keep the supported games safely separated so not
+optional" (SRC-2).
```
