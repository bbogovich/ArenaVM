# BSP formats

One reader for the map formats of the Quake 3 family. Each format is a row in a table of lump
positions and record layouts; the rest of the engine sees the same `Bsp`. Plan phases:
[1 Disc and world](../implementation-plan/phase-1-disc-and-world.md) (EF2) and
[9 More games](../implementation-plan/phase-9-more-games.md) (`IBSP`). File: `src/bsp.rs`
(inherited, generalised from Alice's single format).

**Items.** Realizes A-GEN-002; the map format decides the game (R-GEN-005 C4).

## Architecture Overview

`Layout::detect` reads the magic and version and picks a `Layout`. `parse_lumps` reads the lump
table, checks every lump against the file and each other, then decodes each lump with the offsets
the layout gives. For EF2, `Bsp::parse` then moves inline models into world space.

| Format | Game | Lumps | Vertex record | Notable differences |
|---|---|---|---|---|
| `FAKK` v42 (`FAKK_42`) | Alice (2000) | 20 | 44 bytes | Ritual's; surface record 108 bytes |
| `EF2!` v20 (`EF2_20`) | Elite Force II (2003) | 30 | **48 bytes**, fields moved (normal at 20, lightmap UV at 40, colour at 32) | Second lightmap bank (bit 30 of a surface's lightmap index), surface record 132 bytes, brush sides with the material first, brushes with the count first, terrain surfaces (kind 5), inline models stored around their entity's origin |
| `IBSP` v46 (`IBSP_46`) | Quake III Arena and relatives | 17 | 44 bytes | Implemented from the published format; loads and draws all 104 maps of the first Elite Force (since `8a9744c`) |

The EF2 layout was worked out from the map files themselves (comment on `EF2_20`).

### Data flow

```mermaid
flowchart LR
    B["map bytes"] --> L["Layout::detect<br/>magic + version"]
    L --> T["lump table<br/>bounded, no overlaps"]
    T --> SH["shaders"]
    T --> PL["planes, brush sides, brushes"]
    T --> LM["lightmaps 128×128×3<br/>(+ second bank, EF2)"]
    T --> SU["surfaces, vertices, indices"]
    T --> MO["models (*0 world, *N inline)"]
    T --> FO["fogs"]
    T --> EN["entities (text)"]
    T --> VI["visibility (leaves, nodes, PVS)"]
    SU & MO & EN --> P{"IBSP or EF2?"}
    P -->|yes| PI["place_inline_models:<br/>shift *N by its entity origin,<br/>copy each moved plane"]
    P -->|no| OUT["Bsp"]
    PI --> OUT
    OUT --> R["render::Scene"]
    OUT --> C["collision::World"]
    OUT --> W["script::world::World"]
```

### Logic flow: a surface to triangles

```mermaid
flowchart TD
    S["Bsp::triangulate(surface)"] --> K{"kind"}
    K -->|"5 TERRAIN"| T["terrain_tile: square grid,<br/>two triangles per cell"]
    K -->|"2 patch"| P["quadratic Bézier grid<br/>(bernstein) → triangles"]
    K -->|"1, 3 face/mesh"| F["indices relative to first_vertex"]
```

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Light-group pages and vertex colours (lumps 4, 22 to 27) | [lights](../features/lights.md) |
| Terrain tiles are cut with their holes (`555107e`) | [solidity](../features/solidity.md) |

## Key Symbols

| Symbol | Role |
|---|---|
| `Bsp` | The parsed map: models, fogs, shaders, vertices, indices, surfaces, lightmaps, entities, planes, brushes, visibility, world bounds |
| `Layout`, `VertexLayout` | Where each lump and field is, per format |
| `FAKK_42`, `EF2_20`, `IBSP_46` | The three layouts |
| `Bsp::parse` | Parse; for `IBSP` and `EF2!` also `place_inline_models` (#48; a `FAKK` map's models stay as stored) |
| `Bsp::place_inline_models`, `shift_model` | Move `*N` models, their vertices and their brushes' planes by the entity's `origin` |
| `Bsp::spawn` | Start point: `info_player_start` with the lowest `targetname`, raised 48; else the first vertex raised 64 |
| `Bsp::triangulate` | Triangles for faces, patches and terrain tiles |
| `TERRAIN` | Surface kind 5 (EF2 terrain) |
| `Difficulty` | The skill a map is loaded for; `allows` says whether an entity's spawn flags keep it in |
| `tokens` | Lexer shared by entity and material text |
| `MapVertex`, `Surface`, `Model`, `Fog`, `Plane`, `MapBrush`, `Shader` | Record types |

## API Reference

```rust
impl Bsp {
    pub fn parse(b: &[u8]) -> Result<Self>;
    pub fn spawn(&self) -> (Vec3, f32);          // eye position and yaw (radians)
    pub fn triangulate(&self, surface: &Surface) -> (Vec<MapVertex>, Vec<u16>);
}
pub fn tokens(s: &str) -> Result<Vec<String>>;
pub const TERRAIN: i32 = 5;
```

A surface over 60,000 vertices or 180,000 indices is refused ("Surface exceeds viewer mesh
capacity").

## Debugging

| Symptom | Check |
|---|---|
| "Unsupported BSP format" | Magic and version not in `Layout::detect`. Adding a game variant means adding one `Layout`. |
| A door, lift or trigger is in the wrong place | EF2 inline models must be moved to their entity's `origin`. Before 0.8.2 they all sat near the map's centre. Test: `an_inline_model_moves_to_its_origin_with_its_own_planes`. |
| A map fails to load | `arenavm --data <discs> --arena-check` names the map and the error. |
| Lighting wrong on some surfaces | Lightmap indices with bit 30 set address the second bank (EF2). |
| Start point odd | `Bsp::spawn` picks the `info_player_start` with the lowest `targetname`. |
