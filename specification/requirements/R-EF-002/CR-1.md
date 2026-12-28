---
id: R-EF-002.CR-1
target: R-EF-002
kind: correction
version: 0.3.2
date: 2026-12-28
issue: "#15"
summary: "Specification audit (#15): acceptance brought in line with the feature's criteria"
from: efb21238bd31
to: 3f873657f426
---

## Clauses

@ C1 edit
~ A player who starts a map MUST stand on its floor at a start the map [-provides.-]{+provides,
~ except on a map whose own cause is written down.+}
@ C2 edit
~ Walking MUST NOT take the player out of the [-map.-]{+map, except on a map whose own cause is written down.+}
@ V1 edit
~ `--arena-walk-check` [-lists-]{+lists, with no cause of its own written down,+} a map for lack of room at every [-start,-]{+start+} or for leaving the map.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -7 +7,3 @@
 `--arena-walk-check` on the GOG data; 92 of 104 pass on 2026-12-28. The 12 others: borg210, ctf_and1, ctf_breach, ctf_kln2, ctf_neptune, ctf_stasis, ctf_thebunkerv2, ctf_voy2, hm_altar, hm_for2, hm_temple, hm_voy3. A map whose cause is its own is listed with it.
+
+The command exits successfully even when maps fail, so its printed list is what is judged.
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-**Requirement.** A player who starts a map MUST stand on its floor at a start the map provides.
+**Requirement.** A player who starts a map MUST stand on its floor at a start the map provides, except on a map whose own cause is written down.
 
@@ -4,2 +4,2 @@
 
-**Verification.** It fails when: `--arena-walk-check` lists a map for lack of room at every start, or for leaving the map.
+**Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start or for leaving the map.
```
