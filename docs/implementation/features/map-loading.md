# EF2 map loading

## What

Every one of Elite Force II's 85 maps loads and draws from the raw contents of the player's two
discs: geometry, curved patches, terrain, lightmaps, materials, DDS textures, inline models (doors,
lifts, triggers) where the map puts them, and placed models.

Since `8a9744c` all 104 maps of the first Elite Force (GOG release) load and draw, sky boxes
included, and the gate checks them. They are viewable; only part of that game is played.

## How

1. `Assets::open` finds every `base` folder with `.pk3` files under the given folder (both discs),
   mounts them in file-name order, and aliases `loc/eng/` files to their plain names.
2. `Bsp::parse` picks the `EF2_20` layout (30 lumps, 48-byte vertices, a second lightmap bank,
   terrain surfaces) and, for EF2 as for `IBSP` (#48), moves each inline model `*N` from around its entity's `origin` into world
   space, copying each moved plane.
3. `texture::read_materials` parses every `.shader` file. EF2's `if`/`endif` blocks take the
   single-texture path (`materials::condition`).
4. `texture::resolve` maps a material's `.tga` names to the `.dds` files actually present;
   `dds::decode` decodes DXT3.
5. `render::Scene::load` builds batches, the lightmap atlas (overbright doubled, vertex light
   doubled too), draws every inline model, and places models from entities through
   `decorations` (`load_placed`), skipping models the map compiler already baked in
   (`make_static 1`).

## Where

| Step | File | Symbols |
|---|---|---|
| Discs | `src/assets.rs` | `Assets::open`, `discovered_packs`, `localise` |
| Map format | `src/bsp.rs` | `EF2_20`, `Layout::detect`, `Bsp::parse`, `place_inline_models`, `shift_model`, `TERRAIN` |
| Materials | `src/materials.rs`, `src/texture.rs` | `parse`, `condition`, `read_materials`, `resolve` |
| Textures | `src/dds.rs` | `decode` |
| Drawing | `src/render/load.rs`, `surfaces.rs` | `Scene::load`, `load_layers`, `world_stages` |
| Placed models | `src/decorations.rs`, `src/arena/models.rs` | `Catalog::load_placed`, `entity_model`, `class_index`, `baked_into_map` |

## Why

- **Raw disc layout.** The plan requires no installer unpacking: the discs hold plain `.pk3`
  archives under `Setup/Data/base`.
- **One layout row per format.** Adding EF2 meant adding one `Layout` entry; everything after the
  parser sees the same `Bsp`.
- **Inline models moved at parse time.** EF2 and the first Elite Force (`IBSP`, since #48) store one with an
  origin brush relative to its entity; Alice's (`FAKK`) stay as stored, her game placing them.
  Doing it in `Bsp::parse` means nothing else has to know. Before 0.8.2 they sat near the map's
  centre: doors out of place, most triggers unreachable.
- **Single-texture material path.** It is the one the game's authors wrote for hardware without
  multitexture, so nothing is invented.
- **Skip baked models.** Drawing them again caused flicker on chairs and tables (fixed in 0.5.1).
- **Vertex light doubled.** Baked vertex lighting is stored like lightmaps and needs the same
  overbright (0.5.1).

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --arena-check` | `85 maps, 0 failed` and the count of materials that resolve to an image |
| `arenavm --data <discs> --arena-sweep <folder>` | `85 maps drawn, 0 failed`; inspect the captures |
| `arenavm --data <discs> --map <map>` | Fly (V) through it; F2 toggles lighting; T prints materials in view |
| Unit tests in `src/bsp.rs`, `src/materials.rs` | `an_inline_model_moves_to_its_origin_with_its_own_planes`, `a_terrain_tile_is_a_grid_facing_up`, `conditions_select_the_single_texture_path` |

Known gaps: some decorative scrolling layers exist only on the multitexture path; placed models
are lit at full brightness (no light grid yet); two maps have more fog volumes than the
renderer's two.
