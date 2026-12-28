---
id: SCR-EF2-02
title: Additions to the Game Options screen
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
serves: [F-EF2-2]
reverse_engineered: true
hash: c8d9545b85fc
pins: [definition@0.3.1]
---

E1: "Developer overlay while Caps Lock is on" | setting `arenavm_overlay` | checkbox, on at first
E2: "Play the tricorder's puzzles (off: hold Use)" | setting `arenavm_puzzles` | checkbox below E1, on at first; off, holding Use works a puzzle and no puzzle screen opens
S1: each box ticked or clear, as the setting was last left
I1: entry: the game's Game Options screen
I2: a click on a box → it changes and applies at once, with the game's click sound
