---
id: TC-4
title: A wall comes off and flies
verifies: [C7]
---

`an_exploding_wall_flies_until_it_meets_the_world` in `src/arena/script/breaking.rs`: hits of 59 do nothing, one of 60 sends it flying, it
touches the player, and it explodes in front of the wall it meets. `an_exploding_wall_flies_the_way_its_map_says` in
`src/games/ef2/breaks.rs`. In the game, the wall of
`secret3` comes off as the lurker breaks in.
