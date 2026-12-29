# Use cases

### UC-EF2-01 Change the settings ArenaVM adds to Elite Force II { #uc-ef2-01 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-EF2-01](screens.md#scr-ef2-01), [SCR-EF2-02](screens.md#scr-ef2-02) | [FL-EF2-01](flows.md#fl-ef2-01) |

**Serves.** [F-EF2-2](../definition/index.md#f-ef2-2-elite-force-ii-has-its-own-menus-controls-and-settings)

**Goal.** Set what ArenaVM adds to the game in the game's own screens.

**Preconditions.**

1. Elite Force II is running.

**Trigger.** The player opens Controls or Game Options from the main menu or the game menu.

**Main success scenario.**

1. On Controls, the Attack/Look tab, tick or clear Invert Look (SCR-EF2-01).
2. On Controls, the Gameplay tab, give Debug Dump another key if F8 is in the way (SCR-EF2-01).
3. On Game Options, say whether Caps Lock shows the developer overlay and whether the tricorder's puzzles are played (SCR-EF2-02).
4. Go back; the choice applies at once.

**Alternatives and exceptions.** _To write._

**Postconditions and record.** The choices are kept for the next run.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** _The equivalent `sio` command, skill or agent._

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-EF2-02 Save and go on later { #uc-ef2-02 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-EF2-03](screens.md#scr-ef2-03), [DLG-EF2-01](screens.md#dlg-ef2-01), [SCR-EF2-04](screens.md#scr-ef2-04) | [FL-EF2-02](flows.md#fl-ef2-02) |

**Serves.** [F-GEN-2](../definition/index.md#f-gen-2-a-saved-game-goes-on-as-it-was)

**Goal.** Stop at any moment outside a scene and go on later from the same moment.

**Preconditions.**

1. A level is being played.

**Trigger.** The player presses a quick key or opens the game's save or load screen.

**Main success scenario.**

1. F5 saves the quick save and F9 loads it.
2. Or open Save from the game menu and pick a new save or one to replace (SCR-EF2-03).
3. Or open Load from the game menu, or Load Game from the main menu, and pick a save (SCR-EF2-03).
4. A notice says the game was saved (SCR-EF2-04).
5. Or, on the load or save screen, choose a save, press Delete and agree to the question to be rid of it (SCR-EF2-03, DLG-EF2-01).

**Alternatives and exceptions.**

- **1a** a scene is running or a tricorder puzzle is open → "Can't save during a scene or a puzzle".
- **1b** there is no save to load → "No saved game to load".
- **2a** writing fails → "Save failed: <reason>".
- **3a** there are no saves → the load screen says "No saved games", and Esc or B goes back.
- **3b** the save picked can't be read, or its level isn't in the game → the load screen says so under the list and stays open.
- **5a** the player cancels, or presses Esc or B → nothing is deleted, and the list is back on the same save.
- **5b** the save can't be deleted → the list says so under it and stays open.
- **5c** there is no save to delete, as on "New save" → Delete is grey and does nothing.

**Postconditions and record.** The save is in `~/Library/Application Support/ArenaVM/saves/<game>/`. An automatic save is also made at every level change.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** _The equivalent `sio` command, skill or agent._

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-EF2-03 Follow what a level asks of the player { #uc-ef2-03 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-EF2-04](screens.md#scr-ef2-04) | [FL-EF2-03](flows.md#fl-ef2-03) |

**Serves.** [F-EF2-1](../definition/index.md#f-ef2-1-elite-force-ii-can-be-played-to-its-end), [F-EF2-2](../definition/index.md#f-ef2-2-elite-force-ii-has-its-own-menus-controls-and-settings)

**Goal.** Know what to do next and what was said.

**Preconditions.**

1. A level is being played.

**Trigger.** The level changes an objective, a character speaks, or the player scans or holds Use on something.

**Main success scenario.**

1. A notice says the objectives changed.
2. Hold Tab (Back on a controller) to read them.
3. Spoken lines are captioned while they play.
4. Holding the tricorder or Use on a puzzle that is solved by holding fills a bar (SCR-EF2-04).

**Alternatives and exceptions.**

- **4a** puzzles are played and this one has a screen of its own → the game's puzzle screen opens instead of the bar (UXD-1).
- **3a** a level script's own screen is up → no caption is drawn over it.

**Postconditions and record.** Nothing is recorded beyond the level's own state.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** _The equivalent `sio` command, skill or agent._

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-GEN-01 Start a packaged app on your own copy of a game { #uc-gen-01 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-GEN-04](screens.md#scr-gen-04), [DLG-GEN-01](screens.md#dlg-gen-01) | [FL-GEN-01](flows.md#fl-gen-01) |

**Serves.** [F-GEN-3](../definition/index.md#f-gen-3-a-game-is-played-from-the-players-own-copy)

**Goal.** Start the game from the copy the player owns, with as few questions as possible.

**Preconditions.**

1. A macOS app made by `tools/build_bundle.py`, with a copy of the game inside it or with none.

**Trigger.** The player opens the app.

**Main success scenario.**

1. The app uses its game's folder under `~/Library/Application Support/ArenaVM/`, which every version of that app shares.
2. An app with the game inside opens on that copy and asks nothing.
3. An app with no game inside opens setup (SCR-GEN-04); the player chooses the folder of their copy (DLG-GEN-01) and Play, and the app remembers it.
4. The game is chosen from the data and started.

**Alternatives and exceptions.**

- **3a** the remembered folder still exists → setup opens only with Option held.
- **3b** the player quits setup → the app ends; "No game folder was chosen." goes to the error output only.
- **3c** the folder holds no supported game → setup says why, remembers nothing and stays open.
- **4a** the archives named by `--data` or `private/data-path.txt` hold no map → the app ends with "The game data contains no maps".

**Postconditions and record.** The game is running from the player's copy; only the folder's path is stored.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** From a terminal, `--data <base folder>`, or a path in `private/data-path.txt`.

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-GEN-02 Open a map from the list of maps { #uc-gen-02 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-GEN-01](screens.md#scr-gen-01), [SCR-EF-02](screens.md#scr-ef-02), [SCR-GEN-02](screens.md#scr-gen-02) | [FL-GEN-02](flows.md#fl-gen-02) |

**Serves.** [F-EF-1](../definition/index.md#f-ef-1-elite-force-maps-can-be-explored)

**Goal.** See any map of the game's data.

**Preconditions.**

1. Game data that brings no main menu of its own, such as the first Elite Force's; or, in any map, developer mode is on.

**Trigger.** The app starts with no map named, or the player presses the backquote key in developer mode.

**Main success scenario.**

1. The list of maps opens (SCR-GEN-01).
2. The player narrows it by typing and picks a map.
3. In the first Elite Force the player picks the skill (SCR-EF-02); the map is loaded and shown from its player start (SCR-GEN-02).

**Alternatives and exceptions.**

- **1a** `--map <name>` or `--map <name>$<spot>` was given → the list is skipped and that map opens, at the named player start if any.
- **1b** the data holds no maps → the app ends with "No maps in the game data".
- **1c** `--map` names a map that isn't there → the app ends with "No map named <name>".

**Postconditions and record.** The player stands in the chosen map. Nothing is recorded.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** `--list` prints the map names.

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-GEN-03 Walk or fly through a map and look into what it is doing { #uc-gen-03 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-GEN-02](screens.md#scr-gen-02), [SCR-GEN-03](screens.md#scr-gen-03), [SCR-GEN-01](screens.md#scr-gen-01) | [FL-GEN-03](flows.md#fl-gen-03) |

**Serves.** [F-EF-1](../definition/index.md#f-ef-1-elite-force-maps-can-be-explored), [F-GEN-4](../definition/index.md#f-gen-4-maps-and-models-can-be-taken-into-blender-and-godot) (S5)

**Goal.** Judge how well a map loads, draws and behaves, and gather evidence about what is wrong.

**Preconditions.**

1. A map is open (SCR-GEN-02).

**Trigger.** The developer, testing by hand.

**Main success scenario.**

1. Move with the game's movement keys, on foot with collision.
2. Press V to fly, and V again to land.
3. Press F1 for developer mode: its line shows the map, position and keys, and lets the next or previous map or the list be opened (SCR-GEN-01).
4. Turn Caps Lock on to read the state of play over the view (SCR-GEN-03).
5. Press F6 to export the current map, F2 to draw without lighting, T to print the materials in view to the terminal.
6. Press the Debug Dump key (F8 unless rebound) to write the whole state of play to a text file.

**Alternatives and exceptions.**

- **2a** there is no room to stand where the camera is → the player stays flying and is told "No room to stand here".
- **5a** the export fails → "Export failed: <reason>".
- **6a** the dump can't be written → "Debug dump failed: <reason>".
- **1a** the program crashes → a crash report with the last state of play is written to the game's folder and its path printed.

**Postconditions and record.** Dumps are kept in `~/Library/Application Support/ArenaVM/<game>/dumps/`, exports in `~/Documents/ArenaVM Exports/<game>/`.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** _The equivalent `sio` command, skill or agent._

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-GEN-04 Export a game's content and check its data from the command line { #uc-gen-04 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | — | [FL-GEN-04](flows.md#fl-gen-04) |

**Serves.** [F-GEN-4](../definition/index.md#f-gen-4-maps-and-models-can-be-taken-into-blender-and-godot), [F-EF-1](../definition/index.md#f-ef-1-elite-force-maps-can-be-explored), [F-GEN-2](../definition/index.md#f-gen-2-a-saved-game-goes-on-as-it-was)

**Goal.** Take maps, models and files out of the player's copy, or check that the engine reads them, without opening a window.

**Preconditions.**

1. The player's game data, given with `--data` or remembered.

**Trigger.** A command typed in a terminal.

**Main success scenario.**

1. To export, run `--extract map <name|all>`, `--extract model <name|all>` or `--extract files`, with `--out <folder>`; `--lighting original|relight`, `--anims <list>` and `--unit-scale <metres per unit>` adjust it.
2. To check, run `--arena-check`, `--arena-walk-check`, `--arena-script-check` or `--arena-save-check`.
3. Read the lines printed per map and the totals.

**Alternatives and exceptions.**

- **1a** `--out` is missing → "--extract needs --out <folder>".
- **2a** a map fails the load check → it is named with FAIL and the command ends with an error.
- **2b** the walk check finds maps with no footing → they are listed, and the command still ends successfully.
- **2c** the data is Alice's → these checks are not offered; her own command line reads it (`--validate-all`).

**Postconditions and record.** Exports hold a notice and a manifest naming each file's source (F-GEN-4.AC2). The checks record nothing.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** _The equivalent `sio` command, skill or agent._

**UX requirements.** _To link._ · **Sources.** _To cite._

### UC-GEN-05 Get a game and set it up { #uc-gen-05 }

| Primary persona | Other actors | Release | Screens | Flow |
|---|---|---|---|---|
| All personas | — | — | [SCR-GEN-04](screens.md#scr-gen-04), [DLG-GEN-01](screens.md#dlg-gen-01) | [FL-GEN-05](flows.md#fl-gen-05) |

**Serves.** [F-GEN-5](../definition/index.md#f-gen-5-setup-says-where-to-get-every-game)

**Goal.** Start playing without a game on this Mac yet.

**Preconditions.**

1. An app with no game inside.

**Trigger.** The player opens it for the first time.

**Main success scenario.**

1. Setup lists the games (SCR-GEN-04).
2. The player opens a game's shop page, buys the game and installs or unpacks it.
3. The player chooses its folder.
4. Setup names the game it found, and the player starts it.

**Alternatives and exceptions.**

- **1a** the player already has a copy → S3.
- **3a** the folder holds no supported game → setup says so and asks again.
- **1b** the player quits → nothing is remembered.

**Postconditions and record.** The game runs, and the next start asks nothing.

**Gate.** _None, or: who decides, the evidence required first, what is recorded._

**Without the app.** From a terminal, `--data <folder>` starts a game without setup.

**UX requirements.** _To link._ · **Sources.** _To cite._
