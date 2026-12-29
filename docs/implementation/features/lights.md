# Switched, flickering and moving lights

## What

Since `c2e4fb5` and `b978631` the light of each named group, kept on lightmap pages of its own
(lumps 4, 24, 25 and 27), is added at the level `light_lightstyle`, `light_intensity` and
`light_fade` ask for (T-37); terrain and baked models follow through the groups' vertex colours
(lumps 22, 23 and 26). Before, those lights were missing. Light too bright is scaled down with
its hue kept; that the game does the same as it runs is **assumed**. Emitters' `dlight`, muzzle
flashes' `tagdlight` and scripts' `lightOn` light what is around them: the eight that matter most
to the view are drawn, with Looking Glass's falloff, not one read from Elite Force II.

## How

`bsp::LightGroups` reads the pages, `lights.rs` holds each group's level and style (a letter every
0.05 s, `a` dark and `z` full, `gamex86.dll` `0x10360bc8`), and `lighting.rs` draws the moving
lights.

## Where

| File | Symbols |
|---|---|
| `src/bsp.rs` | `LightGroups`, `LightVertices`, `add_light` |
| `src/arena/script/lights.rs` | `named`, `STEP` |
| `src/render/frame.rs` | `light_groups` |
| `src/lighting.rs` | Moving lights |

## Why

Many levels switch or flicker their lights (1,398 calls, `DLL_TASKS.md` T-37).

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_style_goes_round_a_letter_each_server_frame_or_stops_at_its_end`, `a_level_ends_a_style_and_a_fade_takes_its_time` (`lights.rs`) | Pass |
| Unit tests `light_that_is_too_bright_keeps_its_hue`, `a_surface_lit_by_vertex_has_each_groups_colours` (`bsp.rs`), `a_script_turns_on_the_light_an_entity_carries` (`world.rs`) | Pass |
