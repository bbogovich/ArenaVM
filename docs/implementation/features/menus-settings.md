# Menus and settings

Items: R-EF2-003, M-GEN-002, R-EF-009 (the first Elite Force).

## What

The game opens on its own main menu, drawn from its `.urc` interface files with its own fonts,
art and sounds. Menus work as the game's own: buttons, tabs, wrapped text, checkboxes and sliders
that change the game's settings, the save and load screens, the in-game menu (Esc), the mission
failure screen, and the credits. Settings persist between runs. A controller drives the menus
too.

## How

- `Ui::load` reads every material, the string table (`.loc`), saved bindings and settings.
  `main_menu` pushes the screen named `main`; if there is none it falls back to a plain map
  list.
- `Ui::menu` finds a screen by name: `ui/menu_<name>.urc`, `ui/<name>.urc`, or the file whose first
  line is `menu <name>`.
- A widget's commands go to `Ui::run`. The interface handles stack changes (`pushmenu`,
  `showmenu`, `popmenu`, `transitionmenu`), HUDs (`ui_addhud`, `ui_removehud`), widget state
  (`globalwidgetcommand ... enable|disable|widgetstate armed|title`) and settings (`set`, `seta`,
  `exec` of the default controls). Everything else is handed back to the game loop: `map`,
  `quit`, `disconnect`, `ui_load`, `ui_loadlastsave`, `ui_save`, `ui_savegame`,
  `serverthreadtorun`.
- A held tab button is "armed" so the chosen tab stays lit. Checkboxes and sliders read and write
  `Settings` by the game's cvar names; each change is written to `settings.cfg` at once.
