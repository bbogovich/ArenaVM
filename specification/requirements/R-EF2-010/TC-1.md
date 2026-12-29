---
id: TC-1
title: Walks at several frame rates
verifies: [C1, C2]
---

`a_walk_ends_on_its_goal_however_long_a_frame_is` and `the_last_little_way_does_not_turn_a_character` in
`src/arena/script/acting/moving_tests.rs`: frames of 1/144, 1/60, 1/20 and 1/10 s end within 0.1 unit of the goal.
