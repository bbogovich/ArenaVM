---
id: FL-EF2-02
title: Saving and loading
status: active
version: 0.0.1
rev: 0
maturity: draft
area: EF2
realizes: [UC-EF2-02]
reverse_engineered: true
hash: d7705ffa122b
pins: [definition@0.3.1]
---

N1: start "playing" → N2 "F5 or F9" | N3 "game menu"
N2: decision "allowed now?" → N4 "yes" | N5 "no"
N3: action "pick a save" [SCR-EF2-03] → N2
N4: end "saved or loaded" [SCR-EF2-04]
N5: end "told why" [SCR-EF2-04]
<!-- file: prose.md -->

<!-- no newline -->
