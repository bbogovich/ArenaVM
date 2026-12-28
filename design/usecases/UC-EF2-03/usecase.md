---
id: UC-EF2-03
title: Follow what a level asks of the player
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-EF2-1, F-EF2-2]
persona: all
screens: [SCR-EF2-04]
reverse_engineered: true
hash: 777acae06b0e
pins: [definition@0.3.1]
---

G1: Know what to do next and what was said.
P1: A level is being played.
T1: The level changes an objective, a character speaks, or the player scans or holds Use on something.
S1: A notice says the objectives changed.
S2: Hold Tab (Back on a controller) to read them.
S3: Spoken lines are captioned while they play.
S4: Holding the tricorder or Use on a puzzle that is solved by holding fills a bar (SCR-EF2-04).
X1: S4 — puzzles are played and this one has a screen of its own → the game's puzzle screen opens instead of the bar (UXD-1).
X2: S3 — a level script's own screen is up → no caption is drawn over it.
O1: Nothing is recorded beyond the level's own state.
