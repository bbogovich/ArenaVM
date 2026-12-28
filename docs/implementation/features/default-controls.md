# Default controls

## What

Since `e85bff1` every command on the game's controls screen has a key, and since `6703a32` every
controller button but Start does something, in the layout of console shooters. These are the
bindings a new player starts with and what the controls screen's Restore Defaults brings back.
All are **assumed**: the discs carry no default bindings.

Before, thirteen commands on the screen's four lists had no key (lean, aim, holster, night
vision, pause and the multiplayer chat, taunt, vote and rune commands), and only ten commands had
a controller button.

### Keyboard and mouse

| Command | Action | Primary | Alternate |
|---|---|---|---|
| `+forward`, `+back` | Move forward, back | W, S | Up, Down |
| `+moveleft`, `+moveright` | Strafe | A, D | |
| `+left`, `+right` | Turn | Left, Right | |
| `+lookup`, `+lookdown` | Look up, down | Page Up, Page Down | |
| `centerview` | Centre the view | End | |
| `+speed` | Walk instead of run (hold) | Shift | |
| `+moveup` | Jump; let go of a ladder | Space | |
| `+movedown` | Crouch (hold) | C | Ctrl |
| `+leanleft`, `+leanright` | [Lean](lean-holster-pause.md) (hold; since `cda5733`) | Q, E | |
| `+aim` | [Weapon aim or zoom](aim-zoom.md) (hold; since `cda5733`) | Mouse 3 | Z |
| `+attackleft`, `+attackright` | Fire, alternate fire | Mouse 1, Mouse 2 | |
| `+use` | Use; hold for puzzles | F | |
| `+holster` | [Holster the weapon](lean-holster-pause.md), or bring it out (since `cda5733`) | H | |
| `+reload` | Reload | R | |
| `warpinv 1` to `warpinv 6` | Choose a weapon | 1 to 6 | |
| `nextinv`, `previnv` | Next, previous weapon | Wheel Up, Wheel Down | |
| `+objectives_score` | Objectives (hold) | Tab | |
| `nightvision` | [Night vision](night-vision.md) on or off | N | |
| `pause` | [Pause](lean-holster-pause.md), with the pause sign, until pressed again (since `cda5733`) | P | |
| `ui_quicksave`, `ui_quickload` | Quick save, quick load | F5, F9 | |
| `messagemode`, `teammessagemode` | Chat (multiplayer; not acted on) | Y, U | |
| `taunt 1`, `taunt 2` | Taunts (multiplayer; not acted on) | 7, 8 | |
| `vote y`, `vote n` | Vote (multiplayer; not acted on) | F10, F11 | |
| `+droprune` | Drop rune (multiplayer; not acted on) | J | |
| `arenavm_dump` | Debug dump (ArenaVM's own, on the Gameplay tab) | F8 | |

Esc opens the game menu, or skips a scene that can be skipped, and can't be rebound.

### Xbox controller

| Button | Command | In play | In menus |
|---|---|---|---|
| Left stick | (fixed) | Move and strafe | Move between items |
| Right stick | (fixed) | Look | |
| RT, LT | `+attackleft`, `+attackright` | Fire, alternate fire (tricorder: scan, next view mode) | |
| A | `+moveup` | Jump; let go of a ladder | Choose |
| B | `+movedown` | Crouch (hold) | Back |
| X | `+use` | Use (hold for puzzles) | |
| Y | `+reload` | Reload | |
| LB, RB | `previnv`, `nextinv` | Previous, next weapon | |
| Left stick click | `+speed` | Walk instead of run (hold) | |
| Right stick click | `+aim` | Aim or zoom (hold) | |
| D-pad up | `nightvision` | Night vision | Move between items |
| D-pad down | `+holster` | Holster | Move between items |
| D-pad left, right | `warpinv 1`, `warpinv 2` | First, second weapon (the tricorder, once given, is usually first) | Move between items |
| Back (View) | `+objectives_score` | Objectives (hold) | |
| Start (Menu) | (fixed) | Game menu; skips a scene that can be skipped | Back |

Commands with no button (the turning and looking keys, centre view, weapons 3 to 6, lean,
pause, quick save and load, the multiplayer commands) are covered by the sticks, the bumpers or
the game menu; any can be given one on the controls screen.

Since `4ea464e` Elite Force II's commands and default keys are in `src/games/ef2/controls.rs`.

The first Elite Force has a table of its own, `src/games/ef1/controls.rs` (issue #6), declared the same way. It is
the game's own `default.cfg` for the commands ArenaVM acts on in a map: W, S and the arrows move, A, D, comma and
full stop strafe, Left and Right turn, Shift walks, X and `/` jump, C crouches, Space uses, Page Down and
Delete look up and down, End centres the view. Quick save (F5), quick load (F9), the debug dump (F8) and the
controller's A, B, X and left stick click are ArenaVM's choice. That the single-player game starts with that
file is **assumed**. The table is in `docs/games/ef/README.md`.

## How

1. **The table.** `games::ef2::controls::DEFAULTS`, which the game declares as `Rules::keys`, lists every command with its primary key, alternate key and
   controller button, in the order of the screen's four lists (movement, attack and look, weapons,
   gameplay), then ArenaVM's own `arenavm_dump`. `Bindings::default` builds from the active game's.
2. **Restore Defaults.** The screen's button runs `exec defaultcontrols`; `Ui::run` answers it by
   replacing the bindings with `Bindings::default`, since the file it names isn't on the discs.
3. **A saved file over the defaults.** `Bindings::load` reads `bindings.cfg` with
   `read_over_defaults`. A command the file names takes the file's keys. A command it doesn't name
   (one that gained a default after the file was saved) keeps its defaults, less any key or
   button the file already gives another command, on the same side (keys against keys, buttons
   against buttons). So a file from before lean had a default, with E still on Use's alternate,
   keeps E on Use, and lean right starts with no key.
4. **Reserved keys.** The defaults leave out the keys the game loop keeps for itself: Esc, F1,
   F2, F6, V, T and Caps Lock, and backquote, `[`, `]` and Return in developer mode. F1 to F4
   can't be bound at all. Use's alternate E moved to lean right.
5. **The controller in menus.** Menus read the d-pad, the left stick, A, B and Start directly, not
   through the bindings, so binding the d-pad doesn't stop them navigating; the press that closes
   a menu isn't read again by play. Start is never a binding.
6. **Not acted on.** The multiplayer commands have keys so the screen is complete, but nothing
   in play reads them. Lean, aim, holster and pause were in the same state until `cda5733`
   ([aim and zoom](aim-zoom.md), [lean, holster and pause](lean-holster-pause.md)).

```mermaid
flowchart TD
    D["Rules::keys (ef2::controls::DEFAULTS)"] --> BD["Bindings::default"]
    F["bindings.cfg (if any)"] --> RO["read_over_defaults:<br/>file's commands win;<br/>new defaults give up taken keys"]
    BD --> RO
    RO --> B["Bindings (Ui::bindings)"]
    R["Restore Defaults → exec defaultcontrols"] --> BD2["Bindings::default"] --> B
    B --> G["game loop: held, pressed, axis"]
    PAD["d-pad, left stick, A, B, Start"] --> M["menus (read directly)"]
```

## Where

| File | Symbols |
|---|---|
| `src/games/ef2/controls.rs` | `DEFAULTS`; test `every_command_on_the_screen_has_a_key_and_no_key_does_two_things` |
| `src/games/ef1/controls.rs` | `DEFAULTS`; test `every_key_is_real_and_none_does_two_things` |
| `src/arena/bindings.rs` | `Bindings::default`, `load`, `read_over_defaults`, `read`; test `an_old_file_keeps_its_keys_over_a_new_default` |
| `src/arena/ui.rs` | `exec defaultcontrols` in `Ui::run` |
| `src/input.rs` | `PAD_BUTTONS`, `valid_binding` |
| `src/arena/viewer/menus.rs` | `menu_pad`; the commands play reads |

Player-facing description: `docs/games/ef2/CONTROLS.md` and the controls table in `ARENAVM.md`
on the `arenavm` branch.

## Why

- **No defaults in the data.** Restore Defaults runs `global/defaultcontrols.cfg`, which isn't on
  the discs, and no other config the menus run binds a key; the original keeps its defaults in
  its executable, which is never read. So ArenaVM chooses every key, following the usual PC
  shooter layout (WASD, Q and E to lean, Mouse 3 to aim, N for night vision), and marks them
  **assumed** ([deviations](../deviations/index.md#assumed-values-not-deviations-but-not-measured)).
- **Every command bound.** A blank cell on the controls screen looks like a fault; with every
  command bound the screen is complete, and night vision, the one new command that does
  something, has a key.
- **Console shooter pad layout.** Triggers fire, face buttons jump, crouch, use and reload,
  bumpers change weapon, stick clicks run and aim, the d-pad picks quick commands, as in Halo
  and Call of Duty, so a pad player meets no surprises. The layout is ArenaVM's choice.
- **Old files keep working.** A player who saved bindings before a command had a default keeps
  every key they had; a new default never takes a key from them.
- **No clashes with the game loop.** A default on a reserved key would do two things at once.

## How to test

| Test | Expect |
|---|---|
| `cargo test --release every_command_on_the_screen_has_a_key_and_no_key_does_two_things` | Passes: each of the screen's commands has a primary key, no key or button is on two commands, every pad button but Start is used, no reserved key is used |
| `cargo test --release an_old_file_keeps_its_keys_over_a_new_default` | Passes: a file with `+use F E X` keeps E on Use, lean right loses E, lean left keeps Q |
| `ARENAVM_MENU=controls arenavm --data <discs> --map <map> --frames N --capture out.png` | Every cell of the screen's lists holds a key; the Controller column shows the pad layout |
| Delete `<home>/ef2/bindings.cfg`, start, press N in play | Night vision toggles |
| `scripts/check.sh` | Passes |

`e85bff1` and `6703a32` were checked with these tests, a capture of the controls screen and the
gate. Rebinding is described on [bindings and controls](bindings.md).
