# Phase 3 — Extractor

Version 0.4.0, app `ArenaVM-ef2-0.4.0`. **Done for X1 and X2.**

## Delivers

Stages X1 and X2 of the extractor (`ArenaVM/docs/EXTRACTOR.md`): maps, textures, models and
animation to glTF.

## Hand test

Open exported scenes in Blender and Godot.

## As built

| Item | Where |
|---|---|
| `--extract map\|model\|files`, glTF binary, manifest, notice, provenance stamp | `src/arena/extract.rs` ([extractor](../architecture/extractor.md)) |
| glTF writer | `src/arena/gltf.rs` |
| Blender add-on: Apply Lightmaps | `tools/blender/arenavm_tools.py` |
| F6 quick export | `src/arena/viewer.rs` |

Result: checked in Blender 5.2; **not yet checked in Godot**, which isn't installed here.
Differences from the design are on [deviations](../deviations/index.md). Feature:
[extractor](../features/extractor.md).
