# Paths, path cameras and timed moves

## What

| Piece | What happens | Since |
|---|---|---|
| The curve | Cameras and things on paths move on the game's cubic B-spline: they ease in and out and pass near, not through, their nodes; a path of n nodes takes n + 1 steps for a camera and n for a thing. Cameras can orbit something | `2f4c03d` |
| Camera nodes | Scene cameras tilt and take each node's field of view and target as they reach it | `5bbe7ac` |
| Things on a path | They turn as the nodes do (`normalangles` faces the way, `ignoreangles` keeps its own), `loop` goes round, nodes start their threads and `waitfor` waits for the end. A character model put up as a prop slides. A `moveclip` brush no longer lets characters fall through | `636c87b` |
| Path markers | Path nodes are never drawn; a `script_origin`'s `angle` only says which way it goes forward | `8bee525` |
| Vector parts and size | `point_x = …` changes the vector; a loaded camera path is one entity per node; `scale` sizes things | `ffdad52` |
| Short moves | A move given straight after another starts from when that one was due to end (at most 0.1 s behind), so lifts built of 0.1 s steps keep time at low frame rates | `0d96085` |

## How

`world.rs` samples the curve (`sample`), parses `.kfc` paths (`parse_camera_path`) and keeps
`CameraRig` and `Following` state. Saves keep followed paths and unfinished moves (`73b7b3e`).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `sample`, `parse_camera_path`, `reach_camera_nodes`, `CameraRig`, `Following`, `Motion` |

## Why

With a straight line through every node, scenes ran two steps too fast and framed wrongly.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_thing_on_a_path_turns_as_its_script_asks`, `a_camera_follows_a_path_where_the_script_moved_it`, `a_camera_takes_on_each_nodes_tilt_zoom_and_target_as_it_reaches_it`, `a_camera_circles_what_it_orbits_wherever_that_goes`, `a_long_move_made_of_short_ones_takes_as_long_at_any_frame_rate` (`world.rs`; the first in `commands/movement.rs`, the three camera ones in `commands/camera.rs`) | Pass |

See also [script cameras](script-cameras.md).
