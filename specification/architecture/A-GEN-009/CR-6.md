---
id: A-GEN-009.CR-6
target: A-GEN-009
kind: correction
version: 0.6.0
date: 2026-12-28
issue: "#6"
summary: "as built (#6): Elite Force's own package; its walk check and the app builder's test run in the gate"
from: 46a58e1b99e0
to: 57d779f46de2
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -5,3 +5,7 @@
 
-The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py` and `tools/test_check.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
+Elite Force's checks are its maps check and its walk check, which fails when fewer than 92 of the 104 maps give the
+player footing. The app builder makes an app for `ef2`, `ef`, `alice` or `q3`.
+
+The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py`, `tools/test_check.py` and
+`tools/test_build_bundle.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
 `package_windows.py` and the Windows setup are inherited from Looking Glass.
```
