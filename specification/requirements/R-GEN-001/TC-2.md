---
id: TC-2
title: Differences come from the active game
verifies: [C2]
---

`test_particular_game_identity` and `test_no_shared_file_names_a_game` in
`tools/test_check_boundaries.py`, run by the gate: a particular game's identity tested in a shared file counts as naming
it, which fails the check. The rules read from the active game are exercised by the tests of
R-GEN-002.TC-1.
