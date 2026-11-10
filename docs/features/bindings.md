# Bindings and controls

## What

Every gameplay command has a primary key, an alternate key and a controller button, changed on
the game's own controls screen and saved per game. An Xbox controller plays and drives the
menus.

| Command | Primary | Alternate | Controller |
|---|---|---|---|
| `+forward` / `+back` | W / S | Up / Down | left stick |
| `+moveleft` / `+moveright` | A / D | | left stick |
| `+left` / `+right` (turn) | Left / Right | | right stick |
| `+lookup` / `+lookdown`, `centerview` | Page Up / Page Down, End | | right stick |
| `+speed` (walk or run) | Shift | | |
| `+moveup` (jump) | Space | | A |
| `+movedown` (crouch) | C | Ctrl | B |
| `+attackleft` / `+attackright` | Mouse 1 / Mouse 2 | | RT / LT |
| `+use` | F | E | X |
| `+reload` | R | | Y |
| `warpinv 1` … `warpinv 6` | 1 … 6 | | |
| `nextinv` / `previnv` | Wheel Up / Wheel Down | | RB / LB |
| `+objectives_score` | Tab | | Back |
| `ui_quicksave` / `ui_quickload` | F5 / F9 | | |
| `arenavm_dump` (ArenaVM's own) | F8 | | |

Start opens the game menu. In menus: stick or d-pad to move, A to choose, B to go back. The
movement and look sticks are fixed to the left and right stick.

## How

- `Bindings::load` starts from `DEFAULTS` and overlays `bindings.cfg`
  (`command<TAB>primary<TAB>alternate<TAB>controller` per line).
- The game loop asks by command name: `held`, `pressed`, `axis(plus, minus)`.
- On the controls screen, choosing a cell starts `Ui::capture`: the next key, mouse button or
  controller button is bound (`Bindings::set`, which moves a key off any other command), then
  saved. Backspace clears a slot, Esc cancels.
- Controller input comes through `Input` (XInput layout); on macOS from GameController via the
  platform shim (`lg_pad_state`).

## Where

| File | Symbols |
|---|---|
| `src/arena/bindings.rs` | `Bindings`, `DEFAULTS`, `PRIMARY`, `ALTERNATE`, `PAD`, `load`, `read`, `write`, `save`, `set`, `held`, `pressed`, `axis`, `label` |
| `src/arena/ui.rs` | `Ui::capture`, the controls-screen tables |
| `src/arena/viewer.rs` | Uses bindings for movement, weapons, use, quick save and load, dump |
| `src/input.rs`, `src/platform/mod.rs`, `macos/shim/lg_platform.m` | Input state and controllers |

## Why

- **The game's command names.** The controls screen lists the game's own commands
  (`+forward`, `+use`, `warpinv 1`), so bindings key on them and the screen works unchanged.
- **ArenaVM's own defaults.** The discs keep their defaults in the executable, which is never
  read; the defaults match the keys ArenaVM used before they could be changed.
- **Per game, outside the app.** Saved under `<home>/<game>/`, so every version of a game's app
  shares them.
- **Controller code from Looking Glass.** Reused for play and menus (0.8.1).

## How to test

| Test | Expect |
|---|---|
| Rebind a key on the controls screen, restart | The new key works; `bindings.cfg` holds it |
| F8 dump | Lists every binding |
| Unit test `a_key_moves_to_its_new_command_and_survives_a_round_trip` (`src/arena/bindings.rs`) | Passes |

Player-facing description: `docs/games/ef2/CONTROLS.md` on the `arenavm` branch.