- Screens the player opens pause play; screens a level script opens (the credits' pages) don't,
  or the script showing the next page would never run (`Ui::scripted`).
- ArenaVM adds Invert Look to the controls screen (sets `m_invert_pitch`, shared with Game
  Options' Invert Mouse) and a Caps Lock overlay checkbox to Game Options (`arenavm_overlay`).
- Since issue #33 Enter presses the current button on every menu, as the controller's A does (`menu_pad`, `Ui::press`):
  the one the keys are on, else the one under the mouse; with neither, the first button becomes current. A key being
  bound takes the press instead (`Ui::capture`). A screen that opens has no current button (`Ui::turn_page`), so one press
  can't work two screens, and the press that closes the menus is dropped in the level (`Input::suppress`).
- Menu click and hover sounds play through `menu_sounds`, on the main menu too.
- `RenderModel` widgets draw their TIKI model (the starfield and ship behind the menus, the
  player on the controls screen) since `07060d2`: [menu models](menu-models.md).
- Each level's `loading-*` screen is shown while it loads, since `0404192`:
  [loading screens](loading-screens.md).
- Since `1bedc2a` widgets with `cvarvisibility` show only while their setting test holds, and
  those with `cvarcheckdisable` are greyed (in `disabledfgcolor`) and can't be chosen while it
  holds; a label linked to a setting shows its value. That is how the main menu's Secrets button
  and the Secrets screen follow `g_secretCount`: [secrets](secrets.md).

| Setting | Default | Used for |
|---|---|---|
| `m_invert_pitch` | 0 | Invert look, mouse and right stick |
| `sensitivity` | 5 | Look speed (5 is the game's usual) |
| `cl_run` | 1 | Always run; Shift then walks |
| `cg_crosshair` | 1 | Crosshair |
| `m_filter` | 0 | Mouse filter |
| `arenavm_overlay` | 1 | Caps Lock may show the developer overlay |

## Where

| File | Symbols |
|---|---|
| `src/arena/ui.rs` | `Ui`, `Ui::load`, `menu`, `menu_files`, `push`, `run`, `draw`, `draw_model`, `loading_screen`, `draw_screen`, `Menu`, `Widget`, `parse`, `Settings`, `SETTING_DEFAULTS`, `game_text` |
| `src/games/ef2/menus.rs` | `add_to_controls`, `add_to_game_options`, fonts and click sound, declared as `Rules::add_to_menu`, `fonts`, `click_sound` |
| `src/arena/ui_model.rs` | `View`, `Shown`: models in `RenderModel` widgets |
| `src/arena/viewer/menus.rs`, `src/arena/viewer/saves.rs`, `src/arena/viewer/level.rs` | `main_menu`, `menu_pad`, `menu_sounds`, `save_screen` ([the list of saves](saves.md)), `MenuChoice`, `show_loading`; the words handed back, in `run` |

## Why

- **The game's own screens.** Menus are game content: drawing the game's `.urc` files keeps them
  faithful and avoids re-creating them.
- **Find by the name inside.** The game opens screens by the name inside the file, which is not
  always the file name (`gameoptions` is `menu_gameoption.urc`). Recorded in the vault as a
  trouble note.
- **Hand back what isn't the interface's.** Loading, saving and level changes belong to the game
  loop, which knows the level; the interface stays a drawing and input layer.
- **Windows-1252 text.** The game's text files aren't UTF-8; apostrophes are byte 0x92.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs>` | The main menu, with its sounds |
| `ARENAVM_MENU=gameoptions arenavm --data <discs> --map ent-training1` | Game Options open at start; the overlay checkbox is listed |
| Change a setting, quit, start again | The setting is kept (`~/Library/Application Support/ArenaVM/ef2/settings.cfg`) |
| Unit tests in `src/arena/ui.rs` | `a_screen_has_its_header_widgets_and_included_parts`, `a_button_keeps_its_commands_with_inner_quotes`, `the_string_table_gives_words_for_keys`, `menus_stack_commands_the_interface_owns_and_hand_back_the_rest`, `windows_quotes_become_plain`, `a_controller_moves_to_the_nearest_button_that_way` |
| Unit tests in `src/arena/viewer/menus.rs` (since issue #33) | `enter_presses_the_current_button_of_a_menu`, `a_press_does_nothing_on_the_menu_it_opens` |

Known gaps: video and audio settings show but do nothing; models in menus are drawn unlit; the
save and load screens list saves in ArenaVM's own simple way, without the game's thumbnails; multimatch isn't
supported. See `docs/games/ef2/MENUS.md` on the `arenavm` branch for the screens themselves.

Since `33c204b` the New Game screen's skill level (the setting `skill`, default `1`) is applied:
[skill levels](skill-levels.md).

## The first Elite Force

Since #97 it opens, after its start film, on its own main menu (SCR-EF-04, SCR-EF-05).

**What.** NEW GAME (then one of four skills, which starts `borg1`), LOAD GAME, CONFIGURE, CREDITS and EXIT PROGRAM, and
ArenaVM's MAP LIST, from which Escape comes back. Esc in play opens RESUME GAME, SAVE GAME, LOAD GAME,
CONFIGURE, MAIN MENU and QUIT GAME over the level. Saves can be deleted after a question. CONFIGURE has
Invert Mouse, Always Run, Mouse Speed, VIDEO, SOUND and the controls, a page of movement and one of weapons.
Holomatch is left out.

**How.** The original draws these screens in its program, not from interface files, so
`Rules::built_menus` builds them as the same `Menu` and `Widget` the other games' files are read into,
from the data's pictures and button texts; the places and colours are read from the data and by static
reading. `Rules::letters` draws text with the glyph sheets listed in `ext_data/fonts.dat` (three fonts of
256 entries of x, y and width; the rows are 13, 16 and 25 pixels high, measured from the sheets).
Everything else is the shared menu system: `main_menu`, `menu_pad`, the list of saves, the controls
table. The key names on the controls pages are ArenaVM's English.

**Where.** `src/games/ef1/menus.rs` (`menu`, `build`, `SAVES`, `IN_PLAY`), `src/games/ef1/letters.rs`
(`letters`), `src/games/mod.rs` (`Rules::built_menus`, `Rules::letters`, `Letters`); in the shared code
a button's end cap (`Widget::lead`), mirrored pictures (a negative size) and the `maps` word of
`main_menu`.

**How to test.** `cargo test ef1::menus` and `ef1::letters`; `ARENAVM_MENU=<screen>` with `--map borg1
--frames 90 --capture <file>` shows one screen (`main`, `ingame`, `skill`, `loadgame`, `savegame`,
`settings`, `movement`, `weapons`). The whole path is driven without `--frames` by `ARENAVM_PRESS`
(Enter, Down, Right, Escape) with `ARENAVM_BACKGROUND=1`.

Since it has a main menu, a counted run (`--frames`) with no map goes to the first map, as in the other
games with one (before, it showed the list of maps).

### Video, sound and credits (#103)

**What.** VIDEO has a FULL SCREEN mark box and a button that goes through the window sizes; SOUND has bars for
effects and music volume and ArenaVM's MUTE ALL SOUND (SCR-EF-06). A change is obeyed and saved at once; Left and
Right move a bar. CREDITS lists the game's five groups, a page to a section (SCR-EF-07). Brightness and voice
volume are left out: the engine has neither. The lists of saves and of maps are in the game's own letters.

**How.** No second settings store. A game with `Screens::options` has its screens show ArenaVM's own settings
(`preferences.json`, `audio-settings.txt`) under `arenavm_*` names kept in `Settings::shared`, which is never
written to `settings.cfg`. `options::sync`, once a frame, takes what a screen changed into those stores, saves
them and shows the window so; `options::at_start` sets the window as it was left. A run in the background never
takes the screen. The credits are read while the game runs from the tables in its menu library (`efuix86.dll`,
read as data, found by their shape) and the strings file; no name or address is kept here, and without them
there is no CREDITS button.

**Where.** `src/arena/options.rs`, `src/games/ef1/credits.rs`, `src/games/ef1/menus.rs`; `Widget::step`,
`Settings::shared`, `Ui::draw_listed` and `Ui::draw_row` in `src/arena/ui.rs`; `Screens::options` and
`Screens::list_letters` in `src/games/mod.rs`.

**How to test.** `cargo test options:: ef1::menus ef1::credits`; the pages are driven from the main menu by
`ARENAVM_PRESS`, whose `Escape` and `capture` also reach the list of maps. Full screen and the loudness of sound
can only be tried by hand.
