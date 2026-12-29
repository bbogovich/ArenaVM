---
id: R-EF-008.CR-1
target: R-EF-008
kind: correction
version: 0.10.18
date: 2026-12-29
issue: "#44"
summary: "as built (#44): what enemies come by and attack with, ten hits until the Borg adapt, the drives by name; characters hold their weapons; cover is #80"
from: 1dc0b0ef9390
to: 648b13cb9593
---

## Clauses

@ C2 edit
~ It MUST [-move-]{+come+} by the map's waypoints, [-take cover -]or [-close-]{+stand+} [-in-]{+and+} [-as-]{+fight+} [-its-]{+where+} [-kind-]{+a+} [-does,-]{+script says so,+} and attack with its [-weapon.-]{+weapon or blows.+}
@ C6 edit
~ Borg MUST adapt to a weapon [-as-]{+after+} [-the-]{+ten+} [-game's-]{+hits+} [-data-]{+by+} [-or-]{+it+} [-program-]{+on+} [-shows,-]{+any+} [-or-]{+of+} [-as-]{+them;+} [-written-]{+that+} [-down-]{+no+} [-as-]{+weapon is excepted is+} assumed.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,2 @@
 
-Unit tests of who sees, hears and attacks whom.
+Unit tests of who sees, hears and attacks whom, of coming past walls and each other, of pain, death and the scripts they run, of the Borg's adapting, and of a save that keeps the dead dead.
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,2 @@
 
-Drives on a Borg, a Klingon and a Scavenger map: enemies attack, are killed, and kill a player who stands still.
+The drives `scripts/drives/ef/fight-*.drive`, on `borg2`, `borg3`, `scav3b` and `_holodeck_temple`: Borg, Hirogen and Klingons attack, are killed, and kill a player who stands still; the crew shoot a Borg that attacks them.
--- a/prose.md
+++ b/prose.md
@@ -2,3 +2,3 @@
 
-**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by.
+**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points, which are places to take cover, are not used yet (#80).
 
```
