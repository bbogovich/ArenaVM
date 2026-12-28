---
id: TC-1
title: Keys and buttons
verifies: [C3, C4]
---

`a_key_moves_to_its_new_command_and_survives_a_round_trip` and `an_old_file_keeps_its_keys_over_a_new_default` in
`src/arena/bindings.rs`, and `every_command_on_the_screen_has_a_key_and_no_key_does_two_things` in
`src/games/ef2/controls.rs`. That the files are read back on the next run is checked by hand.
