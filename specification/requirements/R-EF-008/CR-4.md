---
id: R-EF-008.CR-4
target: R-EF-008
kind: revision
version: 0.11.22
date: 2026-12-29
issue: "#98"
summary: "Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98)"
from: 598533b0b8d4
to: c1e49670a2f3
---

## Clauses

@ C4 edit
~ A character without health MUST die, animate and stop blocking the [-way.-]{+way, and the last one a place brings into
~ the level MUST set off what that place ties to its end.+}

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,2 @@
 
-The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them.
+The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them. A unit test in `src/games/ef1/fights_tests.rs` kills the last one a spawner brings, and its `closetarget` goes off.
--- a/prose.md
+++ b/prose.md
@@ -5 +5,4 @@
 **Verification.** It fails when an enemy in plain sight does nothing.
+
+**As built.** A spawner that has brought its last character sets off its `target`, and that character's death sets off
+the spawner's `closetarget` in place of its own target (read from the game's program without running it).
```
