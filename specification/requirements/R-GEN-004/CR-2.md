---
id: R-GEN-004.CR-2
target: R-GEN-004
kind: revision
version: 0.11.21
date: 2026-12-29
issue: "#107"
summary: "as built (#107): a trigger's character isn't its own name, and a save keeps whom names mean and who waits unseen"
from: 539333e37081
to: 271bb901d4ee
---

## Clauses

@ C1 edit
~ Loading a save MUST restore each entity's{+ name,+} place, size, look, solidity, motion, path, timers and script threads as they were saved.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,2 +6,2 @@
 
-Unit tests in `src/arena/script/savestate.rs` write a save out, read it back and apply it to a fresh level: `a_character_the_level_already_has_keeps_its_size_and_what_it_was_told`, `a_thing_keeps_what_play_gave_it` and `cameras_go_on_along_their_paths`.
+Unit tests in `src/arena/script/savestate.rs` write a save out, read it back and apply it to a fresh level: `a_character_the_level_already_has_keeps_its_size_and_what_it_was_told`, `a_thing_keeps_what_play_gave_it`, `a_name_given_in_play_is_kept_in_a_save` and `cameras_go_on_along_their_paths`.
```
