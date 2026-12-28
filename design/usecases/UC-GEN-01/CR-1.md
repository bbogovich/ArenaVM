---
id: UC-GEN-01.CR-1
target: UC-GEN-01
kind: revision
version: pending
date: 2026-12-28
issue: 30
summary: "as built (#30): one set-up window for every game"
pins: [definition@0.6.1]
from: 0d137e8c502e
to: 9bf11ebec988
---

## Clauses

@ meta.screens
- [DLG-GEN-01]
+ [SCR-GEN-04, DLG-GEN-01]
@ S3 edit
~ An app with no game inside [-asks-]{+opens+} [-for-]{+setup (SCR-GEN-04);+} the [-game-]{+player chooses the+} folder{+ of their copy+} (DLG-GEN-01) and [-remembers-]{+Play, and+} the [-answer.-]{+app remembers it.+}
@ X1 edit
~ S3 — the remembered folder still exists → [-nothing-]{+setup+} [-is-]{+opens+} [-asked.-]{+only with Option held.+}
@ X2 edit
~ S3 — the player [-cancels-]{+quits+} [-the chooser-]{+setup+} → the app ends; "No game folder was chosen." goes to the error output [-only, so a launch from Finder shows no message.-]{+only.+}
@ X3 replace
- S4 — the chosen folder holds no game archives → the start goes on into Alice's own start-up code; the folder stays remembered and is not asked for again while it exists.
+ S3 — the folder holds no supported game → setup says why, remembers nothing and stays open.
@ X4 edit
~ S4 — the archives{+ named by `--data` or `private/data-path.txt`+} hold no map → the app ends with "The game data contains no maps".

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1 +1 @@
-The first run of an app. A build run from a terminal asks nothing; it takes its folder from the command line or from `private/data-path.txt`. An app made with no game inside has not been tried (F-GEN-3 N1).
+The first run of an app. A build run from a terminal asks nothing; it takes its folder from the command line or from `private/data-path.txt`. In an app made with no game inside, setup has not been tried by hand with a player's copy.
```
