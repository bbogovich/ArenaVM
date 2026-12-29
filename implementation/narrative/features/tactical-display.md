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
  `AlwaysShowReticle`, for the others with a scanner in hand. Its description is typed out beside it; holding
  the scanner's fire tells more.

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

## Screens for what happens

Since issue #60 the game's own screens also tell what was taken, that there are new objectives and who is speaking
(R-EF2-008, SCR-EF2-04 E9 to E11). `games/ef2/display.rs` (`NOTICES`) names the screens and times;
`script/notices.rs` holds what has happened (and `speech`, `same_level`); `viewer/notices.rs` (`show_notices`) puts the
screens up each frame and gives them their words, pictures and the speaker's model, which `Ui` draws (`draw_head`).
Pull-downs on the options screen show the value in force and take the next on a click (`Ui::chosen`); the list isn't
opened. `viewer/level.rs` shows `sublevelLoading` between maps of one `level` of `global/leveldefs.txt`.
A shader image under `localization/` is looked for by its plain name (`texture::resolve`). Which screens stay unshown
and why is in MENUS.md.

## Weapon bar and the targeted warning

Since issue #72 a change of weapon puts up the game's selection bar for two seconds (SCR-EF2-04 E12).
`games/ef2/inventory.rs` (`BAR`) gives the sizes and times; `script/weapon_bar.rs` reads
`global/inventory.scr` and lays the bar out; `viewer/weapon_bar.rs` draws it. `player_switch_weapon`
starts it (`notices.bar`). Changing weapon is as before.

Since issue #73 `targetedhud` is up while an enemy takes aim at the player (SCR-EF2-05).
`script/targeted.rs` asks each living character's brain (`Brain::takes_aim_at`): a `SnipeEnemy`
torso behaviour still aiming, or what `setenemytargeted` said, with the player as its enemy.
It is derived each frame, so death, a new state and a level change take it down by themselves.

- **From static reading**: the bar's places, the two seconds, when the warning goes up and down.
- **Assumed**: `showonlyifvalid`; the column always drawn; the column's offset is right, not seen running.
- **Open**: the disassembly (`0x1004651c`) shows the sniper's aim following a visible enemy even after the
  second argument's time, where `brain.rs` holds it; not changed here.

| Test | Expect |
|---|---|
| `cargo test --release weapon_bar` | The list is read and laid out |
| `cargo test --release the_player_is_warned` | The warning comes and goes with the aim |

## Why

- **From static reading of the original**: the distances and times, the plain radar without a tricorder, the default way of turning.
  The camera stands twice the file's `range` from the radar's middle, a blip at the radar's reach is `groundmodelboundingsize` from it,
  and the models are drawn at their own size.
- **From static reading, for the screens**: two seconds for the item and the objective words; the default dialog text
  setting (1); the objective sign going when the objectives are opened.
- **Assumed**: a long line is shown a page at a time; the within-level screen's condition; nothing hides the display
  during a fade; the words are white; a character's frame is a box 32 units wide and 80 high; the dead aren't on the radar.
- **Cost**: 0.2 ms a frame in `secret1` with the tricorder in hand (median frame 9.7 ms, as before; two runs of 1300 frames each).

## How to test

| Test | Expect |
|---|---|
| `cargo test --release display` and `cargo test --release radar` | R-EF2-007's TC-1 and TC-2 pass |
| `ent-training3`'s drive with `ARENAVM_CAPTURE_EVERY` | At the crystal: the full radar with a green beacon, and a frame round the deposit with its description |
