# Bindings and controls

Items: R-EF2-003 (C3, C4), M-GEN-002.

## What

Every gameplay command has a primary key, an alternate key and a controller button, changed on
the game's own controls screen and saved per game. An Xbox controller plays and drives the
menus.

Since `e85bff1` every command on the controls screen has a default key, and since `6703a32`
every controller button but Start a command; the tables are on
[default controls](default-controls.md). The main ones: WASD to move, Mouse 1 and 2 to fire,
Space to jump, C or Ctrl to crouch, F to use (E was its alternate until `e85bff1`; it now leans
right), R to reload, N for [night vision](night-vision.md), Tab for objectives; on a pad, RT and
LT fire, A jumps, B crouches, X uses, Y reloads, LB and RB change weapon.

Start opens the game menu. In menus: stick or d-pad to move, A to choose, B to go back. The
movement and look sticks are fixed to the left and right stick.

## How

- `Bindings::load` starts from the active game's default keys (`Rules::keys`; Elite Force II's table is
  `games/ef2/controls.rs` `DEFAULTS`) and overlays `bindings.cfg`
  (`command<TAB>primary<TAB>alternate<TAB>controller` per line). Since `e85bff1` it does so with
  `read_over_defaults`: commands the file names take its keys, and a default for a command the
  file doesn't name gives up any key the file gives another command, so an older file keeps
  every key it had.
- The game loop asks by command name: `held`, `pressed`, `axis(plus, minus)`.
- On the controls screen, choosing a cell starts `Ui::capture`: the next key, mouse button or
  controller button is bound (`Bindings::set`, which moves a key off any other command), then
  saved. Backspace clears a slot, Esc cancels.
- Controller input comes through `Input` (XInput layout); on macOS from GameController via the
  platform shim (`lg_pad_state`).

## Where

| File | Symbols |
|---|---|
| `src/arena/bindings.rs` | `Bindings`, `PRIMARY`, `ALTERNATE`, `PAD`, `load`, `read_over_defaults` (since `e85bff1`), `read`, `write`, `save`, `set`, `held`, `pressed`, `axis`, `label` |
| `src/arena/ui.rs` | `Ui::capture`, the controls-screen tables |
| `src/arena/viewer/input.rs`, `src/arena/viewer/player.rs`, `src/arena/viewer/step.rs`, `src/arena/viewer/saves.rs`, `src/arena/viewer/report.rs` | Uses bindings for movement, weapons, use, quick save and load, dump |
| `src/input.rs`, `src/platform/mod.rs`, `macos/shim/lg_platform.m` | Input state and controllers |

## Why

- **The game's command names.** The controls screen lists the game's own commands
  (`+forward`, `+use`, `warpinv 1`), so bindings key on them and the screen works unchanged.
- **ArenaVM's own defaults.** The discs keep their defaults in the executable, which is never
  read, and the `global/defaultcontrols.cfg` that Restore Defaults runs isn't on them. Since
  `e85bff1` every default is ArenaVM's choice in the usual PC shooter layout, marked **assumed**
  ([default controls](default-controls.md#why)).
- **Per game, outside the app.** Saved under `<home>/<game>/`, so every version of a game's app
  shares them.
- **Controller code from Looking Glass.** Reused for play and menus (0.8.1).

## How to test

| Test | Expect |
|---|---|
| Rebind a key on the controls screen, restart | The new key works; `bindings.cfg` holds it |
| F8 dump | Lists every binding |
| Unit test `a_key_moves_to_its_new_command_and_survives_a_round_trip` (`src/arena/bindings.rs`) | Passes |
| Unit tests `every_command_on_the_screen_has_a_key_and_no_key_does_two_things`, `an_old_file_keeps_its_keys_over_a_new_default` | Pass (since `e85bff1`, `6703a32`) |

Player-facing description: `docs/games/ef2/CONTROLS.md` on the `arenavm` branch.
