# Performance and draw batching

## What

The viewer reports how fast it draws and what it costs, and three changes made it several times
faster on macOS:

- **Counters** (`c5d0a79`). The developer overlay (Caps Lock) and the F8 dump start with the
  smoothed frame rate and frame time, and what the world pass drew: surfaces, triangles, draw
  calls and the BSP cluster the view is in (`none` when visibility culling is off).
  `ARENAVM_TRACE_FRAME=1` prints the same every frame, with the time split into simulation, world
  drawing and the interface.
- **One upload per flush** (`8c969d5`). macroquad is vendored in `vendor/macroquad` and patched so
  that all of a flush's draw calls share one vertex and one index buffer, written once, instead
  of a buffer pair per draw call rewritten just before each draw. See
  [DEV-13](../deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad).
- **Moving-vertex surfaces culled** (`daac0ba`). Surfaces whose shader moves their vertices
  (`deformVertexes wave`, `move`, `bulge`, `autosprite`) used to skip every cull. They now take
  the BSP visibility test like any world face, and the frustum test on bounds widened by how far
  the deform can move a vertex. The sky-portal pass benefits too.

Measured with `ARENAVM_TRACE_FRAME=1`, median of frames 60–160, Retina 2400×1360, from the
commit messages:

| View | Before `8c969d5` | After `8c969d5` | After `daac0ba` |
|---|---|---|---|
| training3 at Tuvok (`220 -2402 -40`, yaw 77, pitch -34) | 65.3 ms (15 fps) | 13.6 ms (74 fps) | 11.3 ms (noise: no deformed surfaces) |
| training3 facing the rear wall | 26.3 ms (38 fps) | 8.6 ms (116 fps) | — |
| secret1 start | 49.7 ms | 26.6 ms | 8.4 ms; surfaces 1765 → 151 |
| secret1 path node 0 | 209 ms | 44 ms | 25.7 ms; draws 5068 → 1711 |
| secret1 path node 16 | 168 ms | 38 ms | 23.3 ms |
| secret1 path node 33 | 155 ms | 40 ms | 23.8 ms |
| secret1 path node 49 | 46 ms | 25 ms | 9.6 ms |

The `daac0ba` "before" column was measured again on its parent build, so it differs slightly
from the `8c969d5` "after" column (training3 at Tuvok 10.3 ms, secret1 start 26.3 ms, node 0
44.7 ms, node 16 38.8 ms, node 33 37.1 ms, node 49 23.7 ms).

What remains (`ARENAVM.md`, `KNOWN_ISSUES.md`): each layer of each surface in view is still its
own draw call, and its vertices are still rewritten on the CPU every frame. Views with over a
thousand draw calls (parts of secret1) run near 40 fps at Retina resolution; training3 runs
near 90.

Two later fixes matter to speed: since `4f1812b` each leaf's surfaces are read the right way round
(`m1l1b` takes about 30% less processor time), and since `7dd2e77` only multisampled render
targets are resolved, which ends the slowdown with viewscreens in view ([viewscreens](viewscreens.md)).
Since `7bdbadc` route searches remember node pairs with no way between them.

## How

1. **Counting.** `draw_batch` adds one to `DrawStats::draws` for each layer it draws itself and
   one for each pass it hands to `render_fx`. `Scene::draw` records the view's cluster
   (`map.visibility.cluster`) in `DrawStats::cluster` at the start of the opaque pass, and adds the
   sky, world, overlay and transparent passes' counts together.
2. **Reporting.** `run` keeps a smoothed frame time (`frame_ms = 0.9·frame_ms + 0.1·raw`) and
   passes it to `state_report` in `Facts::frame_ms`. The report's first line reads
   `ArenaVM <version>  <game>  map <map>  <fps> fps  <ms> ms  surfaces <n>  tris <n>  draws <n>
   cluster <n|none>`. With `ARENAVM_TRACE_FRAME`, `run` takes three `Instant`s (frame start,
   simulation done, world drawn) and prints
   `frame <n> <ms> ms  sim <ms>  world <ms>  ui <ms>  surfaces <drawn> of <batches>  tris <n>
   draws <n>  cluster <Some(n)|None>`.
3. **One upload per flush (vendored macroquad).** `QuadGl::draw` now:
    - gathers the flush's indices into one `u32` list, each rebased by its draw call's
      `vertices_start`;
    - takes the flush's own buffer pair (`FlushBuffers`, one per flush in the frame, counted by
      `frame_flushes`), growing either buffer to the next power of two when needed;
    - writes the whole vertex batch and the index list once (`buffer_update`), then draws each
      call at its index offset.

    `end_frame` resets `frame_flushes` to 0, so the next frame reuses the same buffers. Nothing
    else in macroquad changed.
4. **Culling moving-vertex surfaces.** `Deform::reach(size)` gives how far a deform can move a
   vertex: a wave's base plus amplitude; `move`'s vector length times that; a bulge's height; a
   sprite's own size (the diagonal of its bounds); 0 for normal-only waves. `draw_batch` (in `select_indices`) widens
   the batch's bounds, and each part's bounds, by the sum of its deforms' reach before the
   frustum test, and in a sky pass widens the world-space bounds used for the visibility test.
   `can_cull` no longer excludes deformed batches; only batches with a `motion` skip culling.
   Detail levels (the level-of-detail swap) still skip moving surfaces.

