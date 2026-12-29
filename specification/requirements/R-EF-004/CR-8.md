---
id: R-EF-004.CR-8
target: R-EF-004
kind: correction
version: 0.10.20
date: 2026-12-29
issue: "#76"
summary: a door turned by a script is no longer skipped (#76)
from: 800a85332cf5
to: 15cfc94a39ce
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -13,3 +13,3 @@
 speakers, a trigger's facing flag, `trigger_hurt`'s keys, a counter's `target2` and a `func_usable`'s hand use, wait and health do as the
-maps' keys say. A door turned by a script is still reported and skipped. The hand and the facing are asked of the player only, and the
+maps' keys say. The hand and the facing are asked of the player only, and the
 brushes marked for the hand name nothing to run.
```
