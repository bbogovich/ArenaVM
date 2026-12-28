---
id: TC-3
title: Older saves load
verifies: [C3]
---

The unit test `a_save_without_the_newer_fields_still_loads` takes the newer fields out of a save and loads it; `game_variables_are_saved_and_old_saves_sort_theirs_by_name` does so for saves from before game variables had their own place.
