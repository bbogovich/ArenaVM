---
id: TC-1
title: Another game runs without Elite Force II's rules
verifies: [C1, C2]
---

Unit tests run the shared loop's code with `Rules::NONE`: `a_game_with_no_stand_in_of_its_own_makes_none` and
`a_hit_draws_a_spurt_as_its_kind_allows` in `src/arena/script/acting.rs`, and
`a_game_with_no_rule_for_it_dissolves_nobody` in `src/arena/script/remains.rs`. C1 is judged by the boundary check's
rule that shared files name no game's package, and by review: no test looks for an Elite Force II value in shared code.
No test covers a game without the door sound or adaptive armour.
