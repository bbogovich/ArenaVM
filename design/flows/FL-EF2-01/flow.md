---
id: FL-EF2-01
title: Changing ArenaVM's settings
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
realizes: [UC-EF2-01]
reverse_engineered: true
hash: 991cadb22c97
pins: [definition@0.3.1]
---

N1: start "open a menu" → N2 "Controls" | N3 "Game Options"
N2: action "invert look, rebind Debug Dump" [SCR-EF2-01] → N4
N3: action "overlay and puzzle boxes" [SCR-EF2-02] → N4
N4: end "kept for the next run"
