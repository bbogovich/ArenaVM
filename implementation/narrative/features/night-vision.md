# Night vision

## What

Since `7d1539a` the `nightvision` command (N by default, d-pad up on a controller;
[default controls](default-controls.md)) switches night vision on and off. While it is on, the
world is drawn unlit at full brightness and the game's `hud/nightvision` shader covers the screen.
It works at any time, with or without the tricorder and without a script making it available,
and it is kept in saves. Training 3's dark cave asks the player for the key.

Before, the controls screen listed the command but nothing answered it: night vision is defined
in the data as a view mode (`global/viewmodes.txt`) but is commented out of the tricorder's
`hasmodes`, so the [tricorder view modes](tricorder-view-modes.md) of `ca3e78e` never reached it.

## How

1. **What a mode does.** `start_level` reads `global/viewmodes.txt` (through `game_text`) with
   `parse_view_modes` into `World::view_mode_defs`: for each `begin <mode>` … `end` block, a
   `ViewModeDef` with `full_bright` (`useFullBright 1`) and `shown_outside`
   (`sendWhenNotInMode 1`). Other keys in the file aren't read.
2. **The key.** Each frame the game loop, when not paused, calls `World::toggle_night_vision` when
   the binding `nightvision` is pressed (or when `ARENAVM_NIGHTVISION`'s time comes). Turning it
   on clears the tricorder's `World::view_mode`; stepping the tricorder's mode
   (`arsenal::change_view_mode`) turns it off. The two never show together.
3. **The mode showing.** `World::shown_view_mode` is `nightvision` (`NIGHT_VISION`) while
   `World::night_vision` is on, else the tricorder's mode. Everything that depends on the mode
   asks it: drawing, the full-bright test, entities marked for a mode, the F8 report's
   `view mode:` line.
4. **Full bright.** `World::full_bright` is true when the mode showing has `useFullBright`
   (night vision is the only mode that does). The game loop ORs it with the F2 full-bright
   toggle and passes the result to `render_fx::begin_view` and `Scene::draw`, so lightmaps and
   vertex light are left out as with F2.
5. **Marked entities.** `World::render_id` draws an entity with a `viewmode` only while its mode
   shows, or at any time when its mode's definition has `sendWhenNotInMode`.
6. **The screen.** The longest `hud/<start of the mode's name>` shader the game defines covers the
   whole view as a quad (`fx::Shape::Quad`) fitted to the field of view, 3 units ahead of the eye,
   drawn with the effects over the hands at the hands' near plane. Since `7d1539a` this is done
   with or without hands, so night vision shows without a weapon out; it isn't drawn while a
   scene camera holds the view.
7. **Saves.** `Save::night_vision` (default false, so older saves load) keeps it.

```mermaid
flowchart TD
    VT["global/viewmodes.txt"] --> PV["parse_view_modes → World::view_mode_defs<br/>(useFullBright, sendWhenNotInMode)"]
    K["nightvision key, or ARENAVM_NIGHTVISION"] --> TG["World::toggle_night_vision<br/>(on: tricorder mode cleared)"]
    CM["arsenal::change_view_mode"] -->|"night vision off"| NV
    TG --> NV["World::night_vision"]
    NV --> SM["World::shown_view_mode"]
    PV --> FB["World::full_bright"]
    SM --> FB
    FB --> D["begin_view / Scene::draw: unlit, full bright"]
    SM --> RI["World::render_id: marked entities"]
    SM --> Q["hud/nightvision as a full-screen quad"]
    NV --> SV["Save::night_vision"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::night_vision`, `view_mode_defs`, `ViewModeDef`, `NIGHT_VISION`, `parse_view_modes`, `World::shown_view_mode`, `full_bright`, `toggle_night_vision`, `render_id`; the `view mode:` line in `World::report` |
| `src/arena/script/mod.rs` | `start_level` reads `global/viewmodes.txt` |
| `src/arena/script/arsenal.rs` | `change_view_mode` turns night vision off |
| `src/arena/script/savestate.rs` | `Save::night_vision` |
| `src/arena/script/fx.rs` | `Shape::Quad` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/draw.rs` | The key and `ARENAVM_NIGHTVISION` in `run`; full bright; the screen quad |
| `src/render/effects.rs` | `Scene::draw_effects` draws `Shape::Quad` |
| `src/games/ef2/controls.rs` | `nightvision` in `DEFAULTS` (N, D Up) |

## Why

- **From the data, not the tricorder.** `viewmodes.txt` defines night vision with its own HUD
  shader and full brightness, and the tricorder's `hasmodes` leaves it out, so it is the
  player's own mode, on its own key, as the controls screen lists it.
- **Not gated.** Training 3 asks for the key before any script makes night vision available,
  and nothing in the data gates it, so ArenaVM doesn't. This reading is **inferred**.
- **Full bright as the definition says.** `useFullBright` is a definition key; ArenaVM draws the
  world the way its F2 toggle already does rather than inventing an amplification effect. The
  green look comes from the game's own shader.
- **One mode at a time.** Night vision and a tricorder mode each cover the screen with their
  own shader; showing one at a time keeps the view readable. This is ArenaVM's choice.
- **A quad, not a sprite.** The tricorder tint was a 24-unit sprite in front of the eye, which
  doesn't fill a wide window and needed the hands' pass. A quad fitted to the view covers any
  window, with or without hands, for every view mode.
- **The key.** N is **assumed**: the discs carry no default bindings
  ([default controls](default-controls.md#why)).

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_NIGHTVISION=1 arenavm --data <discs> --map ent-training3 --frames N --capture out.png`, at the cave (-1632, -1722) | Green static with a round border; unlit parts of the cave brightened. The same run without the variable is dark |
| Press N in play, then F8 | The dump's `view mode: nightvision` line |
| `cargo test --release a_waiting_choice_and_the_view_modes_are_saved` | Passes (`src/arena/script/savestate.rs`; night vision kept with a tricorder mode) |
| `scripts/check.sh` | Passes |

`7d1539a` was checked with captures in training 3's cave with and without
`ARENAVM_NIGHTVISION`, and the gate. There is no unit test of `parse_view_modes` or the toggle.
Night vision is used in training 3's cave and, per `WEAPONS.md`, `m7l2b`'s basement (not checked).
