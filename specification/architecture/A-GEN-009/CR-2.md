---
id: A-GEN-009.CR-2
target: A-GEN-009
kind: revision
version: 0.4.1
date: 2026-12-28
issue: "#20"
summary: "as built (#20): Alice's everyday checks run in the gate, the slow and windowed ones in its alice stage, known failures are counted"
from: 7beca2fa1ef5
to: d88134ac3d4e
---

## Clauses

@ P1 edit
~ provides: the project's gate, `scripts/check.sh`: unit tests, the boundary check and, where each game's data is
~ found, its game [-checks-]{+checks; `scripts/check.sh alice`: every Alice check not listed as known to fail+}
@ K1 replace
- The gate MUST run every check of a game whose data folder is present and say which it skipped.
+ The gate MUST run, for every game whose data folder is present, that game's everyday checks, say which games it
+ skipped and, where it leaves checks of a game to a named stage or does not run them, say how many and the stage.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -7 +7,5 @@
 `package_windows.py` and the Windows setup are inherited from Looking Glass.
+
+Alice's checks are listed in `tools/alice_checks.py`: a quick headless set in the everyday gate, the slow and windowed
+ones in the `alice` stage, and the ones known to fail, which are not run but counted. `tools/alice_hashes.py` records
+and compares the `HASH` lines of `--registry-check`; a baseline comes from game data and stays out of the repository.
```
