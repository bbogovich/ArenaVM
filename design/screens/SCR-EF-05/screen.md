---
id: SCR-EF-05
title: Load, save and settings in the menu
status: active
version: pending
rev: 1
maturity: stub
area: EF
serves: [F-EF-1]
hash: b8b0322796bf
pins: [definition@0.6.1]
refs: [SCR-EF-04, SCR-EF-06]
---

E1: title | the menu's page | the game's own words for it, big, at the top
E2: saved games | the saves on disk, newest first | the list ArenaVM draws on every game's screens of saves (SCR-EF2-03), in this game's small letters where they have every sign of a line
E3: buttons | LOAD or SAVE, DELETE, BACK; YES and NO when deleting | as on SCR-EF-04
E4: settings | INVERT MOUSE, ALWAYS RUN, MOUSE SPEED, VIDEO, SOUND and CONTROLS | two mark boxes, a bar that is dragged or moved by Left and Right, and buttons to SCR-EF-06 and the keys
E5: keys | the game's commands with their keys and controller inputs | a table in the game's small font, one page of movement and one of weapons; a row picked waits for a key, Escape cancels; the names are ArenaVM's English
E6: page button | to the other page of keys | reads WEAPONS on movement, MOVEMENT on weapons
S1: load: the saves, LOAD, DELETE, BACK; "No saved games" when there are none
S2: save: a new save offered first, SAVE, DELETE, BACK
S3: delete: DELETE SAVED GAME?, the save's name, then YES and NO
S4: settings: E4 and BACK
S5: controls, movement: E5, E6 and BACK
S6: controls, weapons: E5, E6 and BACK
I1: entry: LOAD GAME, SAVE GAME or CONFIGURE on SCR-EF-04
I2: Enter, a double click or LOAD or SAVE → the save is loaded, or written
I3: BACK, Escape or the controller's B → the page before
I4: VIDEO, SOUND → SCR-EF-06
A1: mouse, keyboard and controller
