---
id: TC-2
title: A brush whose map lists pieces breaks
verifies: [C2]
---

`a_brush_throws_what_its_map_lists` in `src/games/ef2/debris.rs`: the models the keys and flags name, how many, and a throw
that grows with `severity` within its limits. `pieces_start_in_the_box_and_go_in_time` in `src/arena/script/fx/debris.rs`:
the pieces start inside the brush, move, bounce and are gone. In the game, breaking a brush of `m4l1a-attrexian_station`
shows its pieces.
