---
id: R-GEN-005.CR-1
target: R-GEN-005
kind: revision
version: pending
date: 2026-12-28
issue: 30
summary: "as built (#30): one set-up window for every game"
from: ae14c76dc7ae
to: 535234c26efd
---

## Clauses

@ meta.design
- [DLG-GEN-01]
+ [SCR-GEN-04, DLG-GEN-01]
@ C5 edit
~ When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST [-ask-]{+open+}
~ [-for-]{+setup+} [-the folder,-]{+(R-GEN-007),+} and MUST end with "No game folder was chosen." if [-none-]{+setup+} is [-chosen.-]{+left without one.+}

## Files

```diff
--- a/TC-M1.md
+++ b/TC-M1.md
@@ -7,2 +7,2 @@
 Manual; no automated test (see the audit's test issue). Point `--data` at a folder with `base` folders below it; run
-`--list` with each game's data; open an app built with `--no-data` and cancel the chooser.
+`--list` with each game's data; open an app built with `--no-data` and quit setup.
--- a/prose.md
+++ b/prose.md
@@ -6,3 +6,3 @@
 - The engine MUST choose the game from the format of the data's first map: `FAKK` Alice, `EF2!` Elite Force II, `IBSP` the Quake III family; it MUST refuse any other.
-- When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST ask for the folder, and MUST end with "No game folder was chosen." if none is chosen.
+- When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST open setup (R-GEN-007), and MUST end with "No game folder was chosen." if setup is left without one.
 - `tools/build_bundle.py --game <ef2, alice or q3>` MUST make a signed macOS app: with `--data`, one holding a copy of the data without its saves and a notice that it is for local use only; with `--no-data`, one with no game.
```
