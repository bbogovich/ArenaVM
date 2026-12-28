# Aim and zoom

## What

Since `cda5733` holding the aim command (`+aim`: Mouse 3 or Z, the right stick's click;
[default controls](default-controls.md)) narrows the player's view to the weapon's own zoom, its
`setzoomfov`, and shows the game's `zoomhud` scope over it. Only a weapon whose definition gives a
zoom does anything; on Elite Force II's discs that is the sniper rifle. Letting go widens the
view again.

The sniper rifle's alternate fire steps through its zoom stages: the hands' alternate-fire clip
sends `setzoomstage` events, each moving the view on to the next of the event's fields of view
and, after the last, back to none. The stages are kept within the weapon's `setstartzoom` and
`setendzoom`. The put-away clip's `endzoom` event, and any change of weapon, end the zoom. A
change of zoom takes the weapon's `setzoomtime`. While zoomed the hands are hidden, as the player
is looking through the scope.

Two interface fixes came with it: a HUD screen marked full-screen (the scope is one) is drawn
over the world instead of blacking it out, and HUD images in a filter blend (the scope's scan
lines) darken what is under them instead of drawing as opaque pictures.

Before, the controls screen bound the command but nothing acted on it, and zoom was listed among
the weapon details not done.

## How

1. **What the weapon says.** `read_weapon` reads four lines of the weapon definition into
   `PlayerWeapon`: `setzoomfov` (`zoom_fov`, 0 for none), `setstartzoom` and `setendzoom`
   (`zoom_range`, the widest and narrowest a stage may reach) and `setzoomtime` (`zoom_time`).
2. **The aim command.** Each frame the game loop sets `Arsenal::aiming` while the player can
   fight (no scene holds them) and `+aim` is held, from the bindings or from `ARENAVM_PRESS`.
3. **Zoom stages.** `apply_event` (in `src/arena/script/acting/clip_events.rs`) passes the hands' `setzoomstage a b …` event to
   `Arsenal::step_zoom` with its numbers. A new list starts again from none; each event moves
   `zoom_stage` on by one, and past the last stage back to 0 (none). The hands' `endzoom` calls
   `Arsenal::end_zoom`, and so does `tick_view` whenever the hands change (another weapon,
   holstering).
4. **The field of view wanted.** `Arsenal::zoom_fov` answers 0 with no weapon, holstered hands or
   hands being put away. Otherwise it takes the weapon's `zoom_fov` while aiming and the stage's
   field of view, clamped into `zoom_range` when the range is given, and answers the narrower of
   the two that are set.
5. **The view.** `run` treats that field of view as horizontal across a 4:3 screen, as it does a
   scene camera's, and turns it into the vertical one macroquad draws with. The player's view
   (`player_fovy`) moves towards it at a rate that would take it from the normal view to a
   10-degree one in the weapon's `zoom_time`, or 0.2 s when the weapon gives none (**assumed**),
   in real time. With no zoom it returns to the normal 75 degrees (`ARENAVM_FOV`). A scene camera
   still uses its own field of view.
6. **The scope.** While `zoom_fov` is above 0, `tick_view` hides the hands' entity and the game
   loop adds `zoomhud` to the HUD screens shown (`Ui::huds`), taking it away again with the
   weapon panels each frame.
7. **Drawing the scope.** `Ui::draw_menu` fills the screen for a full-screen screen only when it
   isn't one of the HUD screens; a HUD marked `fullscreen` is drawn over the world. When an
   image's first stage blends as a filter, its pixels are turned to black with an opacity of how
   much the filter darkens: `1 - brightness` for `filter`, `1 - brightness/0.5` for a double
   filter, so mid grey leaves what is under it as it was.

