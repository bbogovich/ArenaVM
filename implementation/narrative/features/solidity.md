# What stops a body or a shot

## What

| Piece | Rule | Since |
|---|---|---|
| Curves | A curve stops what its contents say (not its nonsolid surface flag, which every EF2 clip carries), and only what comes at its front. A curve pushes the player only when the thing it belongs to has just moved it face first into them | `73b7b3e`, `e51a524`, `df681c0`, `5b91676` |
| Curves in Alice | Her curves stop a body from both sides, and one flagged nonsolid stops nothing: she [declares it](../architecture/collision-movement.md#what-a-game-declares-for-collision) | #31 |
| Moving things | Doors and script objects are solid in their curved parts too; shots pass the clips of a moving shape as they pass the world's | `ecc82b8`, `6dda69d` |
| Props | Shots and sight meet a prop's mesh; people meet the box round it. Surfaces a definition hides don't count; spawnflag 1 starts a `script_model` not solid | `709bad8`, `2cea820` |
| Bodies and hidden welds | Shots also meet a character's body as it is drawn, and hidden things that are solid and wait to be harmed (gas vents that are welded shut) | `7bdbadc` |
| `notsolid` characters | Shots and swings pass a living character a script has made notsolid (**assumed** to be the original's way) | `6afc00f` |
| Terrain | Tiles keep the holes the maps cut: only the listed triangles are built | `555107e` |
| Caught inside | A player caught inside something solid is pushed out the shortest way there is room | `05d0ff6` |
| Route search | Nodes with no way between them are remembered; a way round breakable things is taken when the path nodes have one | `7bdbadc`, `3e88eb0` |
| Walkers | A walk uses the body width its route was found for | `a5da6de` |

Vertex-animated props are still a box for people, and skeletal props aren't solid.

## How

`src/collision.rs` keeps the hulls: `curve_hull`, `boxed_mesh`, `SHOT_MASK`, `curve_moved_into`;
`World::pushed_out` (`world.rs`) frees a caught player; `nav.rs` searches round breakables.

## Where

| File | Symbols |
|---|---|
| `src/collision.rs` | `boxed_mesh`, `shot_sweep`, `SHOT_MASK`, `curve_moved_into`, `set_obstacles` |
| `src/collision/model_shape.rs` | A moving shape's hulls |
| `src/bsp.rs` | Terrain tiles' own triangles |
| `src/arena/actors/nav.rs` | `Search`, `clear_length` |

## Why

Each of these blocked a level: canisters the player sank into, a hollow hall whose box stopped
every shot, props whose hidden ribs walled off a corridor.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_curve_stops_only_what_comes_at_its_front`, `a_curve_a_body_is_passing_through_does_not_hold_it`, `a_curve_moves_only_whoever_it_comes_at_face_first`, `a_shot_passes_the_clips_of_a_moving_shape_and_not_its_solid_parts`, `a_boxed_mesh_stops_people_at_its_box_and_shots_where_it_is_drawn` (`collision.rs`) | Pass |
| Unit tests `routes_go_round_what_stands_until_broken_and_through_it_with_no_other_way` (`nav.rs`), `a_walker_fits_wherever_its_route_does` (`src/arena/script/acting/moving_tests.rs`), `a_terrain_tile_has_only_the_triangles_the_map_gives_it` (`bsp.rs`) | Pass |
