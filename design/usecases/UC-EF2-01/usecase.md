---
id: UC-EF2-01
title: Change the settings ArenaVM adds to Elite Force II
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-EF2-2]
persona: all
screens: [SCR-EF2-01, SCR-EF2-02]
reverse_engineered: true
hash: f379d319d6f5
pins: [definition@0.3.1]
---

G1: Set what ArenaVM adds to the game in the game's own screens.
P1: Elite Force II is running.
T1: The player opens Controls or Game Options from the main menu or the game menu.
S1: On Controls, the Attack/Look tab, tick or clear Invert Look (SCR-EF2-01).
S2: On Controls, the Gameplay tab, give Debug Dump another key if F8 is in the way (SCR-EF2-01).
S3: On Game Options, say whether Caps Lock shows the developer overlay and whether the tricorder's puzzles are played (SCR-EF2-02).
S4: Go back; the choice applies at once.
O1: The choices are kept for the next run.
