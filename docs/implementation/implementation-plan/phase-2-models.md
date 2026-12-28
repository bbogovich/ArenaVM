# Phase 2 — Models

Version 0.3.0, app `ArenaVM-ef2-0.3.0`. **Done.**

## Delivers

TIKI, SKL/SKAN version 4, TAN and `.skm` for Elite Force II. Placed props and characters drawn at
their map positions, posed from their animations.

## Hand test

Maps populated; characters animate.

## As built

| Item | Where |
|---|---|
| Full TIKI dialect (`$include`, `$define`, `texturepath`); entity → model from `/*QUAKED` comments | `src/arena/models.rs` ([models](../architecture/models.md)) |
| SKL v4, SKAN v4 with named bones | `src/skeletal.rs` |
| TAN v2 (same as Alice) | `src/tan.rs` |
| Placed models from entities | `src/decorations.rs` (`Catalog::load_placed`) |
| `--arena-model` | `src/arena/models.rs` (`explain`) |

Result: props and characters are placed and animate. Later fixes: 0.5.1 stopped drawing models the
map compiler already baked in; 0.5.2 used each named character's own head mesh
(`replacesurface`), which fixed distorted faces.
