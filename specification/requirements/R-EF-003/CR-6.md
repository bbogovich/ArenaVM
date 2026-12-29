---
id: R-EF-003.CR-6
target: R-EF-003
kind: revision
version: pending
date: 2026-12-29
issue: "#98"
summary: "Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98)"
from: 015374717596
to: d536d32786c0
---

## Clauses

@ C5 edit
~ A placed model that is used or broken MUST show the version the data has for that, and MUST set
~ off what the map ties to [-it.-]{+it; a switch does so once.+}
@ C11 insert after C10
+ A broken placed model that its map lets be mended MUST be whole again once the map's menders have been at it, and
+ MUST then set off what the map ties to its mending.

## Files

```diff
--- /dev/null
+++ b/TC-13.md
@@ -0,0 +1,8 @@
+---
+id: TC-13
+title: Menders and fireflies
+verifies: [C5, C11]
+---
+
+Unit tests in `src/games/ef1/going_tests.rs` and `src/arena/script/fixtures.rs`: menders make a broken model whole and its `target2`
+goes off; fireflies keep to their path, and set off what waits for their end; a switch works once.
--- a/prose.md
+++ b/prose.md
@@ -31 +31,7 @@
 random spread between frames.
+
+A `misc_model_stasis_control_switch` answers the player's hand once, unless spawn flag 1 leaves it to be set off by
+name. Menders (`ambient_etherian_fixits`) are fireflies that rest about their place, fly to what is broken within 1,024
+units and in sight, and make it whole after a second and a half; that sets off its `target2`. Fireflies on a path
+(`ambient_etherian_fliers`) set off their `target2` when shot. All read from the game's program without running
+it. Assumed: how the lights look and move, and that fireflies leave alone a player who shoots at them.
```
