---
id: R-EF2-003
title: Elite Force II's menus, controls and settings
status: active
version: 0.4.7
rev: 1
page: HOME
slot: requirements
order: 75
hash: c7a6f9206129
source: [F-EF2-2]
requires: [R-GEN-005]
constrained_by: [A-GEN-006, A-EF2-001]
design: [SCR-EF2-01, SCR-EF2-02, SCR-EF2-03, SCR-EF2-04]
reverse_engineered: true
refs: [M-GEN-002]
---

C1: When Elite Force II is started without a map, the game MUST open on its own main menu, and a new game started there
  MUST open its first level at the chosen skill.
C2: The game MUST scale the harm the player takes by the skill level's value in the game's gameplay database, and MUST
  NOT scale a fall.
C3: Each command on the game's controls screen MUST take a primary key, an alternate key and a controller button, and a
  key given to one command MUST leave any other.
C4: The game MUST keep the player's bindings and settings for the next run (M-GEN-002).
C5: The menus MUST be worked with the mouse, and MUST move between buttons with the arrow keys or the controller.
C6: When quick save or quick load is pressed, the game MUST save to or load `quick`, and MUST refuse to save during a
  scene or a puzzle and say so.
C7: When a level is changed to, the game MUST save to `auto`.
C8: From the main menu and in a level, the load and save screens MUST list every save, newest first, twelve at a time,
  scrolling to the rest, and the save screen MUST offer a new one first.
C9: Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of
  the last save MUST load this run's latest, or else the newest.
C10: The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and
  puzzle settings to Game Options.
C11: A save MUST be chosen from the list with the keyboard, the mouse or the controller, and the list MUST show which row
  is current.
C12: When there are no saves, the load screen MUST say so.
C13: When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST
  stay in the menu.
V1: A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
V2: A binding or setting is lost on the next run, or a death leaves no way back to the last save.
V3: A save made in a level can't be found and loaded from the main menu.
