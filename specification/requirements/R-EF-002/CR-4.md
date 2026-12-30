---
id: R-EF-002.CR-4
target: R-EF-002
kind: revision
version: 0.11.22
date: 2026-12-29
issue: "#98"
summary: "Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98)"
from: 94049c7da1c3
to: 1fce18f762c4
---

## Clauses

@ C4 insert after C3
+ A brush the maps mark to come and go (`func_usable`, `func_wall`) MUST stand in the way only while it is there.

## Files

```diff
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,7 @@
+---
+id: TC-6
+title: Brushes that come and go
+verifies: [C4]
+---
+
+A unit test in `src/arena/script/usables.rs` uses each class and flag once, and says whether it is there before and after.
--- a/prose.md
+++ b/prose.md
@@ -5 +5,4 @@
 **Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start, for a player who ends away from where play begins, or for leaving the map.
+
+**As built.** A `func_usable` and a `func_wall` are brushes that are there or not: spawn flag 1 starts one away, and a
+use turns it over (read from the game's program without running it).
```
