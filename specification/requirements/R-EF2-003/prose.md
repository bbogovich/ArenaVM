**Requirement.**

- When Elite Force II is started without a map, the game MUST open on its own main menu, and a new game started there MUST open its first level at the chosen skill.
- The game MUST scale the harm the player takes by the skill level's value in the game's gameplay database, and MUST NOT scale a fall.
- Each command on the game's controls screen MUST take a primary key, an alternate key and a controller button, and a key given to one command MUST leave any other.
- The game MUST keep the player's bindings and settings for the next run (M-GEN-002).
- The menus MUST be worked with the mouse, and MUST move between buttons with the arrow keys or the controller.
- When quick save or quick load is pressed, the game MUST save to or load `quick`, and MUST refuse to save during a scene or a puzzle and say so.
- When a level is changed to, the game MUST save to `auto`.
- From the main menu and in a level, the load and save screens MUST list every save, newest first, twelve at a time, scrolling to the rest, and the save screen MUST offer a new one first.
- Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of the last save MUST load this run's latest, or else the newest.
- The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and puzzle settings to Game Options.
- A save MUST be chosen from the list with the keyboard, the mouse or the controller, and the list MUST show which row is current.
- When there are no saves, the load screen MUST say so.
- When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST stay in the menu.
- When Enter or the controller's A is pressed on a menu, the game MUST press the menu's current button, except while a key is being bound.
- One press MUST NOT act on the menu it opens, nor in the level it leads to.
- The load screen's Load button and the save screen's Save button MUST act on the list's current row.
- When Delete is pressed on the load or save screen, the game MUST name the save on the current row and ask before deleting it.
- When the player agrees, the game MUST delete that save with everything that belongs to it, and MUST NOT delete anything else or anything outside the saves folder.
- When a save can't be deleted, the game MUST say so on the list and MUST stay in the menu.

**Rationale.** It serves F-EF2-2. The menus are the game's own files; ArenaVM's additions are few. The video and audio pages are
shown and change nothing. No default bindings come with the game's data, so the defaults are ArenaVM's choice.

**Verification.** It fails when:

- A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
- A save made in a level can't be found and loaded from the main menu.
- A binding or setting is lost on the next run, or a death leaves no way back to the last save.
- A save is deleted without the player agreeing, or something other than the save they chose is.
