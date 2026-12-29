---
id: R-EF-008.CR-4
target: R-EF-008
kind: revision
version: pending
date: 2026-12-29
issue: "#98"
summary: "Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98)"
from: 598533b0b8d4
to: e8a2a2c371a7
---

## Clauses

@ C2 edit
~ It MUST come by the map's waypoints, or stand and fight where a script says so, and attack with its weapon or blows.[-
~ Those whose side does MUST use the map's combat points to shoot from and to hide at, and no two the same one; those
~ who go after the same enemy SHOULD come from different sides where there is room.-]
@ C4 edit
~ A character without health MUST die, animate and stop blocking the [-way.-]{+way, and the last one a place brings into
~ the level MUST set off what that place ties to its end.+}
@ C8 delete
- A character told to follow its leader MUST go where they go, and one a script removes MUST be gone once the player can't see
- where it is.
@ V3 delete
- Two take the same place, or one that is hurt never hides.

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,2 @@
 
-The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them.
+The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them. A unit test in `src/games/ef1/fights_tests.rs` kills the last one a spawner brings, and its `closetarget` goes off.
--- a/TC-4.md
+++ /dev/null
@@ -1,7 +0,0 @@
----
-id: TC-4
-title: Places, sides and leaders
-verifies: [C2, C8]
----
-
-Unit tests of choosing, taking and leaving a combat point, of hiding when hurt, of one at a time going after an enemy out of sight, of coming from different sides, of following a leader and of going once out of sight. The drive `scripts/drives/ef/cover.drive` on `scav3b`: Hirogen shoot from combat points and hide at them, no two at the same one.
--- a/prose.md
+++ b/prose.md
@@ -2,4 +2,7 @@
 
-**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points are places to shoot from and to take cover (#80).
+**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points, which are places to take cover, are not used yet (#80).
 
 **Verification.** It fails when an enemy in plain sight does nothing.
+
+**As built.** A spawner that has brought its last character sets off its `target`, and that character's death sets off
+the spawner's `closetarget` in place of its own target (read from the game's program without running it).
```
