---
id: R-EF-003.CR-3
target: R-EF-003
kind: correction
version: 0.11.0
date: 2026-12-29
issue: "#66"
summary: "as built (#66): turrets aim and fire as R-EF-010 says"
from: 94b3415462ea
to: 85b787ac5f82
---

## Clauses

(none)

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -15,4 +15,4 @@
 version named `_d1`, or nothing. One that use changes would show a version named `_u1`, which no map asks for and the data
-doesn't have. The stations always stand in the way. A turret is drawn in three parts and stops nothing yet. The meanings
-were read from the game's program without running it. Assumed: which of three barrels stands where, that a barrel set off
-breaks, that a turret's arm and head look the way its base is turned. An explosion and flying pieces aren't drawn.
+doesn't have. The stations always stand in the way. A turret is drawn in three parts; how it aims, fires and breaks is
+R-EF-010. The meanings were read from the game's program without running it. Assumed: which of three barrels stands
+where, that a barrel set off breaks. An explosion and flying pieces aren't drawn.
```
