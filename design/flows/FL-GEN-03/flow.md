---
id: FL-GEN-03
title: Exploring a map
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
realizes: [UC-GEN-03]
reverse_engineered: true
hash: bf283e0c1d27
pins: [definition@0.3.1]
---

N1: start "a map is open" → N2
N2: action "walk or fly" [SCR-GEN-02] → N3 "Caps Lock" | N4 "F8" | N5 "backquote, developer mode"
N3: action "read the state of play" [SCR-GEN-03] → N2
N4: action "dump written" [SCR-GEN-02] → N2
N5: action "pick another map" [SCR-GEN-01] → N2
