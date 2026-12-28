---
id: FL-GEN-04
title: Exporting and checking
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
realizes: [UC-GEN-04]
reverse_engineered: true
hash: 913de2ccb761
pins: [definition@0.3.1]
---

N1: start "run a command" → N2
N2: decision "read and written without failure?" → N3 "yes" | N4 "no"
N3: end "results printed"
N4: end "the failure is named"
