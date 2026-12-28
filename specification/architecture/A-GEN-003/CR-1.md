---
id: A-GEN-003.CR-1
target: A-GEN-003
kind: revision
version: 0.4.3
date: 2026-12-28
issue: "#3"
summary: "as built (#3): each game declares how its world is drawn; the renderer names no game"
from: ef3c0eafdf88
to: 437dd8abb084
---

## Clauses

@ P3 insert after P2
+ provides: `Drawing`, what a game declares it does differently when its world is drawn (`src/render/drawing.rs`,
+ `Rules::drawing`)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-One renderer serves both game paths. Alice's cases still named inside it are counted by the boundary check (#3).
+One renderer serves both game paths. The renderer names no game: each one declares its differences in `Rules::drawing`.
 See the implementation site's rendering page.
```
