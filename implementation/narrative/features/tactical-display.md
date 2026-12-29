# The tactical display: radar and identification frame

## What

Since issue #47 Elite Force II's own radar screen is shown during play, and the game's frame goes round what the player looks
at (R-EF2-007, SCR-EF2-04 E4 and E8). The second and third
training levels tell the player about both.

- **Radar.** `ui/radarhud.urc`, top right. With the tricorder in hand (`hasradar` in its definition) it is the full radar:
  ground, fan of view, frame, the name of the thing looked at. Otherwise the plain one, seen from above, with only the kinds
  that show there (`ShowInSimpleMode`: enemies).
- **Blips.** Things whose kind has `ShowInRadar`, in the kind's colour, up to 1200 units away, fading with height; living
  characters by their model's archetype, placed things by their own or their definition's (a wall terminal's).
  A thing a script gave the `missionobjective` command shows as an objective at any distance: a gold ring, or an arrow beyond the radar.
- **Frame.** The first thing with an archetype along the view, before a wall, within 1200 units: always for kinds with
  `AlwaysShowReticle`, for the others with a scanner in hand. With a scanner its description is typed out beside it; holding
  fire tells more.

Before, `missionobjective`, `radardescription` and `ui_radarmode` did nothing, and the scan's text stood at a fixed place.

## How

1. `script::display::tick` runs each step of play: it finds what the player looks at (`sighted`), and moves the frame's
   fading, the words' typing and the scan's stage on in `World::looked`.
2. `display::blips` and `display::framed` give what to draw as plain data. `viewer/hud.rs` (`show_display`) hands the blips to
   `Ui::radar`, sets the radar's setting for this frame (`Settings::passing`, never saved) and draws the frame.
3. A placed model gets its definition's `archetype` when the level loads (`display::name_of`, from `bodies::place_cast`); the
   frame goes round its box, its brushes or what is drawn of it (`arsenal::scan_box`).
4. The `.urc` screen draws like any other; its `RadarDialog` widget goes to `radar.rs` (`Ui::draw_radar`), which reads its
   models, sprites and sizes in `Dial`. The ground, fan and arrow are models (`Shown::draw_turned`); blips are pictures.
5. How the radar turns with the view follows `ui_radarviewmode` (`tilt`): as the player looks (0, the default), tilted by the
   view (1), from above (2), at a fixed tilt (3).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/display.rs` | `Display` (a game's figures and names), `Looked`, `Blip`, `tick`, `blips`, `framed` |
| `src/arena/radar.rs` | `Dial`, `Radar`, `outline`, `Ui::draw_radar`, `Ui::draw_frame` |
| `src/games/ef2/display.rs` | `DISPLAY`: 1200 and 600 units, 1.5 s, 0.25 s, 0.6 s, the screen's and settings' names |
| `src/arena/viewer/hud.rs` | `show_display` |

## Why

- **From static reading of the original**: the distances and times, the plain radar without a tricorder, the default way of turning.
  The camera stands twice the file's `range` from the radar's middle, a blip at the radar's reach is `groundmodelboundingsize` from it,
  and the models are drawn at their own size.
- **Assumed**: the words are white; a character's frame is a box 32 units wide and 80 high; the dead aren't on the radar.
- **Cost**: 0.2 ms a frame in `secret1` with the tricorder in hand (median frame 9.7 ms, as before; two runs of 1300 frames each).

## How to test

| Test | Expect |
|---|---|
| `cargo test --release display` and `cargo test --release radar` | R-EF2-007's TC-1 and TC-2 pass |
| `ent-training3`'s drive with `ARENAVM_CAPTURE_EVERY` | At the crystal: the full radar with a green beacon, and a frame round the deposit with its description |
