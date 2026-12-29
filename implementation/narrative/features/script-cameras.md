# Script cameras

## What

Scenes that a level script stages are seen through the script's own cameras: a camera entity
placed in the map or moved along a `.cam` path, with its field of view, cut to and away from by
the script, with letterbox bars and screen fades. Since `4650e3f` a scene is framed as it was on
the game's 4:3 screen: a wider window keeps the 4:3 height and shows more at the sides, so
nothing is cropped top and bottom.

Since `5bbe7ac` and `2f4c03d` scene cameras tilt, take each path node's field of view and target,
and move on the game's B-spline ([paths and path cameras](paths-and-cameras.md)).

## How

1. **Cueing.** `cuecamera <camera>` makes a camera entity the active view
   (`World::active_camera`); `cueplayer` returns to the player's eyes. A cinematic's own camera
   (`CinRun::view`) takes precedence while one runs.
2. **Moving.** `$cam.load <file>` reads `cams/<file>.cam` (`parse_camera_path`) into a path
   entity of that name. `follow <path>` puts the camera on a path (`CameraRig`): a loaded `.cam`
   path, or the chain of nodes linked by `target` (`World::chain_nodes`). `cut` restarts the path
   from now. Otherwise the camera stands at its origin with its `angles`.
3. **Field of view.** `fov <degrees>` sets it; `interpolatefov <degrees> <time>` blends to it.
   `World::view()` gives position, yaw, pitch and the fov at this moment.
4. **Letterbox and fades.** `letterbox <time>` brings bars to 0.14 of the screen height each
   (**assumed**); `clearletterbox <time>` removes them. `cam_fadeout` and `cam_fadein <time> r g
   b` darken the screen to a colour and back (`World::fade`). Since issue #75 a fifth argument is
   the strength the colour goes to (`cam_fadeout`) or comes from (`cam_fadein`), from 0 to 1, 1 if
   left out; a fade already up starts from where it is. `secret1`'s lightning asks for about 0.1 to
   0.35. The sixth argument is 0 in every call seen and its meaning is open.
5. **Framing (game loop).** The script's fov is horizontal, across a 4:3 screen; macroquad's is
   vertical. The loop converts with an aspect of the window's own, capped at 4:3 (`min(4/3)`), and
   clamps the fov to 10–150°. On a 16:9 window the vertical extent is what it was on 4:3, and
   the extra width shows more at the sides (Hor+). The player's own view (75°, vertical) is
   unchanged.
6. **Tracing.** `ARENAVM_TRACE_VIEW=1` prints `view <time> at <position> yaw <deg> pitch <deg>
   fov <deg>` each frame a scene camera is active. While flying (V), no scene camera is used.

```mermaid
flowchart TD
    S["cuecamera / follow / cut / fov / interpolatefov"] --> W["World::active_camera, Ent::camera,<br/>Ent::fov, fov_blend"]
    CIN["CinRun::view (cinematic)"] --> V
    W --> V["World::view() → View<br/>position, yaw, pitch, fov"]
    V --> TR{"ARENAVM_TRACE_VIEW?"}
    TR -->|yes| P["print view line"]
    V --> F["fovy = 2·atan(tan(fov/2) / min(aspect, 4/3))"]
    F --> D["draw; letterbox bars 0.14 each; World::fade"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `View`, `Fade`, `CameraRig`, `World::view`, `World::fade`, `World::letterbox`, `World::active_camera`, `parse_camera_path`, `chain_nodes`; `cuecamera`, `cueplayer`, `letterbox`, `clearletterbox`, `cam_fadeout`, `cam_fadein`; `$cam.load`, `follow`, `cut`, `fov`, `interpolatefov` (all in `commands/camera.rs`) |
| `src/arena/actors/cin.rs` | `.kfc` camera paths for cinematics |
| `src/arena/viewer/draw.rs` | The fov conversion, `ARENAVM_TRACE_VIEW`, letterbox and fade drawing in `run` |

## Why

- **Keep the 4:3 height.** The games' scenes were composed for a 4:3 screen with a horizontal
  fov. Converting with the window's own aspect cropped every scene on a wide window by about a
  quarter top and bottom, then the letterbox cropped more: faces were cut off. Holding the 4:3
  height keeps what the scene's makers framed, and the letterbox covers what it did on 4:3.
- **Wider shows more, not less.** Hor+ is how wide screens are usually handled for content made
  at 4:3; nothing in the frame is lost.
- **Bars of 0.14.** The bar height is not stored in the data; 0.14 of the height each is
  **assumed**.

!!! note "Open: one shot still looks over a head"
    A hand test reported a scene on an Enterprise visit framed over the top of the player
    character's head. The crop is fixed; what remains follows from the camera data itself (the
    camera sits at about the character's head height, almost on its line to the other
    speaker). It has not been compared with the original game, so whether the game frames it
    differently (for example by placing characters or the camera another way) is open. Noted in
    `docs/games/ef2/KNOWN_ISSUES.md` on the `arenavm` branch.

## How to test

| Test | Expect |
|---|---|
| Unit tests `camera_paths_parse_and_interpolate`, `a_map_path_follows_its_targets_and_survives_a_loop` (`src/arena/script/world.rs`, `commands/camera.rs`) | `.cam` paths parse and are sampled between nodes; a node chain that loops back stops |
| `ARENAVM_TRACE_VIEW=1 arenavm --data <discs> --map <map> --frames N` | One `view …` line per frame while a scene camera is active |
| `arenavm --data <discs> --map <map> --frames N --capture out.png` on a wide window, at a scene | Faces whole in frame; the bars cover the same share of the picture as on 4:3 |
| Hand test: any scene, in a 16:9 and a 4:3 window | The same picture top to bottom; the wide window shows more at the sides |

A camera cued without `cinematic`, `freezeplayer` or a letterbox leaves the player in control,
and since `bde9ede` the level is played through it, the player drawn and the camera able to
`watch` them: [fixed-camera levels](fixed-camera-levels.md).

Framing changed in `4650e3f` ("Frame scene cameras on the original 4:3 height"); the cameras
themselves date from 0.6.0. After 0.8.6.
