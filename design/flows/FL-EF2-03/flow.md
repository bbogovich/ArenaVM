---
id: FL-EF2-03
title: Following a level
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
realizes: [UC-EF2-03]
reverse_engineered: true
hash: a61f76bb5fef
pins: [definition@0.3.1]
---

N1: start "playing" [SCR-EF2-04] → N2
N2: decision "what happened?" → N3 "objective changed" | N4 "someone speaks" | N5 "Use or scan held on a puzzle"
N3: action "hold Tab to read" [SCR-EF2-04] → N1
N4: action "caption shown" [SCR-EF2-04] → N1
N5: action "bar fills, or the game's puzzle screen" [SCR-EF2-04] → N1
