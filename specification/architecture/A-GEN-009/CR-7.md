---
id: A-GEN-009.CR-7
target: A-GEN-009
kind: correction
version: pending
date: 2026-12-29
issue: "#59"
summary: "as built (#59): tools/build_macos.py is removed; build_bundle.py makes the apps"
from: 57d779f46de2
to: 2e8ba3f512e0
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -9,4 +9,4 @@
 The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py`, `tools/test_check.py` and
-`tools/test_build_bundle.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
-`package_windows.py` and the Windows setup are inherited from Looking Glass.
+`tools/test_build_bundle.py`; the other Python tests in `tools/` are not part of it. `package_windows.py` and the Windows setup are
+inherited from Looking Glass.
 
```
