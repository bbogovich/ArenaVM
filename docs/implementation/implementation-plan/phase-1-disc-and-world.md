# Phase 1 — Disc and world

Version 0.2.0, app `ArenaVM-ef2-0.2.0`. **Done.**

## Delivers

The disc layout mounted directly. `EF2!` maps, DDS textures, shader scripts, lightmaps: every map
loads. A free-fly viewer with a map chooser.

## Hand test

Fly through every map. Materials and lighting look right.

## As built

| Item | Where |
|---|---|
| Raw disc layout: every `base` folder found | `src/assets.rs` ([assets](../architecture/assets.md)) |
| `EF2_20` map layout; terrain; second lightmap bank | `src/bsp.rs` ([bsp](../architecture/bsp.md)) |
| DXT1/3/5 textures; `.tga` names resolved to `.dds` | `src/dds.rs`, `src/texture.rs` |
| Material `if`/`endif`; late lightmap stages | `src/materials.rs`, `src/render.rs` ([rendering](../architecture/rendering.md)) |
| Free-fly viewer, map chooser | `src/arena/viewer.rs` (`run`, `choose_map`) |
| `--arena-check`, `--arena-sweep` | `src/arena/mod.rs`, `src/arena/viewer.rs` |
| After 0.8.6: frame rate and draw counts in the overlay, `ARENAVM_TRACE_FRAME` (`c5d0a79`); each draw flush uploaded once, through a vendored macroquad (`8c969d5`); waving and sprite surfaces culled (`daac0ba`); skies from the script's sky camera, with `farplane` fog (`481551e`) | `src/render.rs`, `src/arena/viewer.rs`, `vendor/macroquad/` ([performance](../features/performance.md), [skies](../features/skies.md)) |

Result: all 85 maps load and draw from raw disc contents. Feature: [EF2 map loading](../features/map-loading.md).
