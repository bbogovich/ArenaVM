---
id: R-GEN-002.CR-1
target: R-GEN-002
kind: clarification
version: 0.3.2
date: 2026-12-28
issue: "#15"
summary: "Specification audit (#15): test case names the tests and checks that exist"
from: 29fa68482cec
to: 060db6f3a879
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,6 @@
 
-Unit tests run the loop's hooks with a profile that declares none: no stand-in model, door sound, adaptive armour or dissolving effect is asked for.
+Unit tests run the shared loop's code with `Rules::NONE`: `a_game_with_no_stand_in_of_its_own_makes_none` and
+`a_hit_draws_a_spurt_as_its_kind_allows` in `src/arena/script/acting.rs`, and
+`a_game_with_no_rule_for_it_dissolves_nobody` in `src/arena/script/remains.rs`. C1 is judged by the boundary check's
+rule that shared files name no game's package, and by review: no test looks for an Elite Force II value in shared code.
+No test covers a game without the door sound or adaptive armour.
```
