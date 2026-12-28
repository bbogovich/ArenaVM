---
id: R-GEN-004
title: A restored level is as it was saved
status: active
version: 0.3.0
rev: 0
page: HOME
slot: requirements
order: 35
hash: 9016dae1df3e
source: [F-GEN-2]
reverse_engineered: true
---

C1: Loading a save MUST restore each entity's place, size, look, solidity, motion, path, timers and script threads as they were saved.
C2: The save check MUST compare every level's saved state with the restored one, name each difference, and exit non-zero when any level differs.
C3: A save written before a kind of state was kept MUST still load, with that state starting afresh.
C4: The save check MUST find no level that differs in any game whose data it is given.
V1: Something in a level is moved, resized, stopped or lost by saving and loading.
V2: A loss is put into the load and the check passes, or doesn't name it.
V3: An older save is refused or fails to load for want of a newer field.
V4: The check reports a level that differs.
<!-- file: TC-1.md -->
---
id: TC-1
title: What play changed comes back
verifies: [C1]
---

Unit tests in `src/arena/script/savestate.rs` write a save out, read it back and apply it to a fresh level: `a_character_the_level_already_has_keeps_its_size_and_what_it_was_told`, `a_thing_keeps_what_play_gave_it` and `cameras_go_on_along_their_paths`.
<!-- file: TC-2.md -->
---
id: TC-2
title: The check names a loss and fails
verifies: [C2]
---

The unit test `what_a_load_loses_is_named` changes a restored level and expects each change named, and none in a good load. By hand: take the line that restores a character's scale out of `apply`; `--arena-save-check` names the characters and exits 1.
<!-- file: TC-3.md -->
---
id: TC-3
title: Older saves load
verifies: [C3]
---

The unit test `a_save_without_the_newer_fields_still_loads` takes the newer fields out of a save and loads it; `game_variables_are_saved_and_old_saves_sort_theirs_by_name` does so for saves from before game variables had their own place.
<!-- file: TC-4.md -->
---
id: TC-4
title: Every level
verifies: [C4]
---

`arenavm --data <Elite Force II> --arena-save-check`, part of the gate, prints `N levels saved and restored; 0 differ` and exits 0.
<!-- file: prose.md -->
**Requirement.** A level restored from a save MUST be as it was when it was saved, and the save check MUST fail when it isn't.

**Rationale.** It serves F-GEN-2. The check had counted 11 differing levels in every gate without failing it, and compared
only places and thread counts, so real losses in other levels went unseen (issue 14).

Some things start afresh on purpose: an upper-body clip, the blend between two clips, a character's drift, a weapon's
grown spread, and a character's state machine, which starts again from its first state. Held weapons and attached models are
made again on the next step. Nothing is saved during a scene, so a running scene camera is not covered.

The check sees what a save holds, what is drawn and what is solid. A kind of state that no save holds is not noticed by it.

**Verification.** It fails when: something in a level is moved, resized, stopped or lost by a load, or a loss leaves the check passing.
