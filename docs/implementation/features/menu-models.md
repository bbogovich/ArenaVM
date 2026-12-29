# Menu models

## What

Since `07060d2`, the game's `RenderModel` menu widgets draw their TIKI model: the turning
starfield and ship behind the main menus, and the player character in the controls screen's
preview. Before, these widgets were skipped and the screens showed their fill colour.

## How

1. **Parsing.** `parse` in `ui.rs` reads a widget's `rendermodel`, `rendermodeloffset`,
   `rendermodelangles`, `rendermodelrotateoffset`, `rendermodelanimation` and `rendermodelfov`
   into `Widget::view` (a `ui_model::View`). Offsets and angles are three numbers in one quoted
   word; the fov is horizontal and vertical.
2. **Which model.** `Ui::draw_model` uses the widget's model, or, when the widget's linked cvar
   holds a value ending `.tik`, that one instead. Each model is loaded once, by path, into
   `Ui::models`; one that can't be loaded prints `Menu model <path> can't be shown` and is not
   tried again.
3. **Loading.** `Shown::load` loads the definition as a `Rig` and an `Actor`, finds each drawn
   surface's skin (by surface name, else `all`) and its shader, and turns each stage that isn't
   invisible into a texture:
    - added layers (`Add`, `AlphaAdd`, `ColorAdd`) take their brightness as alpha, since the page
      blends only by alpha;
    - opaque layers without an alpha test ignore their alpha channel;
    - unclamped layers tile (`render::upload`, now `pub(crate)`); clamped ones don't.

    A skin with no shader is drawn as a plain image. The actor plays the widget's animation, or
    `idle`, or rests in its bind pose.
4. **Drawing.** Each frame `Shown::draw` advances and skins the actor, then sets a 3-D camera at
   the origin looking along +x with z up, whose viewport is the widget's rectangle in the
   framebuffer's pixels and whose vertical fov is the widget's (45° if none). It clears depth,
   turns each vertex about the model's own origin by the widget's pitch, yaw and roll, moves it
   by `rendermodeloffset` plus `rendermodelrotateoffset`, and draws each shader layer in turn
   with its `tcMod`s (`Stage::view_uv`). The default 2-D camera is restored after. Until
   `67f11ee` the rotate offset was the point the model turned about, which for a turn about the
   vertical does nothing with a vertical value; the controls screen's player preview showed the
   figure from the knees up in the lower half of its box.
5. **On the screen.** A `RenderModel` widget's background rectangle is drawn again (it was
   skipped while the model wasn't), then its model over it.

```mermaid
flowchart TD
    U[".urc rendermodel* keys"] --> P["parse → Widget::view (View)"]
    P --> D["Ui::draw_model"]
    C["linked cvar = *.tik?"] --> D
    D --> M{"in Ui::models?"}
    M -->|no| L["Shown::load: Rig, Actor, stages → textures"]
    L --> M
    M -->|yes| S["Shown::draw: advance, skin"]
    S --> CAM["Camera3D: viewport = widget rect,<br/>+x ahead, z up, widget fov"]
    CAM --> DR["each layer: draw_mesh with tcMods"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/ui_model.rs` (new) | `View`, `Shown`, `Shown::load`, `Shown::draw`, `stage_image` |
| `src/arena/ui.rs` | `Widget::view`, the `rendermodel*` keys and `triple` in `parse`, `Ui::models`, `Ui::draw_model`; the `rendermodel` branch in drawing |
| `src/render/pipelines.rs` | `upload`, now `pub(crate)`; `clear_view_depth` |
| `src/arena/mod.rs` | `pub mod ui_model` |

## Why

- **The menus are game content.** The starfield and ship are what the game's screens show; drawing
  the game's own models keeps the menus faithful instead of standing a colour in for them.
- **A camera per widget.** Each widget names its own offset, angles and fov, so the model is drawn
  in a viewport of its own rather than in the world's camera.
- **The rotate offset raises the model** (`67f11ee`, **assumed** reading). The menus give the
  player preview `rendermodeloffset` z -85 with `rendermodelrotateoffset` "0 0 35". Read as a
  turning point, the vertical 35 changes nothing; added to the offset, it puts a figure about 98
  units tall at -50 to 48, centred in the 40° view. The menu background's rotate offset is zero,
  so it is unchanged either way.
- **Blending by brightness.** The interface page blends only by alpha. Turning an added layer's
  brightness into alpha looks the same over the dark backgrounds these models have; glows are
  approximate.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_MENU=main arenavm --data <discs> --map <map> --frames N --capture out.png` | The starfield and the ship behind the main menu |
| `ARENAVM_MENU=controls …` the same way | The starfield behind; the player character in the preview, whole and centred (since `67f11ee`) |
| `arenavm --data <discs>` | The main menu turns over its starfield |
| `scripts/check.sh` | Passes |

There is no unit test for menu models; `07060d2` and `67f11ee` were checked with captures and the
gate (Alice included for `67f11ee`).

Known gaps (`MENUS.md`): models in menus aren't lit; `visibilityProperty` isn't read, so the ship
also shows behind the screens that include it.
