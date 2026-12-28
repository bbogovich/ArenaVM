---
id: FL-GEN-01
title: Starting a packaged app
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
realizes: [UC-GEN-01]
reverse_engineered: true
hash: c9e4cc5cf687
pins: [definition@0.3.1]
---

N1: start "open the app" → N2
N2: decision "game inside, or a remembered folder?" → N4 "yes" | N3 "no"
N3: action "choose the game folder" [DLG-GEN-01] → N5 "chosen" | N6 "cancelled"
N4: end "the game starts"
N5: decision "maps found?" → N4 "yes" | N7 "archives without maps" | N8 "no archives"
N6: end "the app ends"
N7: end "ends: no maps"
N8: end "Alice's start-up"
