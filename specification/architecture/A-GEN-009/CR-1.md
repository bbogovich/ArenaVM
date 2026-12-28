---
id: A-GEN-009.CR-1
target: A-GEN-009
kind: correction
version: 0.3.3
date: 2026-12-28
issue: "#29"
summary: "as built (#29): a named data folder that is missing fails the gate, and the engine gets full paths"
from: 3fc2bd82a449
to: 7beca2fa1ef5
---

## Clauses

@ K3 insert after K2
+ The gate MUST fail before it builds or checks anything when a variable names a data folder that is not there, and
+ name the variable and the folder.
@ K4 insert after K3
+ The gate MUST give the engine each data folder as a full path.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,3 +1,7 @@
-The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. The gate runs
-`tools/test_check_boundaries.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
+The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. A
+default that is not there means the player does not have that game, so its checks are skipped; a named one that is not
+there is a mistake. A relative name is taken from the folder the gate is started in. The engine enters its home folder
+before it opens the data, so it is given full paths. `tools/test_check.py` checks all of this without game data.
+
+The gate runs `tools/test_check_boundaries.py` and `tools/test_check.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
 `package_windows.py` and the Windows setup are inherited from Looking Glass.
```
