---
id: DLG-EF2-01
title: Delete a saved game?
status: active
version: 0.1.3
rev: 0
maturity: draft
area: EF2
serves: [F-GEN-2]
over: SCR-EF2-03
reverse_engineered: true
hash: 0d9d49a5d23c
pins: [definition@0.4.0]
---

E1: question | the game's own words | on the game's own screen for it, over the load or save screen, which is dimmed
E2: save's name | the save on the list's current row | under the question, in yellow; added by ArenaVM, as the game's screen doesn't say which save
E3: Delete button | the game's own | deletes that save
E4: Cancel button | the game's own | goes back to the list
S1: asking: no button is current until the arrows, Enter or the controller choose one, so the press that opened the question can't answer it
I1: entry: the Delete button of the load or save screen, with a save on the current row (SCR-EF2-03.E6)
I2: Delete → the save's file, and what a write cut short left of it, are removed, and nothing else; the list is back without it
I3: Delete, when the save can't be removed → the list is back, and says so (SCR-EF2-03.E4)
I4: Cancel, Esc or B → the list is back on the same row, and nothing is deleted
I5: Up and Down, or the controller, move between the buttons, and Enter or A presses the current one; or a click presses one
