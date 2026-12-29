---
id: SCR-EF-05.CR-2
target: SCR-EF-05
kind: revision
version: 0.1.18
date: 2026-12-29
issue: 103
summary: The mouse speed label sits above its bar, in the column the keys walk (#103)
pins: [definition@0.6.1]
from: b8b0322796bf
to: 67bc0aae8d02
---

## Clauses

(none)

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -22,3 +22,4 @@
       Text("ALWAYS RUN  [x]")
-      Text("MOUSE SPEED  ----o-----")
+      Text("MOUSE SPEED")
+      Text("----o-----")
       Text("VIDEO")
```
