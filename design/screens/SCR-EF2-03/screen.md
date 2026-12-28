---
id: SCR-EF2-03
title: Saved games on the load and save screens
status: active
version: 0.1.1
rev: 1
maturity: draft
area: EF2
serves: [F-GEN-2]
reverse_engineered: true
hash: 281bc2c2361e
pins: [definition@0.4.0]
---

E1: save list | the saves on this computer, newest first | twelve rows of names at a time on the game's load or save screen, the same from the main menu and in a level; a longer list scrolls
E2: new save row | the first unused `save001`, `save002`, … | on the save screen only, first in the list, as "New save: <name>"
E3: place in the list | which rows show, of how many | above the list, as "5 to 16 of 16", only when there are more than twelve
E4: message | why the save picked was not loaded | under the list, in orange, as "Can't load <name>: it can't be read" or "Can't load <name>: its level isn't in the game"; gone when the screen is opened again
S1: populated: one row is current, and yellow, whichever of the keyboard, the mouse and the controller is in use; the first row when the screen opens
S2: empty: the load screen says "No saved games" where the first row would be, in the menu's letters
S3: a pick failed: E4 shows, and the list stays open on the same row
I1: entry: the game's Load or Save screen, from the main menu or in a level
I2: a click on a row, or Enter or the controller's A on the current row → load that save, or save under that name, replacing one of the same name without asking; the menus close
I3: Up and Down, or the controller, move the current row, and go round from either end to the other; the mouse makes the row under it current when it moves
I4: Esc or B → back
I5: the list scrolls to keep the current row showing; the mouse wheel scrolls it a row at a time
