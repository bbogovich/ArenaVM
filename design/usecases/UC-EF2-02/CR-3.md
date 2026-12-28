---
id: UC-EF2-02.CR-3
target: UC-EF2-02
kind: correction
version: 0.1.3
date: 2026-12-28
issue: "#33"
summary: "as built (#33): deleting a save is step S5"
pins: [definition@0.4.0]
from: d3d564a6d9d1
to: 506c8ad42b4f
---

## Clauses

@ S5 insert after S4
+ Or, on the load or save screen, choose a save, press Delete and agree to the question to be rid of it (SCR-EF2-03, DLG-EF2-01).
@ X6 edit
~ [-S3a-]{+S5+} — the player cancels, or presses Esc or B → nothing is deleted, and the list is back on the same save.
@ X7 edit
~ [-S3a-]{+S5+} — the save can't be deleted → the list says so under it and stays open.
@ X8 edit
~ [-S3a-]{+S5+} — there is no save to delete, as on "New save" → Delete is grey and does nothing.
@ N1 delete
- S3a: Or, on either screen, choose a save, press Delete and agree to the question to be rid of it (SCR-EF2-03, DLG-EF2-01).

## Files

(none)
