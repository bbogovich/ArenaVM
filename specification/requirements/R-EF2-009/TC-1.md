---
id: TC-1
title: Down a curved wall from any height
verifies: [C1, C2, C3]
---

`a_climber_isnt_held_where_two_faces_nearly_agree` in `src/movement/ladder_tests.rs`: 60 heights, three ways of pushing
and four frame rates; every fifth of a second the climber is lower and clear of the wall.
