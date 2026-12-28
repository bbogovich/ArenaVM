---
id: UC-GEN-03
title: Walk or fly through a map and look into what it is doing
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
serves: [F-EF-1, F-GEN-4 (S5)]
persona: all
screens: [SCR-GEN-02, SCR-GEN-03, SCR-GEN-01]
reverse_engineered: true
hash: 6d6bf920019f
pins: [definition@0.3.1]
---

G1: Judge how well a map loads, draws and behaves, and gather evidence about what is wrong.
P1: A map is open (SCR-GEN-02).
T1: The developer, testing by hand.
S1: Move with the game's movement keys, on foot with collision.
S2: Press V to fly, and V again to land.
S3: Press F1 for developer mode: its line shows the map, position and keys, and lets the next or previous map or the list be opened (SCR-GEN-01).
S4: Turn Caps Lock on to read the state of play over the view (SCR-GEN-03).
S5: Press F6 to export the current map, F2 to draw without lighting, T to print the materials in view to the terminal.
S6: Press the Debug Dump key (F8 unless rebound) to write the whole state of play to a text file.
X1: S2 — there is no room to stand where the camera is → the player stays flying and is told "No room to stand here".
X2: S5 — the export fails → "Export failed: <reason>".
X3: S6 — the dump can't be written → "Debug dump failed: <reason>".
X4: S1 — the program crashes → a crash report with the last state of play is written to the game's folder and its path printed.
O1: Dumps are kept in `~/Library/Application Support/ArenaVM/<game>/dumps/`, exports in `~/Documents/ArenaVM Exports/<game>/`.
