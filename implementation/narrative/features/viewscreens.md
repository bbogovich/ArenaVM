# Viewscreens and windows onto other places

## What

Since `338f707` Elite Force II's `portal_surface` screens show the view of the `portal_camera`
they are linked to, and follow scripts that switch it. They were black, so some characters who
speak from a screen never appeared. Since `7dd2e77` they draw without a large slowdown: the
window library resolved every render target after every draw call; the vendored copy now resolves
only multisampled ones ([deviations](../deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad)).

## How

`World::portal_links` pairs each surface with its camera (the camera looks at its own target, or
along its angles), and the renderer's camera-portal code (`src/render/camera_portal.rs`) draws it.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::portal_links` |
| `src/render/camera_portal.rs` | The linked view |
| `vendor/macroquad/` | Render targets resolved only when multisampled |

## Why

The maps link each screen to a camera; the engine already had Looking Glass's portal drawing for
Alice to build on.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_viewscreen_shows_the_camera_it_was_last_given` (`world.rs`) | Pass |
