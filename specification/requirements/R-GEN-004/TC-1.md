---
id: TC-1
title: What play changed comes back
verifies: [C1]
---

Unit tests in `src/arena/script/savestate.rs` write a save out, read it back and apply it to a fresh level: `a_character_the_level_already_has_keeps_its_size_and_what_it_was_told`, `a_thing_keeps_what_play_gave_it`, `a_name_given_in_play_is_kept_in_a_save` and `cameras_go_on_along_their_paths`.
