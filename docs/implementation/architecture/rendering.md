# Materials and rendering

How a map, its materials and the things in it reach the screen. The renderer is Looking Glass's
(macroquad over OpenGL, GLSL 100 shaders), made game-aware for EF2; since issue #3 the
renderer names no game and asks the running game what differs
([what a game declares for drawing](#what-a-game-declares-for-drawing)). Since `8c969d5` macroquad
is a patched, vendored copy (`vendor/macroquad`). Plan phases:
[1 Disc and world](../implementation-plan/phase-1-disc-and-world.md),
[2 Models](../implementation-plan/phase-2-models.md). Files:

| File | Role |
|---|---|
| `src/materials.rs` | Parses `.shader` scripts into `MaterialSpec`: stages, blends, waves, `tcMod`, `deformVertexes`, sky, portals, fog, conditional blocks |
| `src/texture.rs` | Reads every `.shader` file (`read_materials`), resolves a material to an image file (`resolve`), decodes images (`decode`), Alice's `.ftx` |
| `src/dds.rs` | DirectDraw Surface decoding: DXT1, DXT3 and DXT5, top mip level only |
| `src/render.rs` | `Scene` and the types it is made of (`Batch`, `Layer`, `DrawStats`); what the rest of the engine uses is re-exported here |
| `src/render/load.rs` | Building a level's scene: lightmap atlas, world batches, ropes, placed models, materials |
| `src/render/surfaces.rs` | A surface's sides, sorting, texture layers and sky pictures; a placed model's batches |
| `src/render/frame.rs` | Drawing a frame: the sky view, light groups, batches in their order |
| `src/render/batch_draw.rs` | Drawing one batch: culling and detail level, posing, shading and drawing its layers |
| `src/render/effects.rs`, `live.rs` | Weapons over the view, beams, script effects; props, characters and rope swing added in play |
| `src/render/pipelines.rs` | Shaders, blend pipelines, texture upload, depth handling |
| `src/render/checks.rs`, `billboard_tests.rs` | The render checks and captures; unit tests of turning, sorting and layering |
| `src/render/camera_portal.rs`, `sky_box.rs`, `parts.rs` | Linked views, sky boxes, models made of parts |
| `src/render/drawing.rs` | `Drawing`, what a game does differently when its world is drawn; `Drawing::NONE` |
| `src/games/alice/drawing.rs`, `map_props.rs` | Alice's `DRAWING`: her mirrors and portal figures, emitter opacity, placed models from level scripts |
| `src/render_fx.rs` | One transparent queue for world, skin, pickup and effect geometry, sorted and drawn once per frame |
| `src/environment.rs` | `Atmosphere`: distance fog, fog volumes, liquid |
| `vendor/macroquad/` | macroquad 0.4.14 with `QuadGl::draw` writing each flush's geometry once ([DEV-13](../deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad)) |

**Items.** Realizes A-GEN-003.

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
    A --> D{"lightmap_in_order?"}
    D -->|no| E["late_lightmap = index of the<br/>$lightmap stage"]
    D -->|yes (Alice)| F["late_lightmap = 0"]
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
| Placed models | From level scripts (`map_props::load`, declared as `placements`) | From entities and TIKI files (`Catalog::load_placed`, called by `Catalog::load`) |
| Sky rooms | Painted (unlit) | Lit normally |
| Sky camera | Found by scanning the script at load (`sky::origin`) | The script's choice each frame (`Scene::set_sky_view`); entities in the sky room drawn too (`Scene::sky_entities`) |
| Baked vertex lighting | As stored | Doubled, like lightmaps (overbright), since 0.5.1 |
| Fog volumes | At most two (error otherwise) | More than two: the largest two are drawn |
| Transform lookup | Linear search | Sorted list, binary search (hundreds of scripted models) |

Placed models are lit at full brightness; the map's light grid is not read yet (known gap).

### What a game declares for drawing

`Rules::drawing` is a `&'static Drawing` (`src/render/drawing.rs`): flags and function pointers
that `render.rs` and its modules, `render/camera_portal.rs`, `decorations.rs`, `tan.rs`, `environment.rs` and
`particles.rs` read through `games::active()`. `Drawing::NONE` is what Elite Force II and the
Quake 3 family declare; Alice declares `games::alice::drawing::DRAWING`.

| Field | What it gives when declared (Alice) |
|---|---|
| `brushes_about_origin` | A portal's brush model is stored about its entity's `origin` |
| `portal_cameras_need_targets` | A portal camera with nothing to aim at shows nothing |
| `portals_from_center` | A portal view turns about the aperture's centre, not its marker |
| `mirror` | Which apertures are mirrors, by map, brush entity and marker |
| `portal_figure` | Someone seen only through one aperture (the school's pupil, the Hatter's Cat), drawn by a returned closure |
| `folder_relative_skins` | A skin with a folder in its name is still under the model's folder |
| `lightmap_in_order` | A lightmap stage stays where the material puts it |
| `animated_never_culled`, `bare_backdrop` | Animated props are never culled; the sky backdrop is neither culled nor lit |
| `moving_never_culled` | A batch whose shader moves its vertices is never culled, instead of by widened bounds |
| `placed_sorted_by_origin` | A see-through placed model is sorted by its origin, not by the middle of each surface |
| `every_material_block` | Every `if` block of a material is drawn, whatever it asks of the renderer |
| `bare_sky_rooms`, `painted_skies` | Sky rooms come from the map alone, at full brightness |
| `draws_submodel` | Only the brush models a controller owns are drawn, besides the world, doors and ropes |
| `vertex_light_as_stored` | Vertex lighting is not doubled |
| `unsorted_transforms` | Model transforms are searched in the order given |
| `model_detail` | Vertex-animated models get levels of detail |
| `fog_volumes_must_fit` | More than two fog volumes is an error |
| `placements` | Placed models come from the level scripts |
| `emitters` | Which models' emitters are drawn and how: the altar weapons turned down, the lantern's clip, which emitter stops steam, which lives only in liquid |
| `still_clip` | The animation a placed model holds when it is not to move |
| `skies` | The sky rules of particular maps: which sky stays, offsets, rotation, openings, the sky camera |
| `sky_motions` | The pieces of a map's sky move |
| `rope_skin` | The skin of a rope whose brush names none, or names one that is not in the data (her vine); without it the rope is white |

Particles ask the game nothing about its state: `Steam::sync` takes "is this entity on" as a
closure, and `Steam::collected` takes each collectible's entity and whether it was taken.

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

### Models made in play

Placed models are built into batches once, at level load. Until `09d4e3d` only characters
(skeletal bodies, `Scene::add_live`) could be added later, so a model with no skeleton that a
spawner or script made in play (an item from `spawnnow`, a script's `spawn` of a static model)
existed in the world but drew nothing.

Since `09d4e3d`, `acting::show_prop` marks such an entity (`Ent::prop`) and queues it in
`World::new_props`; restoring a save queues the ones it re-creates. Each frame
`dress_new_bodies` in the game loop takes the queue, makes a `Placement::spawned` (the model
loaded with `Model::load`, posed at the entity's start origin, rotation and `scale`, its `parent`
the entity's renderer id `PLACED_BASE + id`) and hands it to `Scene::add_prop`. That builds the
batches with `placement_batches`, the same function the level load now uses for the map's placed
models, and loads any blend pipeline the level hadn't needed (`Scene::ready_materials`, shared
with `add_live`). From then on `World::render_id` gives the entity that id, so `transforms`, hiding
and `fades` move, hide and fade it like any placed model. It isn't solid.

```mermaid
flowchart LR
    SP["spawn_from / spawned<br/>(no skeleton)"] --> SH["acting::show_prop:<br/>Ent::prop, World::new_props"]
    SV["savestate::apply<br/>(entity re-created)"] --> SH
    SH --> DN["dress_new_bodies (game loop)"]
    DN --> PL["Placement::spawned<br/>Model::load, parent PLACED_BASE + id"]
    PL --> AP["Scene::add_prop"]
    AP --> PB["placement_batches<br/>(as at level load)"]
    AP --> RM["ready_materials"]
    PB --> D["drawn by World::render_id,<br/>transforms, fades"]
```

### Sky pass and sky cameras

Portal skies (`portalsky` surfaces) show a sky room elsewhere in the map from a sky camera. The
opaque pass of `Scene::draw` draws it first: the room's faces from the sky camera's own cluster,
moved into the view (an offset of `camera - origin` and the sky rotation), then cleared depth
before the world. Since `481551e`:

- the arena game loop hands the scene the sky camera the script has chosen each frame
  (`Scene::set_sky_view(origin, marker)`, from `World::sky_view`); without one, the scene keeps
  the origin `sky::origin` found at load;
- `Scene::sky_entities` adds the inline models, placed models and characters standing in the sky
  room, tested against the sky camera's visibility where they stand and carried into the sky
  view by the sky transform; the camera entity's own marker (`sky_marker`) is skipped. They are
  drawn after the room's faces, opaque first, then transparent with depth read-only. Alice gets
  none;
- the sky pass applies a plain `Atmosphere`, so the sky room is not fogged, while the loop sets
  the world's distance fog from `$world.farplane` (`Atmosphere::distance`).

Feature page: [skies and sky cameras](../features/skies.md).

### Transporter beams

Since `e24fcb9` the loop sets `Scene::beams` (renderer id, origin, rotation, shader, strength)
from `World::beams`, after `Scene::prepare_beam` has loaded each shader's layers once into
`beam_layers` (falling back to `transport`, and making any blend material the map lacked). In the
transparent pass, each beam's character batches with a live surface are drawn again with their
layers swapped for the beam's (`Layer::share`) and `DrawContext::fade` set to the strength. Feature
page: [transporter beam](../features/transporter-beam.md).

### Weapon effects

Since `b03b4dd` the game loop hands the renderer the sprites and beams of weapons, projectiles and
explosions as `fx::Draw` values (shader, `Shape::Sprite` or `Shape::Beam`, colour with alpha), in
two lists from `fx::draws`: in the world, and over the hands.

```mermaid
flowchart TD
    D["fx::draws → (world, over the hands)"] --> G["Scene::draw_effects: sort by shader,<br/>group equal shaders"]
    G --> L{"effect_layers has the shader?"}
    L -->|no| LL["load_layers once; None if no image"]
    L -->|yes| Q
    LL --> Q["quads, up to 16,000 per mesh:<br/>sprite = image size × scale (or absolute size),<br/>facing the view or lying flat, rolled;<br/>beam = from → to, turned to the view"]
    Q --> P["one pass per layer: Add → AlphaAdd,<br/>no depth write, vertex alpha × layer opacity"]
    P --> S["render_fx::submit (transparent, sorted)"]
```

The world's list is drawn after both `Scene::draw` passes and before `render_fx::finish`, so the
effects sort with the transparent surfaces; the list over the hands after
`Scene::draw_overlay`, at the hands' near plane (0.5), before a second `finish`. Additive layers
become `Blend::AlphaAdd` so an effect fades by its vertex alpha. A shader with no image found
draws nothing rather than the fallback. A view mode's screen shader is one more draw in the
list over the hands (below). Feature page: [weapon effects](../features/weapon-effects.md).

### View modes: full bright and the screen shader

Since `7d1539a` the view mode showing (`World::shown_view_mode`: [night vision](../features/night-vision.md)
when on, else the [tricorder's mode](../features/tricorder-view-modes.md)) changes the frame in
two ways:

| Effect | How |
|---|---|
| Full bright | When the mode's `global/viewmodes.txt` entry has `useFullBright` (`World::full_bright`; night vision only), the game loop ORs it into the F2 full-bright flag it passes to `render_fx::begin_view`, both `Scene::draw` passes and `draw_overlay`, so lightmaps and vertex light are left out |
| Screen shader | The longest `hud/<start of the mode's name>` that `Scene::has_shader` knows is drawn as an `fx::Shape::Quad` 3 units ahead of the eye, its corners fitted to the vertical fov (2% over) and the window's aspect, in the list over the hands. The hands' pass (near plane 0.5, depth cleared) now runs when there are hands **or** such a draw, and `draw_overlay` only with hands; nothing is drawn while a scene camera holds the view |

```mermaid
flowchart TD
    W["World::shown_view_mode"] --> FB{"useFullBright?"}
    FB -->|yes| F["fullbright = F2 || full_bright<br/>→ begin_view, Scene::draw, draw_overlay"]
    W --> HS{"hud/&lt;prefix&gt; shader?<br/>(no scene camera)"}
    HS -->|yes| Q["fx::Draw { Shape::Quad } in over_hands"]
    Q --> P["hands' pass: z_near 0.5;<br/>draw_overlay only with hands"]
    P --> DE["Scene::draw_effects → render_fx::finish"]
```

Before `7d1539a` the tricorder's tint was an absolute sprite 24 units across, added only when
the hands were drawn; a quad fitted to the view covers any window shape and needs no hands.

### The player's view: zoom and lean

Since `cda5733` the camera the game loop gives `Scene::draw` changes in two ways
([aim and zoom](../features/aim-zoom.md), [lean, holster and pause](../features/lean-holster-pause.md)):

| Change | How |
|---|---|
| Zoom | `Camera3D::fovy` for the player's view is `player_fovy`: the weapon's zoom fov, horizontal across 4:3 and turned into a vertical one as a scene camera's is, eased in over the weapon's `setzoomtime` (0.2 s if none, **assumed**). The hands aren't drawn while zoomed; the scope is a HUD screen ([interface](ui.md#hud-screens-the-scope-and-the-pause-sign)) |
| Lean | The eye is moved aside by the lean offset, and `Camera3D::up` is the world's up turned about the facing by the lean roll; the hands, drawn from `Arsenal::eye` and `Arsenal::rotation`, move and roll with it. A scene camera keeps the world's up |

Nothing in `Scene` changed: both are the camera it is handed.

### Culling and draw counts

`draw_batch` culls a batch (in `select_indices`) by the view frustum (its bounds, then each part's) and by the BSP
visibility of the view's cluster. Since `daac0ba`, batches whose shader moves vertices
(`Deform::moves_vertices`) are culled too, on bounds widened by the sum of `Deform::reach` over
their deforms (unless the game declares `moving_never_culled`, as Alice does); only batches with `motion` skip culling, and moving batches still skip detail
levels. Every layer drawn adds one to `DrawStats::draws`, and every pass queued for `render_fx`
one more; `DrawStats::cluster` is the view's cluster (since `c5d0a79`).

Each draw call is a macroquad `draw_mesh`. In the vendored macroquad, `QuadGl::draw` gathers a
flush's vertices and rebased `u32` indices into one buffer pair per flush in the frame
(`FlushBuffers`), writes each once, and draws every call at its offset; `end_frame` resets the
count. Before `8c969d5` every draw call had its own buffer pair rewritten just before drawing,
and macOS's GL driver submitted its command buffer at each write. Feature page:
[performance and draw batching](../features/performance.md).

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Each surface shows only the side its material's `cull` says (EF2) | [solidity](../features/solidity.md), [game profiles](game-profiles.md) |
| Named light groups added to lightmaps and vertex colours | [lights](../features/lights.md) |
| Viewscreens and windows onto other places (`portal_surface`) | [viewscreens](../features/viewscreens.md) |
| Rain, snow and lens flares | [weather](../features/weather.md), [effects](../features/effects.md) |
| A resolve copy only for multisampled render targets (vendored macroquad) | [DEV-13](../deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `MaterialSpec` | `texture.rs` | Candidates, flags (hidden, unlit, transparent, sky, portals), deforms, fog, stages |
| `materials::parse`, `lines`, `condition` | `materials.rs` | Material text to specs; `if` handling |
| `Stage`, `Blend`, `Wave`, `TcMod`, `Deform`, `FaceSide` | `materials.rs` | Stage model |
| `texture::resolve`, `decode`, `read_materials` | `texture.rs` | Name → file → pixels |
| `dds::decode` | `dds.rs` | DXT blocks to RGBA |
| `Scene` | `render.rs` | Everything drawn for a map |
| `Scene::load`, `from_parts` | `render/load.rs` | Build a scene from a map; `from_parts` calls `light_atlas`, `drawn_models`, `world_batches`, `rope_batches`, `placed_models`, `finish_batches`, `scene_materials` |
| `load_layers`, `world_stages` | `render/surfaces.rs` | Stage handling, late lightmap |
| `draw_batch` | `render/batch_draw.rs` | One batch: `select_indices`, `pose`, `face_sprites`, `drop_hidden_faces`, `sort_triangles`, then each layer by `shade_layer` and `fading_pass`, `effects_pass` or `draw_layer` |
| `Scene::draw`, `draw_overlay`, `add_live`, `play_vertex_clip`, `set_overlay` | `render/frame.rs` (`draw`), `live.rs` (`add_live`), `effects.rs` (the rest) | Per-frame drawing; live characters; the weapon viewmodel drawn on top |
| `Scene::add_prop`, `placement_batches`, `Scene::ready_materials` | `render/live.rs`, `surfaces.rs`, `effects.rs` | A model with no skeleton made in play; one placed model's batches (level load and `add_prop`); blend pipelines built on demand (since `09d4e3d`) |
| `Placement::spawned`, `Model::load` | `decorations.rs` | A model made in play, posed and parented to its entity; a definition's resting model (since `09d4e3d`) |
| `DrawStats` | `render.rs` | Batches, culled, triangles, detail saved, draw calls (`draws`), the view's `cluster` |
| `Deform::reach`, `Deform::moves_vertices` | `materials.rs` | How far a deform moves a vertex, for widened cull bounds |
| `Scene::set_sky_view`, `sky_entities`, `sky_marker`, `set_sky_origin` | `render/frame.rs` | The sky camera chosen by the script; what stands in the sky room; the load-time origin |
| `Scene::beams`, `prepare_beam`, `beam_layers`, `Layer::share` | `render/effects.rs`, `frame.rs`, `render.rs` | Transporter beams over characters |
| `Scene::draw_effects`, `effect_layers` | `render/effects.rs` | Weapon effects' sprites and beams, batched per shader layer through `render_fx`; each effect shader's layers, loaded once |
| `Scene::has_shader` | `render/effects.rs` | Whether the game's shaders define a name (the view-mode tint) |
| `fx::Draw`, `fx::Shape` | `arena/script/fx.rs` | One effect to draw: shader, sprite, beam or (since `7d1539a`) `Quad` by its four corners, colour |
| `player_fovy`, `lean_offset`, `lean_roll` (`Game`) | `arena/viewer/` (`draw.rs`, `player.rs`, `step.rs`) | The player's vertical fov eased to a weapon's zoom; the leaned eye and the roll of the camera's up (since `cda5733`) |
| `World::shown_view_mode`, `World::full_bright` | `arena/script/world.rs` | The view mode showing; whether it draws the world unlit at full brightness (since `7d1539a`) |
| `upload` (`pub(crate)`) | `render/pipelines.rs` | An image to a tiling texture; also used by menu models |
| `Atmosphere` | `environment.rs` | Distance fog (`distance`: colour and distance), volumes, liquid |
| `QuadGl::draw`, `FlushBuffers`, `frame_flushes` | `vendor/macroquad/src/quad_gl.rs` | One vertex and index buffer per flush, written once |
| `Scene::fades`, `DrawContext::fade` | `render.rs` | Models part way through fading, by id; the opacity of the batch being drawn |
| `render_fx::filter_fade` | `render_fx.rs` | How far a multiplying layer fades to neutral at an opacity |
| `render_fx::begin_view`, `submit`, `finish`, `pass`, `register`, `skin` | `render_fx.rs` | The transparent queue |
| `depth_read_only` | `render/pipelines.rs` | Works round miniquad 0.4.8's depth-mask handling for transparent passes |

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
    pub fn add_prop(&mut self, assets: &mut Assets, placement: &Placement);   // made in play (09d4e3d)
    pub fn play_vertex_clip(&mut self, assets: &mut Assets, id: usize, clip: &str, time: f32, looping: bool) -> bool;
    pub fn set_sky_view(&mut self, origin: Option<Vec3>, marker: Option<usize>);   // marker: left out of the sky
    pub fn prepare_beam(&mut self, assets: &mut Assets, shader: &str);              // before `beams` names it
    pub fn draw_effects(&mut self, assets: &mut Assets, eye: Vec3, forward: Vec3, time: f32,
                        draws: &[crate::arena::script::fx::Draw]);   // into the transparent queue
    pub fn has_shader(&self, name: &str) -> bool;
}
pub struct Scene {
    // …
    pub stats: DrawStats,
    pub fades: Vec<(usize, f32)>,   // (batch id, opacity), sorted by id; only the arena path sets it
    pub beams: Vec<(usize, Vec3, Quat, String, f32)>,   // (batch id, origin, rotation, shader, strength)
}
pub struct DrawStats {
    pub batches: usize, pub culled: usize, pub triangles: usize, pub detail_saved: usize,
    pub draws: usize,             // draw calls, counting passes handed to render_fx
    pub cluster: Option<usize>,   // none: no visibility data, or the eye outside the world
}
// materials.rs
impl Deform { pub fn reach(&self, size: f32) -> f32; }   // size: the bounds' diagonal
// render_fx.rs
pub fn begin_view(camera: &Camera3D, time: f32, atmosphere: &Atmosphere, fullbright: bool);   // F2 or a useFullBright view mode
pub fn submit(passes: Vec<Pass>, transparent: bool);
pub fn finish() -> (usize, usize);
pub fn filter_fade(blend: Blend, alpha: f32) -> f32;
```

```rust
// arena/script/fx.rs
pub enum Shape {
    Sprite { center: Vec3, scale: f32, absolute: bool, roll: f32, facing: Option<Vec3> },
    Beam { from: Vec3, to: Vec3, width: f32 },
    Quad { corners: [Vec3; 4] },   // top left, top right, bottom right, bottom left (7d1539a)
}
// decorations.rs (since 09d4e3d)
impl Placement {
    pub fn spawned(assets: &mut Assets, path: &str, id: usize, origin: Vec3, rotation: Quat,
                   scale: f32) -> Option<Self>;   // path under models/ or from inside it; None: draws nothing
}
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
| A spawned item or static model isn't drawn | Since `09d4e3d` it should be: is `Ent::prop` set (`show_prop`, called only for a `.tik` with no skeleton)? `Model {path}: …` in the output means its definition didn't load. A wrong skin: see [models](models.md#surface-skins-in-a-setup-block). |
| A map draws badly on the GPU but loads | `--arena-sweep <folder>` writes a capture per map. |
| A view is slow | `ARENAVM_TRACE_FRAME=1` with `--view-from` and `--frames 200`: surfaces, tris, draws and cluster per frame. On macOS frame time follows `draws`. See [how to measure](../features/performance.md#how-to-measure). |
| Waving plants or sprites pop out at the screen edge | Their widened bounds are too small: check `Deform::reach` for that deform. |
| No sky, or the wrong sky room | Does the script name a sky camera (`rendereffects +skyorigin`) or the map a `script_skyorigin`? Some maps' data has no sky (secret1, secret2). |
| The sky camera's own brush shows in the sky | `World::sky_view` gives its renderer id; `sky_marker` must match it. |
| A transporter beam is missing | `Scene::beam_layers` holds `None` when neither the named shader nor `transport` loaded. |
| A weapon effect is missing | `Scene::effect_layers` holds `None` for its shader when no image was found (it is also in `Scene::missing`). Effects are drawn only between `render_fx::begin_view` and `finish`. |
| An effect is cut by a nearby wall | Effects linked to the hands are drawn over them; others are in the world and depth-tested. |
| An effect is too big or too small | Sprite size is the shader's first image size times `scale` (assumed); see [deviations](../deviations/index.md#assumed-values-not-deviations-but-not-measured). |
| Night vision shows no green screen | Is `hud/nightvision` among the shaders (`Scene::has_shader`)? The quad isn't drawn under a scene camera. The F8 dump's `view mode:` line says which mode shows. |
| The world is unlit and flat with F2 off | A `useFullBright` view mode is showing (night vision); `World::full_bright`. |
| A view-mode tint leaves the window's edges | Before `7d1539a` it was a fixed sprite; the quad is fitted to the fov and aspect each frame. |
| Drawing differs after a macroquad change | Compare an Alice capture before and after; the vendored change was byte-identical on skool1. |
