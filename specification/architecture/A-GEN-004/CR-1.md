---
id: A-GEN-004.CR-1
target: A-GEN-004
kind: correction
version: 0.4.4
date: 2026-12-28
issue: "#31"
summary: "as built (#31): a game declares what its solids do differently (collision::Rules)"
from: 093ba584e47a
to: 3151a0b01552
---

## Clauses

@ P4 insert after P3
+ provides: `collision::Rules`, what a game declares its solids do differently (`src/collision.rs`, `Rules::collision`)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,3 @@
-The same collision answers the player, characters and shots. What each stops is described on the implementation site's
+The same collision answers the player, characters and shots. Where a game's solids behave differently, such as Alice's
+curved patches that stop a body from both sides, the game declares it and the code reads it once, when a world is built. What each stops is described on the implementation site's
 collision and movement page.
```
