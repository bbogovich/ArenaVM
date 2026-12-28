# Extractor

Exports the player's own game files to modern formats for Godot, Blender and fan machinima: maps
and models as binary glTF (`.glb`), textures as PNG, sounds and music as they are. It is part of
the engine binary (`arenavm --extract`), so exports always match what the engine reads and draws.
Plan phase: [3 Extractor](../implementation-plan/phase-3-extractor.md) (stages X1 and X2). Design:
`ArenaVM/docs/EXTRACTOR.md`. Files:

| File | Role |
|---|---|
| `src/arena/extract.rs` | `run`: map, model and file exports; materials; lightmap atlas; skinned models with clips; bind-pose recovery; manifest and notice |
| `src/arena/gltf.rs` | A small glTF 2.0 binary writer (`Glb`) and the axis/unit conversion (`Space`) |
| `tools/blender/arenavm_tools.py` | Blender add-on: Object > ArenaVM: Apply Lightmaps |

Feature page: [extractor](../features/extractor.md).

**Items.** Realizes A-GEN-008; implements R-GEN-006.

**Known debt.** Its requirement is checked by hand only (#28).

## Architecture Overview

```sh
arenavm --data <discs> --extract map <name|all> --out <folder> [--lighting original|relight]
arenavm --data <discs> --extract model <path|all> --out <folder> [--anims idle,walk]
arenavm --data <discs> --extract files --out <folder>
```

`--unit-scale <metres per unit>` changes the scale (default 0.0254, an inch). Extraction works
for every game, Alice included (`arena::command` activates the Alice profile only for this).

### Data flow

```mermaid
flowchart LR
    A["Assets"] --> K{"kind"}
    K -->|map| M["export_map: world surfaces grouped by<br/>material; inline models as separate<br/>named nodes; placed props share one mesh;<br/>entities as empty nodes with extras"]
    K -->|model| D["export_model: TIKI → skinned mesh with<br/>joints and named animation clips (SKL/SKAN),<br/>or morph targets (TAN)"]
    K -->|files| F["export_files: images → PNG;<br/>WAV, MP3, OGG copied; skips code/ and the declared<br/>language folder's other languages"]
    M & D --> MAT["materials: base (diffuse) stage<br/>→ PBR; images once each"]
    M --> LM["lightmap atlas (overbright ×2)<br/>→ TEXCOORD_1, or lights with --lighting relight<br/>(KHR_lights_punctual)"]
    MAT & LM --> G["Glb::finish(roots, asset extras)"]
    G --> O["<out>/…/*.glb + PNGs"]
    O --> MF["manifest.json: each file, its source,<br/>source SHA-256, size"]
    O --> N["NOTICE.txt"]
```

### Provenance

Every exported scene carries `asset.extras.arenavm_source` with the game slug, the original path
and the original file's SHA-256. The plan is for the mod packager (Phase 8, not built) to refuse
any file with that stamp. `NOTICE.txt` in every output folder says the files are still the game's
content, for personal use, not to be redistributed or put in a published mod.

### Skinned models: recovering a bind pose

SKL meshes store each vertex as offsets per bone and keep no bind pose. `bind_pose` recovers one:
bones that share vertices were rigidly related when the model was authored, so the transform
carrying one bone's offsets onto another's is found with Horn's closed-form quaternion method
(`align`). Bones with too little shared data fall back to an idle pose. `skinning_error` reports
how far glTF's linear skinning lands from the engine's own, so a poor rig is visible.

### Logic flow

```mermaid
flowchart TD
    R["extract::run"] --> N["write NOTICE.txt"]
    N --> L["for each item"]
    L --> E{"result"}
    E -->|ok| OK["print OK, add to manifest"]
    E -->|"draws no surfaces"| SK["count skipped (pure data definitions)"]
    E -->|error| FA["print FAIL, count failed"]
    OK & SK & FA --> L
    L --> MF["write manifest.json"]
    MF --> X{"a named item failed?"}
    X -->|yes| ERR["error"]
    X -->|"no, or 'all'"| DONE["done"]
```

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `run`, `Options`, `Lighting` | `extract.rs` | Entry point and options |
| `export_map`, `export_model`, `export_files` | `extract.rs` | The three kinds |
| `stamp`, `digest`, `write`, `NOTICE` | `extract.rs` | Provenance, hashes, files, notice |
| `base_stage`, `material_for`, `lightmap_atlas` | `extract.rs` | Materials and baked light |
| `bind_pose`, `align`, `skinning_error` | `extract.rs` | Bind-pose recovery and its check |
| `Glb` | `gltf.rs` | Buffers, accessors, nodes, textures, lights, extensions; `finish` writes the container |
| `Space` | `gltf.rs` | Z-up units to Y-up metres |
| `ARENAVM_OT_apply_lightmaps` (`arenavm.apply_lightmaps`) | `tools/blender/arenavm_tools.py` | Multiplies the lightmap atlas on UV 1 into each material |

## API Reference

```rust
pub enum Lighting { Original, Relight }
pub struct Options { pub out: PathBuf, pub lighting: Lighting, pub anims: Vec<String>, pub scale: f32 }
pub fn run(assets: &mut Assets, kind: &str, name: &str, options: &Options) -> Result<()>;
pub fn bind_pose(skeleton: &Skeleton, fallback: &[Transform]) -> Vec<Transform>;
pub fn skinning_error(skeleton: &Skeleton, bind_world: &[Transform], pose_world: &[Transform]) -> f32;
// gltf.rs
impl Glb { pub fn finish(self, roots: &[usize], asset_extras: Value) -> Vec<u8>; }
```

## Debugging

| Symptom | Check |
|---|---|
| A model exports nothing | "draws no surfaces": many definitions are pure data (animation lists, AI tables). |
| Wrong scale in Blender or Godot | `--unit-scale`; default 0.0254 metres per unit. |
| Map looks flat in Blender | Install `tools/blender/arenavm_tools.py` (also in the app's `Resources`) and run Object > ArenaVM: Apply Lightmaps. glTF has no lightmap slot, so the atlas travels as an occlusion texture on UV set 1. |
| Quick export while playing | F6 exports the current map to `~/Documents/ArenaVM Exports/<game>`. |
| Known gaps | No vertex colours yet (terrain layers don't blend; baked props show at full brightness); every surface a definition names is exported, including hidden variants; no Godot `.tscn`; no RoQ video export; not yet checked in Godot. |
