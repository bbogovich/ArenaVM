---
id: R-GEN-001.CR-2
target: R-GEN-001
kind: clarification
version: 0.3.2
date: 2026-12-28
issue: "#15"
summary: "Specification audit (#15): test case names the tests and checks that exist"
from: 9c19e1be6d0e
to: 37f132916de6
---

## Clauses

(none)

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,5 @@
 
-A unit test activates each game's profile and reads its differences through the same calls; none compares the game's identity outside `src/games/`.
+`test_particular_game_identity` and `test_the_committed_list_is_what_the_source_holds` in
+`tools/test_check_boundaries.py`, run by the gate: a particular game's identity tested in a shared file counts as naming
+it, and no such naming may be added. The rules read from the active game are exercised by the tests of
+R-GEN-002.TC-1.
```
