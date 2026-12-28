---
id: F-EF-1.CR-1
target: F-EF-1
kind: clarification
version: 0.3.1
date: 2026-12-28
issue: "#15"
summary: "Definition audit (#15): criteria and wording brought in line with what is built"
from: d441fd2c5e27
to: cce2d0f88b1d
---

## Clauses

@ meta.requires
- [F-GEN-1]
+ [F-GEN-1, F-GEN-3]
@ AC1 edit
~ [-All-]{+`--arena-check`+} [-104 maps of-]{+on+} the GOG release [-open-]{+loads all 104 maps,+} and [-draw.-]{+every one draws.+}
@ AC2 replace
- The player can stand and walk in every map that has a usable start.
+ `--arena-walk-check` reports that a player stands and walks on every map, except a map whose own cause is written
+ down (#7).

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,3 +1,5 @@
-**Problem.** The maps load, but nobody has walked through them by hand, and 12 of 104 give the player no footing.
+**Problem.** The maps load and draw, but the walk check gives the player no footing on 12 of the 104, and the game has
+no profile of its own.
 
-**Change.** A test app that opens on a list of maps. No characters, weapons, scripts, menus or sound rules yet.
+**Change.** A test app that opens on a list of maps (#6) and footing on the remaining maps (#7). No characters,
+weapons, scripts, menus or game rules yet. Today the maps run under the general Quake 3 family profile.
```
