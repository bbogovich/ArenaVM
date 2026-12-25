# Elite Force II: controls

Every command can be rebound on the game's own controls screen (Main Menu → Configure, or the
game menu during play). The screen is the game's `ui/menu_controls.urc`, drawn by ArenaVM, so its
tabs, labels and layout are the game's.

## Defaults

Commands are named the way Elite Force II's own config files name them. Each has three slots: a
primary key, an alternate key and a controller button.

The discs carry no default bindings: the screen's Restore Defaults runs
`global/defaultcontrols.cfg`, which isn't on them, and no other config the menus run binds a key.
So every key below is ArenaVM's choice (assumed), following the usual PC shooter layout and
avoiding the keys the game loop keeps for itself (Esc, F1, F2, F6, V, T, Caps Lock; backquote,
`[`, `]` and Return in developer mode). F1 to F4 can't be bound.

| Command | Action | Primary | Alternate | Controller |
|---|---|---|---|---|
| `+forward`, `+back` | Move forward, back | W, S | Up, Down | Left stick |
| `+moveleft`, `+moveright` | Strafe | A, D | | Left stick |
| `+left`, `+right` | Turn | Left, Right | | Right stick |
| `+lookup`, `+lookdown` | Look up, down | Page Up, Page Down | | Right stick |
| `centerview` | Centre the view | End | | |
| `+speed` | Walk instead of run | Shift | | L Stick (click, hold) |
| `+moveup` | Jump; lets go of a ladder | Space | | A |
| `+movedown` | Crouch (hold); crouching in mid-air lifts the legs | C | Ctrl | B |
| `+leanleft`, `+leanright` | Lean (hold): the view moves 24 units aside and rolls 12 degrees (both assumed) | Q, E | | |
| `+aim` | Use weapon aim (hold): zooms to the weapon's `setzoomfov`, with the scope; only weapons that give one (the sniper rifle) zoom | Mouse 3 | Z | R Stick (click) |
| `+attackleft` | Fire | Mouse 1 | | RT |
| `+attackright` | Alternate fire | Mouse 2 | | LT |
| `+use` | Use: buttons, consoles, terminals, doors; hold for puzzles | F | | X |
| `+holster` | Holster the weapon; again, or choosing a weapon, brings it out | H | | D-pad down |
| `+reload` | Reload | R | | Y |
| `warpinv 1`, `warpinv 2` | Choose the first, second weapon (the tricorder, once given, is usually first) | 1, 2 | | D-pad left, right |
| `warpinv 3` to `warpinv 6` | Choose a weapon | 3 to 6 | | |
| `nextinv`, `previnv` | Next, previous weapon | Wheel Up, Wheel Down | | RB, LB |
| `+objectives_score` | Show objectives (hold) | Tab | | Back |
| `nightvision` | Night vision on or off | N | | D-pad up |
| `pause` | Pause, with the pause sign, until pressed again | P | | |
| `ui_quicksave`, `ui_quickload` | Quick save, quick load | F5, F9 | | |
| `messagemode`, `teammessagemode` | Chat (multiplayer; not acted on) | Y, U | | |
| `taunt 1`, `taunt 2` | Taunts (multiplayer; not acted on) | 7, 8 | | |
| `vote y`, `vote n` | Vote (multiplayer; not acted on) | F10, F11 | | |
| `+droprune` | Drop rune (multiplayer; not acted on) | J | | |
| `arenavm_dump` | Debug dump (ArenaVM's own; on the Gameplay tab) | F8 | | |

Use's alternate key was E until lean had defaults; E now leans right. A `bindings.cfg` saved
before then keeps its keys, and a new default gives up any key the file already gives another command.

Esc and the controller's Start button open the game menu and can't be rebound.

## Controller layout

An Xbox-style controller (XInput on Windows, GameController on macOS) follows the layout of
console shooters such as Halo and Call of Duty:

| Control | In play | In menus |
|---|---|---|
| Left stick | Move and strafe | Move between items |
| Right stick | Look | |
| RT, LT | Fire, alternate fire (tricorder: scan, next view mode) | |
| A | Jump; let go of a ladder | Choose |
| B | Crouch (hold) | Back |
| X | Use (hold for puzzles) | |
| Y | Reload | |
| LB, RB | Previous, next weapon | |
| Left stick click | Walk instead of run (hold) | |
| Right stick click | Aim / zoom (hold) | |
| D-pad up | Night vision | Move between items |
| D-pad down | Holster | Move between items |
| D-pad left, right | First, second weapon | Move between items |
| Back (View) | Objectives (hold) | |
| Start (Menu) | Game menu; skips a scene that can be skipped | Back |

Commands with no button (turning and looking keys, centre view, weapons 3 to 6, lean, pause,
quick save and load, the multiplayer commands) are covered by the sticks, the bumpers or the game
menu; give them one on the controls screen if wanted. A button can be in only one command's
controller slot. The menus read the d-pad, the left stick, A, B and Start directly, so they work
with the pad whatever is bound.

## Rebinding

- Click a cell, or move to it with the arrow keys or d-pad and press A on the controller. Then
  press the new key, mouse button or controller button.
- Backspace clears the cell. Esc cancels.
- A key can be in only one command's primary or alternate slot, and a controller button in only
  one command's controller slot. Binding it to a new command removes it from the old one.
- The screen's Restore Defaults button asks for `global/defaultcontrols.cfg`, a file not on the
  discs. ArenaVM treats it as a reset to the table above.
- Bindings are saved to `~/Library/Application Support/ArenaVM/ef2/bindings.cfg` (or under
  `$ARENAVM_HOME`), one tab-separated line per command.

## Limits

- The sticks are fixed: left stick to move, right stick to look.
- Video and audio settings show but do nothing yet. On Game Options, Mouse Sensitivity, Invert
  Mouse and Always Run work; the other boxes are remembered but have no effect yet.
- Ladders: forward climbs the way the player is looking (up, or down when looking down), back
  climbs the other way, letting go holds position, and jump lets go. The climbing speed (150 units
  a second) is a guess.

## Invert look

ArenaVM adds an **Invert Look** box under the Attack/Look tab. It turns looking up and down around
for the mouse and the right stick alike, so pulling down looks up, as Alice's option does. It is
the game's own `m_invert_pitch` setting, so the Invert Mouse box on Game Options is the same switch.
The keyboard's Look Up and Look Down keys are not inverted.

## Developer overlay and debug dump

- **Overlay:** with Caps Lock on, a box at the top left shows the map, the player's position, view,
  speed and state (grounded, crouched, ladder), health, armour and weapon, objectives, level
  variables, nearby triggers and characters (with their AI state), the script threads and what
  each waits for, and the open menus. Caps Lock off hides it. Game Options has a box, on by
  default, to turn the overlay off altogether.
- **Debug dump:** the `arenavm_dump` command (F8 by default, rebindable on the Gameplay tab)
  writes the full version of the same report, with every trigger, character, thread, setting and
  binding, to `~/Library/Application Support/ArenaVM/ef2/dumps/<map>-<time>.txt`, for someone
  else (or an agent) to analyse. A notice says where it went.

## Developer keys

Not rebindable. F1 toggles developer mode, which shows position and frame rate and enables:
backquote for the map list, `[` and `]` for the previous and next map, and Return held to hurry a
scene along. At any time: V toggles flying (Q and E go down and up, Shift faster), F2 toggles
lighting, T prints the materials in view, F6 exports the map to `~/Documents/ArenaVM Exports`.

Source: `src/games/ef2/controls.rs`, `src/arena/bindings.rs`, `src/arena/ui.rs`, `src/arena/viewer.rs`.