```mermaid
flowchart TD
    TIK["weapon definition:<br/>setzoomfov, setstartzoom, setendzoom, setzoomtime"] --> RW["read_weapon → PlayerWeapon<br/>zoom_fov, zoom_range, zoom_time"]
    K["+aim held, or ARENAVM_PRESS"] --> AI["Arsenal::aiming"]
    H["hands' clip events"] -->|setzoomstage a b …| SZ["Arsenal::step_zoom"]
    H -->|endzoom| EZ["Arsenal::end_zoom"]
    TV["tick_view: hands change"] --> EZ
    RW & AI & SZ & EZ --> ZF["Arsenal::zoom_fov<br/>(narrower of aim and stage)"]
    ZF --> FOV["run: horizontal across 4:3 → vertical;<br/>player_fovy eased over zoom_time (0.2 s)"]
    ZF --> HID["tick_view: hands hidden"]
    ZF --> ZH["Ui::huds += zoomhud"]
    ZH --> DM["Ui::draw_menu: full-screen HUD over the world;<br/>filter images darken"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `PlayerWeapon::zoom_fov`, `zoom_range`, `zoom_time`; `read_weapon`; `Arsenal::aiming`, `zoom_stage`, `zoom_stages`, `Arsenal::zoom_fov`, `step_zoom`, `end_zoom`; `tick_view` (ends the zoom when the hands change, hides them while zoomed) |
| `src/arena/script/acting/clip_events.rs` | `apply_event`: the hands' `setzoomstage` and `endzoom` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/draw.rs`, `src/arena/viewer/hud.rs` | `run`: `Arsenal::aiming` from `+aim`; `player_fovy` and the zoom's rate; `zoomhud` in `Ui::huds` |
| `src/arena/ui.rs` | `Ui::draw_menu` (full-screen HUDs over the world); the image loader's filter-blend images |

## Why

- **From the weapon's definition.** The zoom figures are in each weapon's definition, so a
  weapon without them doesn't zoom and nothing is written per weapon.
- **Horizontal across 4:3.** The games' fields of view are horizontal across a 4:3 screen, as the
  scene cameras' are ([script cameras](script-cameras.md)); treating the zoom's the same keeps a
  wide window showing what a 4:3 one did, top to bottom.
- **Stepping the stages.** The data gives the stages' fields of view on each `setzoomstage` event
  but not how the original moves between them; stepping one stage per event, then back to none,
  matches the rifle's clip sending one event per alternate fire. This is **assumed**.
- **0.2 s when no time is given.** A zoom that snaps is hard to follow; 0.2 s is ArenaVM's
  choice (**assumed**) for a weapon without `setzoomtime`.
- **Hands hidden.** The scope fills the view, and hands drawn through it would cover the reticle.
- **A full-screen HUD isn't a full-screen menu.** The scope screen is marked `fullscreen`, which
  for a menu means "hide the world"; for a HUD drawn during play that left a black screen with
  the scope on it. Filter-blend images darken by their brightness, which is what a filter does
  to what is under it.
- **Look speed unchanged.** The data doesn't say whether turning slows while zoomed, so it doesn't
  (a known gap in `ARENAVM.md`).

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_GIVE=<sniper rifle tiki> ARENAVM_PRESS="1 +aim 3" arenavm --data <discs> --map ent-training_weap1 --frames N --capture out.png`, captured between 1.2 s and 4 s | The scope over the world, the hands gone, the view narrowed (field of view 30) |
| `ARENAVM_GIVE=<sniper rifle tiki> ARENAVM_FIRE=2 ARENAVM_FIRE_AT=2 ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map ent-training_weap1 --frames N --capture out.png` | The alternate-fire clip in the trace; the view at the first stage (40) with the scope |
| The same with `ARENAVM_SWITCH` after the zoom | The zoom ends as the rifle is put away |
| `ARENAVM_GIVE=<a weapon with no setzoomfov> ARENAVM_PRESS="1 +aim 3"` | No change to the view |
| `scripts/check.sh` | Passes |

`cda5733` was checked on `ent-training_weap1` with the sniper rifle: captures of aim (scope, field
of view 30) and of alternate fire (stage 40), and the gate. There is no unit test of the zoom.
