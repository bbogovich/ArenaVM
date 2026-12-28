# Tricorder view modes

## What

Since `ca3e78e` the tricorder's alternate fire steps through its view modes: each press moves to
the next mode the tricorder has (`hasmodes`) that the level's scripts have made available, and
after the last back to none. A mode tints the whole view with the game's matching `hud/` shader,
and things the scripts show only through the tricorder (entities given a `viewmode`, such as
structural-integrity cracks or trace-gas emitters in the training levels) are drawn only in their
mode. The mode lasts while the tricorder is out. Since `33c204b` the modes made available and
the one in use are kept in saves. Since `7d1539a` [night vision](night-vision.md), a view mode
on its own key rather than the tricorder's, shares this machinery: the two never show together,
and the tint now covers the screen as a quad fitted to the view.

Before, the alternate fire did nothing, and `$world.addAvailableViewMode` and entities' `viewmode`
were only counted, so those things were always drawn and no mode could be chosen.

## How

1. **The tricorder's modes.** `read_weapon` reads `hasmodes` into `PlayerWeapon::view_modes`, in
   order, lower-cased.
2. **What the level allows.** `addavailableviewmode`, `removeavailableviewmode` and
   `clearavailableviewmodes` (on `$world`, in `commands/level.rs`) keep `World::view_modes`.
   `viewmode <mode>` on any entity but the player sets `Ent::view_mode`; `none`, `normal` or
   nothing clears it.
3. **Stepping.** The tricorder's alternate firing clip has a `changemode` event; for the hands,
   `acting::clip_events::apply_event` calls `arsenal::change_view_mode`. Of the tricorder's modes, less
   `normal`, it keeps those in `World::view_modes`, and moves `World::view_mode` to the one after
   the current, or to none after the last (or to the first, from none). Since `7d1539a` it also
   turns night vision off.
4. **Ending.** Each frame `tick_view` clears `World::view_mode` when the weapon in use doesn't
   have it, or the hands aren't shown.
5. **Only in their mode.** `World::render_id` gives no renderer id to an entity whose
   `Ent::view_mode` isn't the mode showing (`World::shown_view_mode`: night vision when on, else
   the tricorder's), so it isn't drawn; since `7d1539a` an entity whose mode has
   `sendWhenNotInMode` in `global/viewmodes.txt` is drawn outside its mode too.
6. **The tint.** The game loop looks for the longest `hud/<start of the mode's name>` (at least
   four letters) that the game's shaders define (`Scene::has_shader`): `hud/structural` for
   `structuralintegrity`. If there is one, it adds a quad of it (`fx::Shape::Quad`), 3 units in
   front of the eye and fitted to the field of view and the window's shape, to the draws over the
   hands, so it covers the view. Until `7d1539a` it was a sprite 24 units across, drawn only with
   hands. It isn't drawn while a scene camera holds the view. Modes with no such shader
   (`torpedostrike`, `forcevisible`) aren't tinted.

```mermaid
flowchart TD
    S["scripts: addavailableviewmode / remove / clear"] --> VM["World::view_modes"]
    V["scripts: ent viewmode <mode>"] --> EV["Ent::view_mode"]
    HM["tricorder hasmodes"] --> PW["PlayerWeapon::view_modes"]
    AF["alternate fire → clip event changemode"] --> CV["arsenal::change_view_mode"]
    VM & PW --> CV
    CV --> CUR["World::view_mode<br/>(next usable, then none)"]
    TV["tick_view: weapon put away"] -->|clears| CUR
    NV["night vision (own key)"] -->|"excludes"| CUR
    CUR --> SH["World::shown_view_mode"]
    NV --> SH
    SH --> RI["World::render_id: viewmode entities<br/>only in their mode (or sendWhenNotInMode)"]
    SH --> TI["longest hud/<prefix> shader<br/>→ full-screen quad over the hands"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `PlayerWeapon::view_modes`, `read_weapon` (`hasmodes`), `change_view_mode`, `tick_view` |
| `src/arena/script/world.rs` | `World::view_modes`, `World::view_mode`, `Ent::view_mode`, `World::render_id`, `World::shown_view_mode` (since `7d1539a`); `addavailableviewmode`, `removeavailableviewmode`, `clearavailableviewmodes`, `viewmode` in `commands/level.rs` |
| `src/arena/script/acting/clip_events.rs` | `apply_event`: `changemode` for the hands |
| `src/render.rs` | `Scene::has_shader` |
| `src/arena/viewer/draw.rs`, `src/arena/viewer/checks.rs` | The tint in `run`; `ARENAVM_FIRE=2`, `ARENAVM_FIRE_AT` |
| `src/arena/script/fx.rs` | `Shape::Quad` (the tint since `7d1539a`) |

## Why

- **The clip drives it.** The step comes from the tricorder's own `changemode` event, so it
  happens when the definition says, as the alternate fire clip plays.
- **Only what the level gave.** The tricorder lists every mode it can have; the scripts say which
  this level offers, so stepping takes the intersection, in the tricorder's order.
- **Matching the tint by name.** Which `hud/` shader a mode uses is in the game code, which is
  never read. The shaders' names are shortened forms of the modes', so the longest matching prefix
  is taken. This is **inferred**, and listed under
  [deviations](../deviations/index.md#inferred-behaviours-not-deviations-but-not-confirmed).
- **Over the hands.** Drawing the tint with the effects over the hands puts it in front
  of everything, through the same queue and shader layers as the [weapon effects](weapon-effects.md).
  A quad fitted to the view (since `7d1539a`) fills any window, where the 24-unit sprite left
  the edges of a wide one, and works when no hands are shown, as night vision needs.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_GIVE=<tricorder .tik> ARENAVM_FIRE=2 ARENAVM_FIRE_AT=4 ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map ent-training3 --frames N` | At 4 s the hands start the alternate fire clip, then its idle, and the line shows `view mode "structuralintegrity"` |
| The same with `ARENAVM_CAPTURE_EVERY=<frames> --capture out.png` | The view tinted with scan lines; the level's structural-integrity entities visible |
| `cargo test --release the_tricorder_steps_through_the_view_modes_it_has_and_was_given` | Passes (`src/arena/script/arsenal.rs`) |
| `scripts/check.sh` | Passes |

`ca3e78e` was checked this way on `ent-training3`, which makes `structuralintegrity` available.

The primary fire's scan works since `425d449`: [puzzles and tricorder scanning](puzzles-scanning.md).
Saving the modes is pinned by `a_waiting_choice_and_the_view_modes_are_saved`
(`src/arena/script/savestate.rs`).

Known gaps (`ARENAVM.md`, `KNOWN_ISSUES.md`): radar and the screen skins (`surface all +skin1`)
do nothing.
