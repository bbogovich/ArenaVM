---
id: FL-GEN-02
title: Opening a map
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
realizes: [UC-GEN-02]
reverse_engineered: true
hash: 6caec6bbb502
pins: [definition@0.3.1]
---

N1: start "start with no map named" → N2
N2: action "type to filter, pick a map" [SCR-GEN-01] → N3
N3: end "in the map" [SCR-GEN-02]
