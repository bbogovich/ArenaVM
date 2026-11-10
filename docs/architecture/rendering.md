# Materials and rendering

How a map, its materials and the things in it reach the screen. The renderer is Looking Glass's
(macroquad over OpenGL, GLSL 100 shaders), made game-aware for EF2. Plan phases:
[1 Disc and world](../implementation-plan/phase-1-disc-and-world.md),
[2 Models](../implementation-plan/phase-2-models.md). Files:

| File | Role |
|---|---|
| `src/materials.rs` | Parses `.shader` scripts into `MaterialSpec`: stages, blends, waves, `tcMod`, `deformVertexes`, sky, portals, fog, conditional blocks |
| `src/texture.rs` | Reads every `.shader` file (`read_materials`), resolves a material to an image file (`resolve`), decodes images (`decode`), Alice's `.ftx` |
| `src/dds.rs` | DirectDraw Surface decoding: DXT1, DXT3 and DXT5, top mip level only |
| `src/render.rs` | `Scene`: world batches per material, lightmap atlas, inline and placed models, live characters, sky, overlays |
| `src/render_fx.rs` | One transparent queue for world, skin, pickup and effect geometry, sorted and drawn once per frame |

## Architecture Overview

### Data flow

```mermaid
flowchart LR
    SF["scripts/*.shader"] --> RM["texture::read_materials<br/>→ materials::parse"]
    RM --> SP["MaterialSpec per name"]
    BSP["Bsp surfaces"] --> SC["Scene::load / from_parts"]
    SP --> LL["load_layers:<br/>stages → Layers"]
    LL --> RS["texture::resolve<br/>stem + .ftx .tga .jpg .png .dds"]
    RS --> DE["texture::decode<br/>dds::decode (EF2: DXT3)"]
    DE --> UP["upload → Texture2D (cached)"]
    SC --> BA["Batches (opaque)"]
    SC --> AT["lightmap atlas<br/>overbright ×2"]
    UP --> BA
    BA --> DR["Scene::draw"]
    AT --> DR
    DR --> FX["render_fx queue<br/>(transparent)"]
    FX --> SCR["frame"]
```

EF2's shader scripts name `.tga` images, but its textures are `.dds` (5,854 of them, all DXT3).
`texture::resolve` tries each extension on the stem, so the scripts work unchanged.

### Logic flow: a material's stages to drawn layers

```mermaid
flowchart TD
    A["load_layers(spec)"] --> B{"a $lightmap stage?"}
    B -->|yes| C["lightmapped"]
    A --> D{"game is Alice?"}
    D -->|no| E["late_lightmap = index of the<br/>$lightmap stage"]
    D -->|yes| F["late_lightmap = 0"]
    A --> G["world_stages: drop $lightmap and<br/>unsupported stages; a lightmapped opaque<br/>base gets a white stage first"]
    G --> H["each stage → Layer"]
    H --> I{"lit?"}
    I -->|"first stage, lightmapped or not identity,<br/>material not unlit"| J["lit"]
    I -->|"index < late_lightmap"| J
    I -->|otherwise| K["unlit"]
```

A lightmap stage after other stages multiplies everything drawn before it. Lighting each earlier
layer gives the same result, `(a + b) × l = a × l + b × l`, which is how EF2 materials with a late
lightmap stage are drawn.

### Conditional material blocks (EF2)

EF2 shader scripts contain `if <feature>` … `endif` blocks. `materials::condition` answers yes only
to `novertexlight`, `detail`, `no_mtex` and `nomtex`. Multitexture (`mtex`) answers no, so a
material takes the single-texture path its authors wrote for hardware without it. Nothing is
invented; a few decorative scrolling layers that exist only on the multitexture path are missing
(known gap).

### Game-specific rendering

| Behaviour | Alice | EF2 and others |
|---|---|---|
| Inline map models drawn | Only those a level controller owns, plus doors and ropes | All of them |
| Placed models | From level scripts (`Catalog::load` in `src/decorations.rs`) | From entities and TIKI files (`Catalog::load_placed`, called by `Catalog::load`) |
| Sky rooms | Painted (unlit) | Lit normally |
| Baked vertex lighting | As stored | Doubled, like lightmaps (overbright), since 0.5.1 |
| Fog volumes | At most two (error otherwise) | More than two: the largest two are drawn |
| Transform lookup | Linear search | Sorted list, binary search (hundreds of scripted models) |

Placed models are lit at full brightness; the map's light grid is not read yet (known gap).

### Entity fades

Since `1473278` the arena game loop sets `Scene::fades` each frame from `World::fades()`: the
renderer ids of models and characters a script has made part see-through, with their opacity,
sorted by id. `Scene::draw` looks each batch up (binary search) and draws a batch with opacity
below 1 in the transparent pass, not the opaque one, with `DrawContext::fade` set. In
`draw_batch` each of its layers then goes through `render_fx` as Alice's translucent skins do:

