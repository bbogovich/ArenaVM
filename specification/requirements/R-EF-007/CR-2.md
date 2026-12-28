---
id: R-EF-007.CR-2
target: R-EF-007
kind: correction
version: pending
date: 2026-12-28
issue: "#43"
summary: "as built (#43): four files the tables name are missing from the data"
from: 1771f59f4caa
to: b4636a778502
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,3 @@
 
-Unit tests read made-up weapon and item tables; a census of the real ones finds every model and sound.
+Unit tests read made-up weapon and item tables; a census of the real ones finds every model and
+sound but four that the data itself lacks.
```
