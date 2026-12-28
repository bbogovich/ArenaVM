---
id: UC-EF2-02.CR-1
target: UC-EF2-02
kind: correction
version: 0.1.1
date: 2026-12-28
issue: "#19"
summary: "as built (#19): one list of saves for the main menu and a level, worked by keyboard too, scrolling, and saying when it is empty or a save can't be read"
pins: [definition@0.4.0]
from: 3d8a3e47b19b
to: 88715bbab838
---

## Clauses

@ S3 edit
~ Or open Load from the game [-menu-]{+menu, or Load Game from the main menu,+} and pick a save (SCR-EF2-03).
@ X4 replace
- S3 — the load screen is opened from the main menu, with no level running → it lists no saves.
+ S3 — there are no saves → the load screen says "No saved games", and Esc or B goes back.
@ X5 insert after X4
+ S3 — the save picked can't be read, or its level isn't in the game → the load screen says so under the list and stays open.

## Files

(none)