```mermaid
flowchart TD
    D["draw_batch: layer drawn"] --> C["DrawStats::draws += 1<br/>(+ passes queued to render_fx)"]
    C --> S["Scene::stats (opaque + transparent)"]
    S --> O["state_report first line<br/>overlay / F8 dump"]
    S --> T{"ARENAVM_TRACE_FRAME?"}
    T -->|yes| P["frame line: sim / world / ui ms,<br/>surfaces, tris, draws, cluster"]
    G["draw_mesh calls in a flush"] --> Q["QuadGl::draw (vendored)"]
    Q --> B["rebased u32 indices;<br/>FlushBuffers[frame_flushes]"]
    B --> U["buffer_update once each"]
    U --> DR["ctx.draw(offset, count) per call"]
```

## Where

| File | Symbols |
|---|---|
| `src/render.rs`, `src/render/batch_draw.rs`, `frame.rs` | `DrawStats::draws`, `DrawStats::cluster`; the widened bounds (`widen`) and `can_cull` in `select_indices`; stats summed in `Scene::draw` |
| `src/materials.rs` | `Deform::reach` |
| `src/arena/viewer/report.rs`, `src/arena/viewer/draw.rs` | `frame_ms`, `trace_frame` and the `frame …` line in `run`; `Facts::frame_ms`; the header line of `state_report` |
| `vendor/macroquad/src/quad_gl.rs` | `FlushBuffers`, `QuadGl::flush_buffers`, `frame_flushes`, `flush_indices`; `QuadGl::draw` |
| `vendor/macroquad/src/lib.rs` | `frame_flushes` reset in `end_frame` |
| `vendor/macroquad/Cargo.toml` | Header comment recording the change |
| `Cargo.toml` | `[patch.crates-io] macroquad = { path = "vendor/macroquad" }` |
| `THIRD_PARTY_NOTICES.txt` | The modified-copy note under `macroquad-0.4.14` |

## Why

- **The cost was the driver, not the GPU.** A profile sample showed
  `QuadGl::draw → glBufferSubData → GLDContextRec::flushContext →
  IOGPUCommandQueueSubmitCommandBuffers`: macOS's GL-on-Metal driver submits its whole command
  buffer at each buffer write, about 0.1 ms of kernel time per draw call. Frame time followed the
  draw-call count, not triangles or pixels; a window 16 times smaller was no faster. Writing each
  flush once removes that per-draw submission.
- **Patch, not fork or replace.** macroquad 0.4.14 is pinned already; the change is confined to
  one function and one reset, so a vendored copy patched in through `[patch.crates-io]` keeps the
  rest identical and makes the difference easy to see. Alice's skool1 capture was byte-identical
  before and after.
- **A buffer pair per flush in a frame.** The commit gives no reason; presumably (**inferred**)
  so that no buffer is rewritten between draws within a frame, which is the write that made the
  driver submit.
- **Visibility applies to waving faces.** Such faces still sit in the BSP leaves the map put them
  in; only their vertices move, by a bounded amount. secret1 has hundreds (swamp plants, water),
  and its whole map was drawn each frame, then again in the sky-portal pass although the sky
  room's cluster sees 6 of its 3294 faces.

## How to test

| Test | Expect |
|---|---|
| Caps Lock in any level | The first line ends with fps, ms, surfaces, tris, draws and cluster |
| `ARENAVM_TRACE_FRAME=1 arenavm --data <discs> --map ent-training3 --view-from "220 -2402 -40 77 -34" --frames 200` | One `frame …` line per frame; near 11–14 ms on the machine above |
| The same with `--map secret1` | `surfaces` near 151 at the start, not over a thousand |
| `scripts/check.sh` with `ARENAVM_ALICE` set | Passes; Alice's validate-all included |
| Alice skool1 capture before and after a change to `vendor/macroquad` | Identical |

There is no unit test of the counters or of the vendored change; the commits were checked with
the trace, captures and the gate.

## How to measure

| Question | Check |
|---|---|
| Is a view slow, and where does the time go? | `ARENAVM_TRACE_FRAME=1` with `--map`, `--view-from "x y z yaw pitch"` and `--frames 200`. Take the median of frames 60–160 (the first frames load and warm caches). `sim`, `world` and `ui` split the frame. |
| Is it the draw-call count? | Compare `draws` with the frame time across views. On macOS a frame time that follows `draws`, and not `tris` or window size, is the per-call cost. |
| Is something drawn that can't be seen? | `surfaces <drawn> of <batches>` and `cluster`. `cluster None` means no visibility data or the eye is outside the world, so nothing is culled by visibility. A deformed surface far out of view still drawn: check its `Deform::reach`. |
| Did a macroquad change regress drawing? | Capture an Alice map (skool1) and an EF2 map before and after (`--capture`); compare the files. |
| Does it happen at another window size? | Run the same trace in a smaller window: if the time doesn't fall, pixels aren't the cost. |
| Profiling the driver | macOS `sample` or Instruments on the running process; look for `glBufferSubData` and `flushContext` under `QuadGl::draw`. |
