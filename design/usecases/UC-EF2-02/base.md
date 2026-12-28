---
id: UC-EF2-02
title: Save and go on later
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-GEN-2]
persona: all
screens: [SCR-EF2-03, SCR-EF2-04]
reverse_engineered: true
hash: 3d8a3e47b19b
pins: [definition@0.3.1]
---

G1: Stop at any moment outside a scene and go on later from the same moment.
P1: A level is being played.
T1: The player presses a quick key or opens the game's save or load screen.
S1: F5 saves the quick save and F9 loads it.
S2: Or open Save from the game menu and pick a new save or one to replace (SCR-EF2-03).
S3: Or open Load from the game menu and pick a save (SCR-EF2-03).
S4: A notice says the game was saved (SCR-EF2-04).
X1: S1 — a scene is running or a tricorder puzzle is open → "Can't save during a scene or a puzzle".
X2: S1 — there is no save to load → "No saved game to load".
X3: S2 — writing fails → "Save failed: <reason>".
X4: S3 — the load screen is opened from the main menu, with no level running → it lists no saves.
O1: The save is in `~/Library/Application Support/ArenaVM/saves/<game>/`. An automatic save is also made at every level change.
<!-- file: prose.md -->
After death the game's own mission failure screen offers the last save.
