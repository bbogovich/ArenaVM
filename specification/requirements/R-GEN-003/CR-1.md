---
id: R-GEN-003.CR-1
target: R-GEN-003
kind: clarification
version: 0.3.2
date: 2026-12-28
issue: "#15"
summary: "Specification audit (#15): test case names the tests and checks that exist"
from: 52e094423ad4
to: 25686f798b8d
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,5 @@
 
-`sh scripts/check.sh` with all three games' data; recorded routes replayed when collision, doors or Use were touched; captures of three Alice levels compared when rendering was.
+`sh scripts/check.sh` with all three games' data: the unit tests, the boundary check, the map loads, Elite Force II's
+save check and visit checks, and Alice's `--validate-all`. The gate does not run the real game loop (`viewer::run`): a
+change to the loop, collision, doors or Use is also checked by replaying the recorded routes, and a change to rendering
+by comparing captures of three Alice levels.
```
