---
id: UC-EF2-02.CR-2
target: UC-EF2-02
kind: correction
version: 0.1.3
date: 2026-12-28
issue: "#33"
summary: "as built (#33): Enter presses the current button on every menu; the save screens' own Load, Save and Delete buttons act on the current row, and deleting asks first"
pins: [definition@0.4.0]
from: 88715bbab838
to: d3d564a6d9d1
---

## Clauses

@ meta.screens
- [SCR-EF2-03, SCR-EF2-04]
+ [SCR-EF2-03, DLG-EF2-01, SCR-EF2-04]
@ N1 insert after S3
+ S3a: Or, on either screen, choose a save, press Delete and agree to the question to be rid of it (SCR-EF2-03, DLG-EF2-01).
@ X6 insert after X5
+ S3a — the player cancels, or presses Esc or B → nothing is deleted, and the list is back on the same save.
@ X7 insert after X6
+ S3a — the save can't be deleted → the list says so under it and stays open.
@ X8 insert after X7
+ S3a — there is no save to delete, as on "New save" → Delete is grey and does nothing.

## Files

(none)
