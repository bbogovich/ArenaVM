---
id: SCR-EF2-03
title: Saved games on the load and save screens
status: active
version: 0.1.3
rev: 2
maturity: draft
area: EF2
serves: [F-GEN-2]
reverse_engineered: true
hash: bf351bce12eb
pins: [definition@0.4.0]
---

E1: save list | the saves on this computer, newest first | twelve rows of names at a time on the game's load or save screen, the same from the main menu and in a level; a longer list scrolls
E2: new save row | the first unused `save001`, `save002`, … | on the save screen only, first in the list, as "New save: <name>"
E3: place in the list | which rows show, of how many | above the list, as "5 to 16 of 16", only when there are more than twelve
E4: message | why the save picked was not loaded, or the save chosen not deleted | under the list, in orange, as "Can't load <name>: it can't be read" or "Can't load <name>: its level isn't in the game", or "Can't delete <name>:" and "it isn't there any more", "it isn't allowed" or "its file can't be removed"; gone when the screen is opened again
E5: Load or Save button | the game's own | on the load screen Load, on the save screen Save; acts on the current row; Load is grey and can't be reached when there are no saves
E6: Delete button | the game's own | on both screens; asks about the save on the current row (DLG-EF2-01); grey, and can't be reached, when there is none, as on the new save row
S1: populated: one row is current, and yellow, whichever of the keyboard, the mouse and the controller is in use; the first row when the screen opens
S2: empty: the load screen says "No saved games" where the first row would be, in the menu's letters
S3: a pick or a deletion failed: E4 shows, and the list stays open on the same row
I1: entry: the game's Load or Save screen, from the main menu or in a level
I2: Enter or the controller's A on the current row, a double click on a row (two clicks within half a second), or the Load or Save button → load that save, or save under that name, replacing one of the same name without asking; the menus close
I3: Up and Down, or the controller, move the current row, and go round from either end to the other; a click makes a row current, and passing over one doesn't, so the mouse can cross the list to the buttons
I4: Esc or B → back
I5: the list scrolls to keep the current row showing; the mouse wheel scrolls it a row at a time
I6: Right → from the list to the screen's buttons, where the arrows move and Enter or A presses; Left → back to the list
I7: Delete → DLG-EF2-01; once the save is deleted the list is back without it, and the row that takes its place is current