| Layer | Drawn as |
|---|---|
| Opaque | Alpha blended; vertex alpha × opacity |
| Already blended | Its own blend; vertex alpha × opacity |
| Multiplying (`Filter`, `DoubleFilter` and their factor forms) | Faded towards the blend's neutral colour by `render_fx::filter_fade` |
| All | No alpha test, no depth write, no depth-equal test |

Alice never sets `Scene::fades`, so its drawing is unchanged; `filter_fade` is the same function
Alice's skins use (`skin_timed`). Feature page: [fading](../features/fading.md).

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `MaterialSpec` | `texture.rs` | Candidates, flags (hidden, unlit, transparent, sky, portals), deforms, fog, stages |
| `materials::parse`, `lines`, `condition` | `materials.rs` | Material text to specs; `if` handling |
| `Stage`, `Blend`, `Wave`, `TcMod`, `Deform`, `FaceSide` | `materials.rs` | Stage model |
| `texture::resolve`, `decode`, `read_materials` | `texture.rs` | Name → file → pixels |
| `dds::decode` | `dds.rs` | DXT blocks to RGBA |
| `Scene` | `render.rs` | Everything drawn for a map |
| `Scene::load`, `from_parts` | `render.rs` | Build a scene from a map |
| `load_layers`, `world_stages` | `render.rs` | Stage handling, late lightmap |
| `Scene::draw`, `draw_overlay`, `add_live`, `play_vertex_clip`, `set_overlay` | `render.rs` | Per-frame drawing; live characters; the weapon viewmodel drawn on top |
| `DrawStats` | `render.rs` | Batches, culled, triangles |
| `Scene::fades`, `DrawContext::fade` | `render.rs` | Models part way through fading, by id; the opacity of the batch being drawn |
| `render_fx::filter_fade` | `render_fx.rs` | How far a multiplying layer fades to neutral at an opacity |
| `render_fx::begin_view`, `submit`, `finish`, `pass`, `register`, `skin` | `render_fx.rs` | The transparent queue |
| `depth_read_only` | `render.rs` | Works round miniquad 0.4.8's depth-mask handling for transparent passes |

## API Reference

```rust
// texture.rs
pub fn read_materials(assets: &mut Assets) -> Result<BTreeMap<String, MaterialSpec>>;
pub fn resolve(assets: &Assets, name: &str, specs: &BTreeMap<String, MaterialSpec>) -> Option<String>;
pub fn decode(assets: &mut Assets, name: &str) -> Result<RgbaImage>;
// dds.rs
pub fn decode(b: &[u8]) -> Result<RgbaImage>;
// render.rs
impl Scene {
    pub fn load(assets: &mut Assets, name: &str) -> Result<Self>;
    pub fn draw(&mut self, camera: Vec3, time: f32, fullbright: bool, transparent: bool,
                transforms: &[(usize, Vec3, Quat)]);   // called twice: opaque, then transparent
    pub fn add_live(&mut self, assets: &mut Assets, id: usize, rig: &Rig) -> Vec<LiveHandle>;
    pub fn play_vertex_clip(&mut self, assets: &mut Assets, id: usize, clip: &str, time: f32, looping: bool) -> bool;
}
pub struct Scene {
    // …
    pub fades: Vec<(usize, f32)>,   // (batch id, opacity), sorted by id; only the arena path sets it
}
// render_fx.rs
pub fn begin_view(camera: &Camera3D, time: f32, atmosphere: &Atmosphere, fullbright: bool);
pub fn submit(passes: Vec<Pass>, transparent: bool);
pub fn finish() -> (usize, usize);
pub fn filter_fade(blend: Blend, alpha: f32) -> f32;
```

`transforms` holds `(batch id, position, rotation)` for every moved model, from
`World::transforms`; outside Alice it must be sorted by id.

## Debugging

| Symptom | Check |
|---|---|
| A surface is the fallback (purple-check) texture | `--arena-check` prints, per map, how many materials resolve to an image. `Scene::missing` lists the names. |
| Which material is that? | Press **T** in the viewer: materials along the view centre are printed. `ARENAVM_PROBE="px py ..."` names materials at window fractions. |
| Lighting looks wrong | **F2** toggles full bright. Compare with the material's stages: is the lightmap stage late? |
| Transparent things missing | Before 0.8.2 transparent surfaces were silently dropped; they go through `render_fx` now. |
| Flicker on props | Models the map compiler already baked in must not be drawn again (`models::baked_into_map`, fixed in 0.5.1). |
| A fading character draws solid, or hides what is behind it | Is it in `Scene::fades`? Ids must be sorted (`World::fades` sorts and dedups). A fading batch must be in the transparent pass, with no depth write. |
| A dark outline where something faded out | A multiplying layer not faded to neutral: `filter_fade` covers `Filter`, `DoubleFilter` and their factor forms. |
| A map draws badly on the GPU but loads | `--arena-sweep <folder>` writes a capture per map. |
