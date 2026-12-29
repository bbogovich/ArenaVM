---
id: R-EF-009.CR-2
target: R-EF-009
kind: revision
version: 0.11.13
date: 2026-12-29
issue: "#97"
summary: TC-5 verifies that the first Elite Force's own menu starts the campaign, saves, loads and leaves (#97)
from: 227d444a286f
to: 5bb12d1d3d13
---

## Clauses

(none)

## Files

```diff
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,7 @@
+---
+id: TC-5
+title: The game's own menu
+verifies: [C1]
+---
+
+The menu built for Elite Force has New Game, which asks the skill and starts borg1 on it, the screens of saved games, and in play Resume, Save and Load; no button on any of its screens leads nowhere.
```
