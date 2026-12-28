---
id: A-GEN-009.CR-4
target: A-GEN-009
kind: revision
version: 0.4.8
date: 2026-12-28
issue: "#34"
summary: "As built (#34): the gate also checks shared code for names of one game's data"
from: c25bdd07f5b6
to: 9ff3d96a26bc
---

## Clauses

@ P1 edit
~ provides: the project's gate, `scripts/check.sh`: unit tests, the boundary [-check-]{+and name checks+} and, where each game's data{+
~ is+} [-is
~ -]found, its game checks; `scripts/check.sh alice`: every Alice check not listed as known to fail
@ P2 replace
- provides: the boundary check, which fails on any shared file naming a game (`tools/check_boundaries.py`)
+ provides: the boundary check, which fails on any shared file naming a game (`tools/check_boundaries.py`), and the name check, which fails on a new name of one game's data in shared code and
+ compares only where all three games' data is found (`tools/check_names.py`)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -5,3 +5,3 @@
 
-The gate runs `tools/test_check_boundaries.py` and `tools/test_check.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
+The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py` and `tools/test_check.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
 `package_windows.py` and the Windows setup are inherited from Looking Glass.
```
