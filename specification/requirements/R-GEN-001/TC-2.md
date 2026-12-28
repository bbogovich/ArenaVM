---
id: TC-2
title: Differences come from the active game
verifies: [C2]
---

`test_particular_game_identity` and `test_the_committed_list_is_what_the_source_holds` in
`tools/test_check_boundaries.py`, run by the gate: a particular game's identity tested in a shared file counts as naming
it, and no such naming may be added. The rules read from the active game are exercised by the tests of
R-GEN-002.TC-1.
