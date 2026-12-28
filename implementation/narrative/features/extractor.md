# Extractor

Items: R-GEN-006, A-GEN-008.

## What

Exports the player's own copy of a game for use in Blender and Godot: whole maps as glTF scenes
with materials, lightmaps, separate movable parts and entity markers; models as skinned meshes
with named animation clips; textures as PNG; sounds and music as they are. For personal use and
fan machinima.

```sh
arenavm --data <discs> --extract map <name|all> --out <folder> [--lighting relight] [--unit-scale 0.0254]
arenavm --data <discs> --extract model <path|all> --out <folder> [--anims idle,walk]
arenavm --data <discs> --extract files --out <folder>
```

F6 while playing exports the current map to `~/Documents/ArenaVM Exports/<game>`.

## How

- **Maps**: world surfaces grouped by material; inline models as separate named nodes (so a door
  can be animated); placed props sharing one mesh per model in their first frame; every entity as
  an empty node with its keys in `extras`. Lightmaps as one atlas on `TEXCOORD_1`, or with
  `--lighting relight` none, and light entities as `KHR_lights_punctual` lights.
- **Models**: SKL meshes as glTF skins, one joint per bone, with each clip as a named animation;
  the bind pose the format doesn't store is recovered from shared vertices, and the skinning error
  is reported. TAN meshes use morph targets.
- **Files**: images decoded to PNG; WAV, MP3 and OGG copied. `code/` and non-English `loc/` are
  skipped.
- **Every folder** gets `NOTICE.txt` and `manifest.json` (each file, its source path, the
  source's SHA-256, its size). Every scene carries `asset.extras.arenavm_source` (game, path,
  SHA-256).
- **Blender**: `tools/blender/arenavm_tools.py` adds Object > ArenaVM: Apply Lightmaps, which
  multiplies the atlas into each material.

## Where

| File | Symbols |
|---|---|
| `src/arena/extract.rs` | `run`, `Options`, `Lighting`, `export_map`, `export_model`, `export_files`, `stamp`, `bind_pose`, `align`, `skinning_error`, `lightmap_atlas`, `base_stage` |
| `src/arena/gltf.rs` | `Glb`, `Space` |
| `src/arena/mod.rs` | `--extract`, `--out`, `--lighting`, `--anims`, `--unit-scale` |
| `src/arena/viewer/report.rs` | F6, `export_folder` |
| `tools/blender/arenavm_tools.py` | `ARENAVM_OT_apply_lightmaps` |
| `tools/build_bundle.py` | Copies the add-on into each app's `Resources` |

## Why

- **Inside the engine, not a separate tool.** Exports use the engine's own readers, so they match
  what the engine draws; a second reading of each format would drift (decision in
  `ArenaVM/docs/EXTRACTOR.md`; see [deviations](../deviations/index.md)).
- **glTF binary.** Blender and Godot both import it natively.
- **Real skins, not morph targets**, for skeletal models: smaller, and editable as rigs.
- **Own glTF writer.** Only what the extractor needs, with no extra dependency.
- **Provenance stamp and notice.** Converted files are still the rights holders' content. The
  stamp lets the planned mod packager refuse them.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --extract map ent-training1 --out <folder>` | `OK ent-training1`, a `.glb`, `NOTICE.txt`, `manifest.json` |
| Open the `.glb` in Blender, run Apply Lightmaps | The map as the game lit it |
| `arenavm --data <discs> --extract model all --out <folder>` | Counts written, skipped (draw nothing) and failed |
| Unit tests in `src/arena/extract.rs`, `src/arena/gltf.rs` | `the_container_is_well_formed_and_chunks_are_aligned`, `z_up_inches_become_y_up_metres`, `a_shared_vertex_set_gives_the_authored_bind_and_exact_skinning`, `alignment_recovers_a_known_rigid_transform` |

Checked in Blender 5.2; **not yet checked in Godot** (not installed). Known gaps: no vertex
colours, no Godot `.tscn`, no RoQ video export, hidden surface variants exported.
