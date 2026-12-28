# Developer overlay and debug dump

## What

Two ways to see the state of play while hand testing:

- **Overlay**: while Caps Lock is on (and Game Options allows it), a dark box at the top left
  shows the version, game, map, frame rate and frame time, what the world pass drew (surfaces,
  triangles, draw calls) and the view's BSP cluster (since `c5d0a79`), where the player is and how they are moving, the world's report
  near the player, the first eight script threads with what they wait for, and the open menus.
- **Dump**: F8 (rebindable as `arenavm_dump`) writes the full report to a text file: every
  thread, trigger, character, changed setting and binding. A notice gives the path.

Developer mode (F1) is separate: position and frame rate, the map list (backquote), previous and
next map (`[`, `]`), and Return held to run scenes eight times faster.

## How

`state_report(level, ui, facts, full)` builds lines from:

| Part | Source |
|---|---|
| Header | `CARGO_PKG_VERSION`, profile slug, map, paused; the smoothed frame rate and time (`Facts::frame_ms`); `DrawStats`: surfaces drawn, triangles, draw calls, cluster (`none` with no visibility); with `full`, the Unix time |
| Player | Feet, yaw, pitch, velocity, grounded or airborne, crouched, ladder speed; or the flying camera |
| World | `World::report(feet, full)`: what the level's story is waiting for, triggers, characters; since `ee84af6` `gravity <n> (set by the level)` when a level set it, and since `7f46d71` `in vehicle <name> (locked), weapon <weapon>` in a turret |
| Script | `Vm::describe` for each thread (eight in the overlay, all in the dump) |
| Interface | Open menus, scripted ones marked; with `full`, HUDs, settings and bindings |

`draw_report` draws the overlay; `write_dump` writes `<home>/<game>/dumps/<map>-<unix time>.txt`.
Since `22fdee4` the same full report is also built once a second and kept for a crash report,
which writes it with the panic and a backtrace if the loop panics
([crash reports](crash-reports.md)).
The overlay follows the Caps Lock *state*, read through the platform layer (`caps_lock_on`), so it
stays on without holding a key. `ARENAVM_TRACE_FRAME=1` prints the same counters every frame,
with the frame time split into simulation, world and interface; see
[performance and draw batching](performance.md).

## Where

| File | Symbols |
|---|---|
| `src/arena/viewer/report.rs` | `state_report`, `draw_report`, `write_dump`, `Facts` (`frame_ms`); `ARENAVM_TRACE_FRAME`; the F1, F2, F6, T, backquote and bracket keys in `run` |
| `src/arena/script/world.rs` | `World::report` |
| `src/render.rs` | `DrawStats` (`draws`, `cluster` since `c5d0a79`) |
| `src/arena/script/vm.rs` | `Vm::describe` |
| `src/arena/ui.rs` | `arenavm_overlay` setting |
| `src/games/ef2/menus.rs` | `add_to_game_options` (the switch on the game's options screen) |
| `src/arena/bindings.rs` | `arenavm_dump` default F8 |
| `src/platform/mod.rs`, `macos/shim/lg_platform.m` | `caps_lock_on`, `lg_caps_lock_on` |

## Why

- **Hand tests need to say where a level is stuck.** Scripts wait on conditions that may not be
  implemented yet; the overlay shows which thread waits for what without stopping play.
- **A dump can be attached to a bug.** A text file with the whole state is easier to share and
  compare than a screenshot. A crash report carries the same text from up to a second before the
  crash (since `22fdee4`).
- **Caps Lock, not a held key.** A toggle that leaves both hands free; a Game Options checkbox
  turns it off for ordinary play.

## How to test

| Test | Expect |
|---|---|
| Turn Caps Lock on in a level | The overlay; it updates as you move |
| Press F8 | "Debug dump saved: …"; the file starts with the same header line (fps, draws, cluster) and lists threads, settings and bindings |
| `ARENAVM_TRACE_FRAME=1 arenavm --data <discs> --map <map> --frames 200` | One `frame …` line per frame |
| Untick the overlay in Game Options | Caps Lock no longer shows it |

There is no automated test of the overlay itself; `World::report` is exercised by the checks
that print it.
