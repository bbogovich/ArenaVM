---
id: DLG-GEN-01.CR-1
target: DLG-GEN-01
kind: revision
version: pending
date: 2026-12-28
issue: 30
summary: "as built (#30): one set-up window for every game"
pins: [definition@0.6.1]
from: e0eee88cbb70
to: 3c9f5905d7f0
---

## Clauses

@ E1 edit
~ prompt | fixed | "Choose the folder you copied your game [-discs-]{+into,+} [-into",-]{+or a .7z or .zip archive of it.",+} in macOS's [-folder-]{+file+} chooser
@ S1 replace
- shown: a packaged app holds no game and remembers no folder that exists, and was opened with no arguments
+ shown: over setup (SCR-GEN-04)
@ S2 replace
- cancelled: the app ends, saying "No game folder was chosen." on the error output
+ cancelled: setup stays as it was
@ I1 edit
~ entry: [-opening-]{+setup's+} [-the-]{+folder+} [-app,-]{+button+} [-before-]{+(SCR-GEN-04+} [-its window-]{+E6)+}
@ I2 replace
- choosing a folder → remembered, and the game starts
+ choosing a folder → setup says what it holds (SCR-GEN-04 S2 or S3); choosing an archive → Alice's set-up imports it first

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1 +1 @@
-The one question a first run can ask.
+Setup's folder button.
```
