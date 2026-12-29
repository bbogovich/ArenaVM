---
id: R-EF-008.CR-3
target: R-EF-008
kind: correction
version: pending
date: 2026-12-29
issue: "#80"
summary: "as built (#80): characters use the map's combat points, spread round the enemy, follow a leader and leave out of sight"
from: 3b4f87298ee5
to: 598533b0b8d4
---

## Clauses

@ C2 edit
~ It MUST come by the map's waypoints, or stand and fight where a script says so, and attack with its weapon or blows.{+
~ Those whose side does MUST use the map's combat points to shoot from and to hide at, and no two the same one; those
~ who go after the same enemy SHOULD come from different sides where there is room.+}
@ C8 insert after C7
+ A character told to follow its leader MUST go where they go, and one a script removes MUST be gone once the player can't see
+ where it is.
@ V3 insert after V2
+ Two take the same place, or one that is hurt never hides.

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,7 @@
+---
+id: TC-4
+title: Places, sides and leaders
+verifies: [C2, C8]
+---
+
+Unit tests of choosing, taking and leaving a combat point, of hiding when hurt, of one at a time going after an enemy out of sight, of coming from different sides, of following a leader and of going once out of sight. The drive `scripts/drives/ef/cover.drive` on `scav3b`: Hirogen shoot from combat points and hide at them, no two at the same one.
--- a/prose.md
+++ b/prose.md
@@ -2,3 +2,3 @@
 
-**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points, which are places to take cover, are not used yet (#80).
+**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points are places to shoot from and to take cover (#80).
 
```
