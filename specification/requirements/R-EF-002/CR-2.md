---
id: R-EF-002.CR-2
target: R-EF-002
kind: correction
version: 0.10.1
date: 2026-12-28
issue: "#7"
summary: "as built (#7): a map opened from the list starts where play begins, passing over a start with no room or someone in it; borg5, dn2 and dn8 fail, their platforms not yet solid where they stand"
from: 3f873657f426
to: 6ddb746d5c2e
---

## Clauses

@ C1 edit
~ A player who starts a map MUST stand on its floor {+where play begins: where its opening scripts
~ put them, else +}at a start the map provides,[-
~ -]{+ +}except on a map whose own cause is written down.
@ C3 insert after C2
+ A start that has no room for the player, or that someone stands in, MUST pass to the next one.
@ V1 edit
~ `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every [-start-]{+start, for a player who ends away from where play begins,+} or for leaving the map.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,3 +6,3 @@
 
-`--arena-walk-check` on the GOG data; 92 of 104 pass on 2026-12-28. The 12 others: borg210, ctf_and1, ctf_breach, ctf_kln2, ctf_neptune, ctf_stasis, ctf_thebunkerv2, ctf_voy2, hm_altar, hm_for2, hm_temple, hm_voy3. A map whose cause is its own is listed with it.
+`--arena-walk-check` on the GOG data; 101 of 104 pass on 2026-12-28. The three others drop the player through something the map puts under them: borg5 and dn2 through a `func_usable` platform, which is not yet solid, and dn8 through a lift whose collision is not yet placed at its origin. The maps where the data does not tell where play begins are listed in the code's `docs/games/ef/README.md`.
 
--- /dev/null
+++ b/TC-2.md
@@ -0,0 +1,7 @@
+---
+id: TC-2
+title: Which start is taken
+verifies: [C1, C3]
+---
+
+Unit tests in `src/games/ef1/start.rs` and `src/games/mod.rs`: a campaign map's unnamed start before a named one, a multiplayer map's starts in their order, at the height the game gives a player and facing as the start says; a start someone stands in tried last; a start with no room passed over.
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,7 @@
+---
+id: TC-3
+title: Where the opening scripts put the player
+verifies: [C1]
+---
+
+Unit tests in `src/games/ef1/start.rs`: a move of the player after a cut scene begins, in any script the map opens with, comes before the map's own start; one with no cut scene before it, or in a damaged or self-calling script, does not.
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-**Requirement.** A player who starts a map MUST stand on its floor at a start the map provides, except on a map whose own cause is written down.
+**Requirement.** A player who starts a map MUST stand on its floor where play begins: where its opening scripts put them, else at a start the map provides, except on a map whose own cause is written down.
 
@@ -4,2 +4,2 @@
 
-**Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start or for leaving the map.
+**Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start, for a player who ends away from where play begins, or for leaving the map.
```
