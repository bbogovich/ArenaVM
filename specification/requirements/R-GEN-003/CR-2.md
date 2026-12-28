---
id: R-GEN-003.CR-2
target: R-GEN-003
kind: correction
version: 0.4.5
date: 2026-12-28
issue: "#4"
summary: "as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired"
from: 25686f798b8d
to: bc5e1f751ff1
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -7,3 +7,5 @@
 `sh scripts/check.sh` with all three games' data: the unit tests, the boundary check, the map loads, Elite Force II's
-save check and visit checks, and Alice's `--validate-all`. The gate does not run the real game loop (`viewer::run`): a
+save check and visit checks, and Alice's `--validate-all` with her quick headless checks. `sh scripts/check.sh alice`
+runs every Alice check not listed as known to fail, and `tools/alice_hashes.py` compares her level hashes with a
+baseline kept outside the repository. The gate does not run the real game loop (`viewer::run`): a
 change to the loop, collision, doors or Use is also checked by replaying the recorded routes, and a change to rendering
```
